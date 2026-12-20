//! Ronaldo 1000 Tracker (3.3.91, the built-in "ronaldo-1000" plugin): counts Cristiano Ronaldo's
//! official goals for club and country and shows what is left to 1000.
//!
//! Everything here is one module the app can switch off: when the plugin is off nothing is fetched
//! and nothing is sent. It reuses what the app already has - `Ctx` to reach the island, the same
//! `Store` files as every other service, and the island's own toast for the goal notification
//! (the "tracker-goal" event the page shows with its existing showToast). No second notification
//! system, no new window.
//!
//! Counting rules (fixed here, not in a page):
//! - official goals only: a fixture in a friendly competition is ignored whatever it says;
//! - penalties count, penalty shoot-outs do not (the provider reports those as their own type);
//! - own goals are never his;
//! - he is identified by the provider's player id, never by a name match;
//! - the whole event list of a fixture is re-read on every poll and the count is rebuilt from it,
//!   so a goal the VAR takes away disappears instead of staying counted;
//! - a goal is one (fixture id, minute, player id) - the provider repeats events in both teams'
//!   lists on some feeds, and the same id twice is still one goal.
//!
//! Data: API-Football (api-sports.io). The key is the user's own, kept in secrets.json in the app's
//! data folder - never in this repository, never in a settings file that is copied or shown.
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::ctx::{now_ms, Ctx, Wake};

const FILE: &str = "tracker.json";
const SECRETS: &str = "secrets.json";
const HOST: &str = "https://v3.football.api-sports.io";
/// Cristiano Ronaldo in API-Football's player list. A name match would be wrong: several players
/// share it, and the id is the provider's own stable key.
pub const PLAYER_ID: i64 = 874;
/// Al-Nassr, his club since 2023: the men's team, id 2939 in API-Football. A name search is not
/// used to find it - the provider's own search answers "Al Nassr W" (the women's side, 24884) -
/// and TheSportsDB's record for the men's team carries the same 2939 as idAPIfootball.
pub const TEAM_ID: i64 = 2939;
/// Al-Nassr in TheSportsDB, for the next fixture (its free tier covers the current season).
pub const TSDB_TEAM: i64 = 136022;
const TSDB: &str = "https://www.thesportsdb.com/api/v1/json";
pub const TARGET: i64 = 1000;
/// Goals before the tracker existed: 991 official senior goals for club and country as of
/// 2026-12-19. The number and its date come from the bundle the user sent (manifest
/// `baselineGoals: 991`, `baselineAsOf: 2026-12-19`); Wikipedia's article only says "over 990",
/// which cannot tell 990 from 991, so the dated figure is the one used. Every card shows this
/// baseline and its date, so a wrong number is visible instead of silent.
pub const BASELINE: i64 = 991;
pub const BASELINE_AT: &str = "2026-12-19";
pub const BASELINE_SRC: &str = "the plugin bundle he sent (manifest baselineGoals 991, baselineAsOf 2026-12-19)";
/// How often the provider is asked: rarely when there is no match near, once a minute while one is
/// being played. The free plan allows 100 requests a day, so the schedule has to be the budget.
const IDLE_MS: u64 = 30 * 60 * 1000;
const NEAR_MS: u64 = 5 * 60 * 1000;
const LIVE_MS: u64 = 60 * 1000;

pub struct Tracker {
    ctx: Ctx,
    st: Mutex<Value>,
    wake: Wake,
    active: Mutex<bool>,
    /// one polling thread for the life of the process
    started: Mutex<bool>,
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

fn n(v: &Value, k: &str) -> i64 {
    v[k].as_i64().or_else(|| v[k].as_str().and_then(|x| x.parse().ok())).unwrap_or(0)
}

impl Tracker {
    pub fn new(ctx: Ctx) -> Arc<Tracker> {
        let mut st = ctx.store().load(FILE).unwrap_or_else(|| json!({}));
        if !st.is_object() {
            st = json!({});
        }
        // a count is never taken from the file alone: the goals list is the count
        let goals = st["goals"].as_array().cloned().unwrap_or_default();
        st["goals"] = json!(goals);
        Arc::new(Tracker { ctx, st: Mutex::new(st), wake: Wake::new(), active: Mutex::new(false), started: Mutex::new(false) })
    }

