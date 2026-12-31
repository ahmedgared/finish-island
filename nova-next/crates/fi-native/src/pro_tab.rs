//! (3.6.57) «برو» inside the capsule itself, as Ahmed asked («لا في الكبسولة»): the
//! account's real state — signed in or not, the plan or trial, its end — read from
//! the same accounts service Settings uses (/api/me with the saved token). Nothing
//! here decides what a plan allows and no subscription logic changes: the service
//! answers, this shows it, and the buttons take him to Settings' Pro section or the
//! accounts site to sign in, activate, or subscribe.
use serde_json::Value;

/// What the Pro tab shows.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct View {
    /// the saved account email, when he signed in
    pub email: String,
    pub signed_in: bool,
    /// the service's word: Some(true) a live plan/trial, Some(false) none or ended,
    /// None not asked yet or the service did not answer
    pub entitled: Option<bool>,
    /// the plan's Arabic name, when the service named one
    pub plan: String,
    /// its end date (yyyy-mm-dd), when it has one
    pub expires: String,
    pub checking: bool,
}

impl View {
    /// From what the island already keeps: the saved email/token and the last
    /// entitlement Settings recorded. The live answer replaces it on refresh.
    pub fn from_features(f: &Value) -> View {
        let email = f["acctEmail"].as_str().unwrap_or("").to_string();
        let signed_in = !f["acctToken"].as_str().unwrap_or("").is_empty();
        View {
            email,
            signed_in,
            entitled: if signed_in { Some(f["entitled"] == Value::Bool(true)) } else { None },
            ..Default::default()
        }
    }

    /// The service's /api/me answer, whole: status and body as accounts::call_via
    /// returns them. An unreachable service keeps the last known state.
    pub fn apply_me(&mut self, answer: &Value) {
        self.checking = false;
        if answer["status"].as_u64() != Some(200) {
            return;
        }
        let body = &answer["body"];
        if let Some(email) = body["email"].as_str().filter(|e| !e.is_empty()) {
            self.email = email.to_string();
            self.signed_in = true;
        }
        let e = &body["entitlement"];
        self.entitled = Some(e["active"] == Value::Bool(true));
        self.plan = match e["plan"].as_str().unwrap_or("") {
            "lifetime" => "مدى الحياة".into(),
            "trial" => "فترة تجريبية".into(),
            "year" | "yearly" => "سنة".into(),
            "3m" | "quarter" => "٣ شهور".into(),
            "" => String::new(),
            other => other.to_string(),
        };
        self.expires = e["expires_at"].as_str().unwrap_or("").chars().take(10).collect();
    }

    /// The headline, honestly: never a plan the service did not say.
    pub fn headline(&self) -> &'static str {
        match (self.signed_in, self.entitled) {
            (_, Some(true)) => "برو شغال",
            (true, Some(false)) => "مفيش اشتراك ساري",
            (true, None) => "حسابك مسجل",
            (false, _) => "برو مش مفعّل",
        }
    }

    /// The line under it.
    pub fn detail(&self) -> String {
        if self.checking {
            return "بنتأكد من حسابك…".into();
        }
        match (self.signed_in, self.entitled) {
            (_, Some(true)) => {
                let plan = if self.plan.is_empty() { "اشتراك ساري".to_string() } else { format!("خطة {}", self.plan) };
                if self.expires.is_empty() || self.plan == "مدى الحياة" {
                    plan
                } else {
                    format!("{plan} · لحد {}", self.expires)
                }
            }
            (true, Some(false)) => "اشترك أو فعّل كود عشان تفتح مزايا برو".into(),
            (true, None) => "مش قادرين نوصل للخدمة دلوقتي".into(),
            (false, _) => "سجّل دخول أو فعّل كود من قسم برو".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn signed_out_is_honest() {
        let v = View::from_features(&json!({ "acctEmail": "", "acctToken": "" }));
        assert!(!v.signed_in && v.entitled.is_none());
        assert_eq!(v.headline(), "برو مش مفعّل");
    }

    #[test]
    fn a_live_plan_shows_its_end() {
        let mut v = View::from_features(&json!({ "acctEmail": "a@b.c", "acctToken": "t", "entitled": true }));
        v.apply_me(&json!({ "status": 200, "body": { "email": "a@b.c", "entitlement": { "active": true, "plan": "3m", "expires_at": "2027-03-31T00:00:00Z" } } }));
        assert_eq!(v.headline(), "برو شغال");
        assert!(v.detail().contains("2027-03-31"), "{}", v.detail());
    }

    #[test]
    fn lifetime_has_no_end_and_trial_is_named() {
        let mut v = View::default();
        v.apply_me(&json!({ "status": 200, "body": { "email": "a@b.c", "entitlement": { "active": true, "plan": "lifetime" } } }));
        assert_eq!(v.detail(), "خطة مدى الحياة");
        v.apply_me(&json!({ "status": 200, "body": { "entitlement": { "active": true, "plan": "trial", "expires_at": "2027-01-14" } } }));
        assert!(v.detail().contains("فترة تجريبية"), "{}", v.detail());
    }

    #[test]
    fn no_answer_keeps_the_last_known_state() {
        let mut v = View::from_features(&json!({ "acctEmail": "a@b.c", "acctToken": "t", "entitled": true }));
        v.checking = true;
        v.apply_me(&json!({ "status": 0, "error": "unreachable" }));
        assert_eq!(v.entitled, Some(true));
        assert!(!v.checking);
        v.apply_me(&json!({ "status": 200, "body": { "entitlement": { "active": false, "plan": "3m" } } }));
        assert_eq!(v.headline(), "مفيش اشتراك ساري");
    }
}