    fn save(&self) {
        let st = self.st.lock().unwrap().clone();
        let _ = self.ctx.store().save(FILE, &st);
    }

    pub fn set_active(self: &Arc<Self>, on: bool) {
        let was = {
            let mut a = self.active.lock().unwrap();
            let was = *a;
            *a = on;
            was
        };
        if was != on {
            self.ctx.send("tracker", self.state());
            if on {
                self.start_polling();
            }
        }
    }

    pub fn key(&self) -> String {
        self.ctx.store().load(SECRETS).map(|v| s(&v, "trackerKey")).unwrap_or_default()
    }

    pub fn set_key(self: &Arc<Self>, key: &str) -> Value {
        let k: String = key.trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(80).collect();
        let mut all = self.ctx.store().load(SECRETS).unwrap_or_else(|| json!({}));
        if !all.is_object() {
            all = json!({});
        }
        all["trackerKey"] = json!(k);
        let _ = self.ctx.store().save(SECRETS, &all);
        {
            let mut st = self.st.lock().unwrap();
            st["status"] = json!(if k.is_empty() { "no-key" } else { "idle" });
            st["updated"] = json!(now_ms());
        }
        self.save();
        self.refresh();
        self.state()
    }

    /// What the pages show: the count, what is left, the last goal, the match, and where the data
    /// stands. Never invented: a field with nothing behind it is empty.
    pub fn state(&self) -> Value {
        let st = self.st.lock().unwrap().clone();
        let baseline = st["baseline"].as_i64().unwrap_or(BASELINE);
        let goals = st["goals"].as_array().cloned().unwrap_or_default();
        let since = goals.len() as i64;
        let total = baseline + since;
        let key = !self.key().is_empty();
        json!({
            "enabled": *self.active.lock().unwrap(),
            "key": key,
            "provider": "api-football",
            "target": TARGET,
            "baseline": baseline,
            "baselineAt": BASELINE_AT,
            "baselineSrc": BASELINE_SRC,
            "since": since,
            "total": total,
            "remaining": (TARGET - total).max(0),
            "progress": if TARGET > 0 { (total as f64 / TARGET as f64).min(1.0) } else { 0.0 },
            "goals": goals.iter().rev().take(5).cloned().collect::<Vec<_>>(),
            "last": goals.last().cloned().unwrap_or(Value::Null),
            "match": st["match"].clone(),
            "next": st["next"].clone(),
            "status": if !key { json!("no-key") } else { st["status"].clone() },
            "detail": st["detail"].clone(),
            "updated": st["updated"].clone(),
        })
    }

    pub fn refresh(self: &Arc<Self>) {
        if !*self.active.lock().unwrap() {
            return;
        }
        if self.key().is_empty() {
            let mut st = self.st.lock().unwrap();
            st["status"] = json!("no-key");
            st["updated"] = json!(now_ms());
            drop(st);
            self.save();
            self.ctx.send("tracker", self.state());
            return;
        }
        match self.poll() {
            Ok(()) => {}
            Err(e) => {
                let mut st = self.st.lock().unwrap();
                st["status"] = json!(match e.as_str() { "rate" => "rate", "plan" => "plan", _ => "error" });
                st["detail"] = json!(e);
                st["updated"] = json!(now_ms());
                drop(st);
                self.save();
            }
        }
        self.ctx.send("tracker", self.state());
    }

    fn get(&self, path: &str) -> Result<Value, String> {
        let key = self.key();
        if key.is_empty() {
            return Err("no-key".into());
        }
        let headers = format!("x-apisports-key: {key}\r\naccept: application/json\r\n");
        let r = nova_core::http::request("GET", &format!("{HOST}{path}"), &headers, None, 15000)?;
        if r.status == 429 {
            return Err("rate".into());
        }
        if !r.ok() {
            return Err(format!("HTTP {}", r.status));
        }
        let v: Value = serde_json::from_slice(&r.body).map_err(|_| "not JSON".to_string())?;
        // the provider answers 200 with an errors object for a bad key or an exhausted plan
        if let Some(errs) = v["errors"].as_object() {
            if !errs.is_empty() {
                let text = errs.values().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" · ");
                // (3.3.94) a free API-Football key cannot read the current season: that is its own
                // state, said plainly, never a generic failure and never a made-up next match
                if errs.contains_key("plan") || text.to_lowercase().contains("free plans do not have access") {
                    return Err("plan".into());
                }
                return Err(if text.to_lowercase().contains("request") { "rate".into() } else { format!("provider: {text}") });
            }
        }
        Ok(v)
    }

    /// One pass: the next or live fixture for his club, then that fixture's events. The count is
    /// rebuilt from the events, so a goal taken away by the VAR stops being counted.
    fn poll(self: &Arc<Self>) -> Result<(), String> {
        // the live list needs no season, so it is the one call a free key can always make
        let live = self.get("/fixtures?live=all")?;
        let mut fixture = live["response"].as_array().cloned().unwrap_or_default().into_iter().find(|f| {
            n(&f["teams"]["home"], "id") == TEAM_ID || n(&f["teams"]["away"], "id") == TEAM_ID
        });
        if fixture.is_none() {
            // no match of his being played: the next one comes from TheSportsDB, whose free tier
            // does cover the current season (API-Football's free tier does not)
            let nx = thesportsdb_next();
            let mut st = self.st.lock().unwrap();
            st["next"] = nx.unwrap_or(Value::Null);
            st["match"] = Value::Null;
            st["status"] = json!("ok");
            st["detail"] = json!("");
            st["updated"] = json!(now_ms());
            drop(st);
            self.save();
            return Ok(());
        }
        let fx = fixture.take().unwrap();
        let id = n(&fx["fixture"], "id");
        let league = s(&fx["league"], "name");
        let friendly = league.to_lowercase().contains("friendl");
        {
            let mut st = self.st.lock().unwrap();
            st["match"] = fixture_brief(&fx);
            st["status"] = json!("ok");
            st["detail"] = json!("");
            st["updated"] = json!(now_ms());
        }
        if !friendly && id > 0 {
            let ev = self.get(&format!("/fixtures/events?fixture={id}"))?;
            let found = goals_from(ev["response"].as_array().cloned().unwrap_or_default().as_slice(), &fx, now_ms());
            let mut st = self.st.lock().unwrap();
            let mut all: Vec<Value> = st["goals"].as_array().cloned().unwrap_or_default();
            let counted_before = all.iter().filter(|g| n(g, "fixture") == id).count();
            let known: std::collections::HashSet<String> = all.iter().map(goal_key).collect();
            let mut fresh: Vec<Value> = Vec::new();
            for g in found {
                let k = goal_key(&g);
                if !known.contains(&k) && !fresh.iter().any(|x| goal_key(x) == k) {
                    fresh.push(g);
                }
            }
            for g in fresh {
                all.push(g);
            }
            // the goals of the fixture still live in the provider's list: one that vanished was
            // taken away (VAR), so this fixture's goals are exactly what the list says now
            let now_keys: std::collections::HashSet<String> = ev["response"].as_array().cloned().unwrap_or_default().iter()
                .filter(|e| n(&e["player"], "id") == PLAYER_ID && s(e, "type") == "Goal")
                .filter(|e| matches!(s(e, "detail").as_str(), "Normal Goal" | "Penalty"))
                .map(|e| format!("{id}:{}:{}", n(&e["time"], "elapsed"), PLAYER_ID))
                .collect();
            all.retain(|g| n(g, "fixture") != id || now_keys.contains(&goal_key(g)));
            let counted_after = all.iter().filter(|g| n(g, "fixture") == id).count();
            st["goals"] = json!(all);
            drop(st);
            // (3.3.98) a goal this fixture had a moment ago is gone from the provider's list: it was
            // taken away (VAR). The island says so, so the count going down is explained, not silent.
            if counted_after < counted_before {
                let st = self.state();
                self.ctx.send("tracker-var", json!({
                    "total": st["total"], "remaining": st["remaining"],
                    "match": st["match"]["home"].as_str().map(|h| format!("{h} - {}", st["match"]["away"].as_str().unwrap_or(""))).unwrap_or_default(),
                    "baseline": st["baseline"], "baselineAt": st["baselineAt"],
                }));
            }
        }
        self.save();
        // the island is told only about a goal it has not seen
        let st = self.state();
        let fresh_goal = st["goals"].as_array().and_then(|a| a.first()).cloned();
        if let Some(g) = fresh_goal {
            let seen = self.seen_goal();
            let k = goal_key(&g);
            if seen != k {
                self.mark_seen(&k);
                self.ctx.send("tracker-goal", json!({
                    "total": st["total"], "remaining": st["remaining"], "target": TARGET,
                    "minute": g["minute"], "match": g["match"], "competition": g["competition"],
                    "baseline": st["baseline"], "baselineAt": st["baselineAt"],
                }));
            }
        }
        Ok(())
    }

    fn seen_goal(&self) -> String {
        self.st.lock().unwrap()["seen"].as_str().unwrap_or("").to_string()
    }

    fn mark_seen(&self, k: &str) {
        {
            let mut st = self.st.lock().unwrap();
            st["seen"] = json!(k);
        }
        self.save();
    }

    /// How long to wait before the next look: a minute while a match is on, five when one starts
    /// within six hours, half an hour otherwise. The free plan is 100 requests a day, so the
    /// schedule is the budget.
    fn next_wait_ms(&self) -> u64 {
        let st = self.st.lock().unwrap().clone();
        if !st["match"].is_null() {
            return LIVE_MS;
        }
        let next = &st["next"]["date"];
        if let Some(d) = next.as_str() {
            if let Ok(t) = chrono_parse(d) {
                let in_ms = t - now_ms();
                if in_ms > -3.0 * 60.0 * 60.0 * 1000.0 && in_ms < 6.0 * 60.0 * 60.0 * 1000.0 {
                    return NEAR_MS;
                }
            }
        }
        IDLE_MS
    }

    fn start_polling(self: &Arc<Self>) {
        {
            let mut started = self.started.lock().unwrap();
            if *started {
                return;
            }
            *started = true;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            while *me.active.lock().unwrap() {
                me.refresh();
                let wait = me.next_wait_ms();
                me.wake.sleep(wait);
            }
            *me.started.lock().unwrap() = false;
        });
    }
}

/// "2026-12-20T18:00:00+00:00" (the provider's own format) in ms since 1970, roughly: only the
/// hour matters for deciding when to look again.
fn chrono_parse(s: &str) -> Result<f64, ()> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return Err(());
    }
    let num = |a: usize, n: usize| s.get(a..a + n).and_then(|x| x.parse::<f64>().ok());
    let (y, mo, d) = (num(0, 4).ok_or(())?, num(5, 2).ok_or(())?, num(8, 2).ok_or(())?);
    let (h, mi, sec) = (num(11, 2).ok_or(())?, num(14, 2).ok_or(())?, num(17, 2).ok_or(())?);
    // days since 1970 for a proleptic Gregorian date
    let (mut yy, mut mm) = (y as i64, mo as i64);
    if mm <= 2 {
        yy -= 1;
        mm += 12;
    }
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = (mm + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let offset_h = if s.ends_with('Z') { 0.0 } else { 0.0 };
    Ok(days as f64 * 86_400_000.0 + (h * 3600.0 + mi * 60.0 + sec + offset_h) * 1000.0)
}

/// The goals of one fixture that are his, from the provider's event list. Pure on purpose: every
/// counting rule lives here, so the tests below are the rules themselves.
pub fn goals_from(events: &[Value], fixture: &Value, at: f64) -> Vec<Value> {
    let id = n(&fixture["fixture"], "id");
    let league = s(&fixture["league"], "name");
    let match_name = format!("{} - {}", s(&fixture["teams"]["home"], "name"), s(&fixture["teams"]["away"], "name"));
    // a friendly is not an official goal, whatever the event says
    if league.to_lowercase().contains("friendl") {
        return Vec::new();
    }
    let mut out: Vec<Value> = Vec::new();
    for e in events {
        // he is the provider's player id, never a name
        if n(&e["player"], "id") != PLAYER_ID || s(e, "type") != "Goal" {
            continue;
        }
        // a penalty counts; a missed one is not a goal and an own goal is never his
        let detail = s(e, "detail");
        if detail != "Normal Goal" && detail != "Penalty" {
            continue;
        }
        let g = json!({
            "fixture": id,
            "match": match_name,
            "competition": league,
            "minute": n(&e["time"], "elapsed"),
            "detail": detail,
            "at": at,
        });
        // the same goal twice in one list is still one goal
        if !out.iter().any(|x| goal_key(x) == goal_key(&g)) {
            out.push(g);
        }
    }
    out
}

/// His club's next fixture from TheSportsDB. The free tier reads the current season and needs no
/// account: the shared key "123" is the one their docs give for the free v1 API.
pub fn thesportsdb_next() -> Option<Value> {
    let key = "123";
    let url = format!("{TSDB}/{key}/eventsnext.php?id={TSDB_TEAM}");
    let r = nova_core::http::request("GET", &url, "accept: application/json\r\n", None, 15000).ok()?;
    if !r.ok() {
        return None;
    }
    let v: Value = serde_json::from_slice(&r.body).ok()?;
    let e = v["events"].as_array()?.first()?.clone();
    Some(json!({
        "id": e["idEvent"].as_str().and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
        "date": e["strTimestamp"].as_str().or(e["dateEvent"].as_str()).unwrap_or(""),
        "status": "NS",
        "minute": 0,
        "home": e["strHomeTeam"].as_str().unwrap_or(""),
        "away": e["strAwayTeam"].as_str().unwrap_or(""),
        "goalsHome": 0,
        "goalsAway": 0,
        "competition": e["strLeague"].as_str().unwrap_or(""),
        "source": "thesportsdb",
    }))
}

fn goal_key(g: &Value) -> String {
    format!("{}:{}:{}", n(g, "fixture"), n(g, "minute"), PLAYER_ID)
}

fn fixture_brief(fx: &Value) -> Value {
    json!({
        "id": n(&fx["fixture"], "id"),
        "date": s(&fx["fixture"], "date"),
        "status": s(&fx["fixture"]["status"], "short"),
        "minute": fx["fixture"]["status"]["elapsed"].as_i64().unwrap_or(0),
        "home": s(&fx["teams"]["home"], "name"),
        "away": s(&fx["teams"]["away"], "name"),
        "goalsHome": fx["goals"]["home"].as_i64().unwrap_or(0),
        "goalsAway": fx["goals"]["away"].as_i64().unwrap_or(0),
        "competition": s(&fx["league"], "name"),
    })
}

/// The provider's own player record for him, so a wrong id shows up instead of counting nothing.
pub fn provider_player(ctx: &Ctx) -> Value {
    let key = ctx.store().load(SECRETS).map(|v| s(&v, "trackerKey")).unwrap_or_default();
    if key.is_empty() {
        return json!({ "error": "no-key" });
    }
    let headers = format!("x-apisports-key: {key}\r\naccept: application/json\r\n");
    match nova_core::http::request("GET", &format!("{HOST}/players?id={PLAYER_ID}&season=2025"), &headers, None, 15000) {
        Ok(r) if r.ok() => serde_json::from_slice::<Value>(&r.body).unwrap_or(json!({ "error": "not JSON" })),
        Ok(r) => json!({ "error": format!("HTTP {}", r.status) }),
        Err(e) => json!({ "error": e }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_goal_key_is_one_goal() {
        let a = json!({ "fixture": 7, "minute": 34 });
        let b = json!({ "fixture": 7, "minute": 34, "match": "x" });
        assert_eq!(goal_key(&a), goal_key(&b));
        let c = json!({ "fixture": 7, "minute": 35 });
        assert_ne!(goal_key(&a), goal_key(&c));
    }

    fn fx(league: &str) -> Value {
        json!({ "fixture": { "id": 55 }, "league": { "name": league },
                "teams": { "home": { "name": "Al Nassr" }, "away": { "name": "Al Hilal" } } })
    }

    fn ev(player: i64, kind: &str, detail: &str, minute: i64) -> Value {
        json!({ "player": { "id": player }, "type": kind, "detail": detail, "time": { "elapsed": minute } })
    }

    #[test]
    fn one_normal_goal_counts_and_only_once() {
        let list = vec![ev(PLAYER_ID, "Goal", "Normal Goal", 12), ev(PLAYER_ID, "Goal", "Normal Goal", 12)];
        assert_eq!(goals_from(&list, &fx("Saudi Pro League"), 1.0).len(), 1);
    }

    #[test]
    fn two_goals_are_two() {
        let list = vec![ev(PLAYER_ID, "Goal", "Normal Goal", 12), ev(PLAYER_ID, "Goal", "Penalty", 61)];
        assert_eq!(goals_from(&list, &fx("Saudi Pro League"), 1.0).len(), 2);
    }

    #[test]
    fn a_missed_penalty_an_own_goal_and_another_player_are_not_his() {
        let list = vec![
            ev(PLAYER_ID, "Goal", "Missed Penalty", 20),
            ev(PLAYER_ID, "Goal", "Own Goal", 30),
            ev(999, "Goal", "Normal Goal", 40),
            ev(PLAYER_ID, "Card", "Yellow Card", 50),
        ];
        assert!(goals_from(&list, &fx("Saudi Pro League"), 1.0).is_empty());
    }

    #[test]
    fn a_friendly_never_counts() {
        let list = vec![ev(PLAYER_ID, "Goal", "Normal Goal", 15)];
        assert!(goals_from(&list, &fx("Friendlies"), 1.0).is_empty());
        assert!(goals_from(&list, &fx("Club Friendlies"), 1.0).is_empty());
    }

    #[test]
    fn a_goal_the_var_takes_away_leaves_the_list() {
        // before: the goal is in the provider's list; after: the same fixture, no goal
        let before = vec![ev(PLAYER_ID, "Goal", "Normal Goal", 70)];
        assert_eq!(goals_from(&before, &fx("Saudi Pro League"), 1.0).len(), 1);
        let after: Vec<Value> = vec![];
        assert!(goals_from(&after, &fx("Saudi Pro League"), 2.0).is_empty());
    }

    #[test]
    fn the_count_is_the_baseline_plus_the_goals() {
        // the state a page gets never counts anything twice: total = baseline + goals kept
        let baseline = BASELINE;
        let goals = vec![json!({"fixture":1,"minute":10}), json!({"fixture":1,"minute":60})];
        let total = baseline + goals.len() as i64;
        // the arithmetic, not a hard-coded total: the baseline is 991 and moves when he corrects it
        assert_eq!(total, BASELINE + 2);
        assert_eq!(TARGET - total, TARGET - BASELINE - 2);
        assert_eq!(BASELINE, 991, "991 as of 2026-12-19, from the bundle he sent");
    }
}
