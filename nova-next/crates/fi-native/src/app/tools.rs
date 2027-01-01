//! (3.6.64) «أدوات» — Ahmed: «وين ميزات دي… لا اعمل كله مرة واحدة». Every
//! tool he listed, in one tab: ديني (Kahf Friday, tasbih, Ramadan imsakiya,
//! fasting reminders, zakat, qibla), صوت وشاشة (per-app sound and device
//! switching already lived in the Sound tab and are surfaced here, mic mute
//! Ctrl+Alt+K, sleep timer, keep-awake, presentation mode), أدوات سريعة
//! (calculator/units, currency/gold + price alert, ruler/colour picker,
//! emoji, layout fixer, snippets, kill a hung app), ملفات (shelf zip/unzip,
//! image convert, PDF merge, disk + temp cleanup), حياة يومية (bills,
//! countdowns, habits, shipment, rain/heat alerts). State persists in
//! tools.json; reminders check once a second in second().
use super::*;
use crate::{tools_files, tools_logic, tools_tab::{Btn, View as ToolsView}};

/// The tools' own state, saved in tools.json.
#[derive(Clone, Default)]
pub(super) struct ToolsState {
    pub cat: usize,
    pub tool: u32,
    pub msg: String,
    // ديني
    pub kahf_on: bool,
    pub fasting_on: bool,
    pub tasbih: u32,
    pub dhikr: usize,
    pub tasbih_target: u32,
    pub zakat_kind: usize, // 0 money, 1 gold grams, 2 silver grams
    // صوت وشاشة
    pub sleep_until: Option<Instant>,
    pub keep_until: Option<Instant>,
    pub presentation: bool,
    // أسعار
    pub prices: Option<Value>,
    pub prices_at: f64,
    pub price_alert: f64, // USD/EGP threshold, 0 = off
    pub price_alerted: bool,
    // ملفات
    pub shelf: Vec<PathBuf>,
    pub disk_alert_gb: f64,
    // حياة يومية
    pub snippets: Vec<String>,
    pub bills: Vec<(String, u32, f64)>, // name, day of month, amount
    pub habits: Vec<(String, String, u32)>, // name, last done yyyy-mm-dd, streak
    pub shipment: String,
    pub weather_alerts: bool,
    /// "yyyy-mm-dd:kind" of the last daily reminder shown, so it shows once
    pub reminded: String,
    pub disk_checked: f64,
}

impl ToolsState {
    pub fn load(dir: &Path) -> ToolsState {
        let v: Value = std::fs::read(dir.join("tools.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        ToolsState {
            kahf_on: v["kahf"].as_bool().unwrap_or(true),
            fasting_on: v["fasting"].as_bool().unwrap_or(true),
            tasbih: v["tasbih"].as_u64().unwrap_or(0) as u32,
            dhikr: v["dhikr"].as_u64().unwrap_or(0) as usize % tools_logic::DHIKR.len(),
            tasbih_target: v["tasbihTarget"].as_u64().unwrap_or(33) as u32,
            price_alert: v["priceAlert"].as_f64().unwrap_or(0.0),
            shelf: v["shelf"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(PathBuf::from)).filter(|p| p.exists()).collect()).unwrap_or_default(),
            disk_alert_gb: v["diskAlertGb"].as_f64().unwrap_or(10.0),
            snippets: v["snippets"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default(),
            bills: v["bills"].as_array().map(|a| a.iter().filter_map(|b| Some((b[0].as_str()?.to_string(), b[1].as_u64()? as u32, b[2].as_f64().unwrap_or(0.0)))).collect()).unwrap_or_default(),
            habits: v["habits"].as_array().map(|a| a.iter().filter_map(|b| Some((b[0].as_str()?.to_string(), b[1].as_str().unwrap_or("").to_string(), b[2].as_u64().unwrap_or(0) as u32))).collect()).unwrap_or_default(),
            shipment: s("shipment"),
            weather_alerts: v["weatherAlerts"].as_bool().unwrap_or(true),
            reminded: s("reminded"),
            ..Default::default()
        }
    }

    pub fn save(&self, dir: &Path) {
        let v = json!({
            "kahf": self.kahf_on, "fasting": self.fasting_on,
            "tasbih": self.tasbih, "dhikr": self.dhikr, "tasbihTarget": self.tasbih_target,
            "priceAlert": self.price_alert,
            "shelf": self.shelf.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>(),
            "diskAlertGb": self.disk_alert_gb,
            "snippets": self.snippets,
            "bills": self.bills.iter().map(|b| json!([b.0, b.1, b.2])).collect::<Vec<_>>(),
            "habits": self.habits.iter().map(|h| json!([h.0, h.1, h.2])).collect::<Vec<_>>(),
            "shipment": self.shipment, "weatherAlerts": self.weather_alerts,
            "reminded": self.reminded,
        });
        let _ = std::fs::write(dir.join("tools.json"), v.to_string());
    }
}

/// Today as (yyyy-mm-dd, weekday 0=Sunday, hour, minute, day of month).
fn today() -> (String, u32, u32, u32, u32) {
    let t = unsafe { GetLocalTime() };
    (format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay), t.wDayOfWeek as u32, t.wHour as u32, t.wMinute as u32, t.wDay as u32)
}

/// The Hijri (day, month, words) of a civil date offset in days from today.
fn hijri(offset: i64) -> (u32, u32, String) {
    let t = unsafe { GetLocalTime() };
    let day = nova_prayer::Day { y: t.wYear as i32, m: t.wMonth as u32, d: t.wDay as u32 };
    let (words, month) = nova_prayer::hijri_of(day, offset, "islamic-umalqura");
    let d = words.split(' ').next().and_then(|x| x.parse().ok()).unwrap_or(0);
    (d, month, words)
}

impl App {
    /// Rebuild the Tools tab's view from state (called on select, on actions,
    /// and once a second while it is open so countdowns move).
    pub(super) fn show_tools(&mut self) {
        if self.facts.tab != TOOLS {
            return;
        }
        let st = &self.tools;
        let mut v = ToolsView { cat: st.cat, tool: st.tool, msg: st.msg.clone(), ..Default::default() };
        let input = self.facts.lists.write.text.clone();
        let line = |v: &mut ToolsView, a: &str, b: String| v.lines.push((a.to_string(), b));
        match st.tool {
            0 => {}
            1 => {
                v.title = "سورة الكهف".into();
                let (_, wd, ..) = today();
                line(&mut v, "النهارده", if wd == 5 { "الجمعة — نور ما بين الجمعتين".into() } else { "مش الجمعة".into() });
                line(&mut v, "التنبيه", if st.kahf_on { "شغال: كل جمعة 9 الصبح".into() } else { "مقفول".into() });
                v.buttons = vec![Btn::lit(101, if st.kahf_on { "اقفل التنبيه" } else { "شغّل التنبيه" }), Btn::new(102, "اقرأها دلوقتي")];
            }
            2 => {
                v.title = "المسبحة".into();
                v.big = format!("{}", st.tasbih);
                line(&mut v, "الذكر", tools_logic::DHIKR[st.dhikr].into());
                line(&mut v, "الهدف", format!("{} · Ctrl+Alt+T يعدّ من الكيبورد", st.tasbih_target));
                v.buttons = vec![Btn::lit(201, "سبّح +1"), Btn::new(202, "الذكر اللي بعده"), Btn::new(203, "الهدف"), Btn::new(204, "تصفير")];
            }
            3 => {
                v.title = "إمساكية رمضان".into();
                let (_, month, words) = hijri(0);
                line(&mut v, "الهجري", words);
                if let Some(p) = self.facts.prayer.clone() {
                    if let Some(r) = &p.ramadan {
                        line(&mut v, "رمضان", r.clone());
                    }
                    for row in p.rows.iter().filter(|r| r.name == "الإمساك" || r.name == "الفجر" || r.name == "المغرب") {
                        line(&mut v, &row.name.clone(), row.time.clone());
                    }
                } else {
                    line(&mut v, "المواقيت", "لسه بتتحمّل".into());
                }
                if month != 9 {
                    line(&mut v, "رمضان", "لسه ما جاش — العدّاد بيشتغل في رمضان".into());
                }
                v.buttons = vec![Btn::new(301, "تبويب الصلاة")];
            }
            4 => {
                v.title = "صيام تطوع".into();
                let (_, wd, ..) = today();
                let (hd, _, _) = hijri(1);
                let tomorrow = tools_logic::fasting_tomorrow((wd + 1) % 7, hd);
                line(&mut v, "بكره", tomorrow.map_or("مش يوم صيام تطوع".into(), |r| format!("صيام: {r}")));
                let (hd0, _, words) = hijri(0);
                line(&mut v, "الهجري", format!("{words}{}", if tools_logic::is_white_day(hd0) { " · من الأيام البيض" } else { "" }));
                line(&mut v, "التنبيه", if st.fasting_on { "شغال: الليلة اللي قبلها 8 بالليل".into() } else { "مقفول".into() });
                v.buttons = vec![Btn::lit(401, if st.fasting_on { "اقفل التنبيه" } else { "شغّل التنبيه" })];
            }
            5 => {
                v.title = "حاسبة الزكاة".into();
                let kinds = ["مال (جنيه)", "دهب (جرام)", "فضة (جرام)"];
                line(&mut v, "النوع", kinds[st.zakat_kind].into());
                line(&mut v, "النصاب", match st.zakat_kind { 1 => "85 جرام دهب".into(), 2 => "595 جرام فضة".into(), _ => "قيمة 85 جرام دهب".into() });
                if let Some(g) = self.gold_gram_egp() {
                    line(&mut v, "جرام الدهب 24", format!("{} جنيه", tools_logic::fmt_num(g)));
                    line(&mut v, "نصاب المال", format!("{} جنيه", tools_logic::fmt_num(g * 85.0)));
                }
                v.hint = "اكتب المبلغ أو الجرامات ودوس احسب".into();
                v.buttons = vec![Btn::lit(501, "احسب الزكاة"), Btn::new(502, "غيّر النوع"), Btn::new(503, "حدّث سعر الدهب")];
            }
            6 => {
                v.title = "اتجاه القبلة".into();
                match self.location() {
                    Some((lat, lon, city)) => {
                        let deg = tools_logic::qibla_degrees(lat, lon);
                        v.big = format!("{deg:.0}°");
                        v.compass = Some(deg as f32);
                        line(&mut v, "من", city);
                        line(&mut v, "الاتجاه", format!("{deg:.1}° من الشمال مع عقارب الساعة"));
                    }
                    None => line(&mut v, "المكان", "مش معروف — حدّده من الإعدادات".into()),
                }
            }
            10 => {
                v.title = "صوت كل برنامج".into();
                line(&mut v, "موجود", "في تبويب الصوت: كل برنامج شغّال له شريط صوت".into());
                v.buttons = vec![Btn::lit(1001, "افتح تبويب الصوت")];
            }
            11 => {
                v.title = "السماعة والمايك".into();
                line(&mut v, "موجود", "في تبويب الصوت: «بيشغّل على» و«بيستخدم»".into());
                line(&mut v, "بدوسة واحدة", "تختار الجهاز فيبقى الافتراضي".into());
                v.buttons = vec![Btn::lit(1001, "افتح تبويب الصوت")];
            }
            12 => {
                v.title = "كتم المايك".into();
                v.big = if self.facts.mic_off { "المايك مقفول".into() } else { "المايك شغال".into() };
                line(&mut v, "الاختصار العام", "Ctrl+Alt+K من أي مكان".into());
                line(&mut v, "العلامة", "نقطة حمرا على الجزيرة وهي مقفولة".into());
                v.buttons = vec![Btn::lit(1201, if self.facts.mic_off { "شغّل المايك" } else { "اقفل المايك" })];
            }
            13 => {
                v.title = "مؤقت النوم".into();
                match st.sleep_until {
                    Some(until) => {
                        let left = until.saturating_duration_since(Instant::now()).as_secs();
                        v.big = format!("{}:{:02}", left / 60, left % 60);
                        line(&mut v, "هيوقف", "الراديو والأغنية لما يخلص".into());
                    }
                    None => line(&mut v, "الحالة", "مش شغال".into()),
                }
                v.buttons = vec![Btn::new(1301, "15 دقيقة"), Btn::new(1302, "30 دقيقة"), Btn::new(1303, "60 دقيقة"), Btn::lit(1304, "إلغاء")];
            }
            14 => {
                v.title = "منع السكون".into();
                match st.keep_until {
                    Some(until) => {
                        let left = until.saturating_duration_since(Instant::now()).as_secs();
                        v.big = format!("{}:{:02}", left / 60, left % 60);
                        line(&mut v, "الحالة", "الجهاز صاحي ومش هينام".into());
                    }
                    None => line(&mut v, "الحالة", "مش شغال".into()),
                }
                v.buttons = vec![Btn::new(1401, "30 دقيقة"), Btn::new(1402, "ساعة"), Btn::new(1403, "3 ساعات"), Btn::lit(1404, "إلغاء")];
            }
            15 => {
                v.title = "وضع العرض".into();
                v.big = if st.presentation { "شغال".into() } else { "مقفول".into() };
                line(&mut v, "بيعمل إيه", "يخفي تنبيهات الجزيرة وانت بتشارك الشاشة".into());
                line(&mut v, "تلقائي", "الشاشة الكاملة بتخفيها أصلاً من الإعدادات".into());
                v.buttons = vec![Btn::lit(1501, if st.presentation { "اقفل وضع العرض" } else { "شغّل وضع العرض" })];
            }
            20 => {
                v.title = "آلة حاسبة ومحوّل وحدات".into();
                line(&mut v, "حساب", "اكتب 12*3+4 ودوس احسب".into());
                line(&mut v, "تحويل", "اكتب 5 km to mi أو 100 c to f".into());
                v.hint = "عملية حسابية أو تحويل وحدات".into();
                v.buttons = vec![Btn::lit(2001, "احسب / حوّل"), Btn::new(2002, "انسخ الناتج")];
            }
            21 => {
                v.title = "عملات ودهب".into();
                match &st.prices {
                    Some(p) => {
                        let g = |k: &str| p[k].as_f64().map_or("—".into(), tools_logic::fmt_num);
                        line(&mut v, "الدولار", format!("{} جنيه", g("USD")));
                        line(&mut v, "اليورو", format!("{} جنيه", g("EUR")));
                        line(&mut v, "الريال السعودي", format!("{} جنيه", g("SAR")));
                        line(&mut v, "جرام دهب 21", format!("{} جنيه", g("GOLD21")));
                        line(&mut v, "آخر تحديث", p["at"].as_str().unwrap_or("").into());
                    }
                    None => line(&mut v, "الأسعار", "دوس تحديث عشان تجيبها".into()),
                }
                line(&mut v, "تنبيه السعر", if st.price_alert > 0.0 { format!("لما الدولار يوصل {} جنيه", tools_logic::fmt_num(st.price_alert)) } else { "مقفول — اكتب سعر ودوس تنبيه".into() });
                v.hint = "سعر تنبيه للدولار بالجنيه".into();
                v.buttons = vec![Btn::lit(2101, "تحديث الأسعار"), Btn::new(2102, "حط التنبيه"), Btn::new(2103, "شيل التنبيه")];
            }
            22 => {
                v.title = "مسطرة وقطّارة ألوان".into();
                line(&mut v, "قطّارة", "دوس وبعدين دوس على أي حتة في الشاشة".into());
                line(&mut v, "مسطرة", "دوس وبعدين اسحب بين نقطتين".into());
                v.buttons = vec![Btn::lit(2201, "قطّارة ألوان"), Btn::new(2202, "مسطرة")];
            }
            23 => {
                v.title = "إيموجي ورموز".into();
                v.buttons = tools_logic::EMOJI.iter().enumerate().map(|(i, e)| Btn::new(2300 + i as u32, *e)).collect();
            }
            24 => {
                v.title = "تصحيح اللغة".into();
                line(&mut v, "مثال", "hgsghl بتبقى السلام والعكس".into());
                if !input.is_empty() {
                    line(&mut v, "الناتج", tools_logic::layout_fix(&input));
                }
                v.hint = "الصق أو اكتب النص الغلط".into();
                v.buttons = vec![Btn::lit(2401, "صحّح وانسخ"), Btn::new(2402, "صحّح الحافظة")];
            }
            25 => {
                v.title = "نصوص جاهزة".into();
                if st.snippets.is_empty() {
                    line(&mut v, "فاضية", "اكتب نص ودوس إضافة".into());
                }
                for (i, s) in st.snippets.iter().take(5).enumerate() {
                    line(&mut v, &format!("نص {}", i + 1), s.chars().take(42).collect());
                }
                v.hint = "نص جديد يتحفظ".into();
                v.buttons = (0..st.snippets.len().min(5)).map(|i| Btn::new(2500 + i as u32, format!("انسخ {}", i + 1)))
                    .chain([Btn::lit(2510, "إضافة"), Btn::new(2511, "امسح الأخير")]).collect();
            }
            26 => {
                v.title = "إنهاء برنامج معلّق".into();
                for (i, (name, cpu, mem)) in self.top_processes().iter().take(5).enumerate() {
                    line(&mut v, name, format!("{cpu:.0}% · {mem:.0} MB"));
                    let _ = i;
                }
                v.buttons = (0..5).map(|i| Btn::new(2600 + i as u32, format!("اقفل {}", i + 1))).chain([Btn::lit(2610, "تحديث")]).collect();
            }
            30 => {
                v.title = "رف الملفات".into();
                if st.shelf.is_empty() {
                    line(&mut v, "الرف فاضي", "اسحب ملفات على الجزيرة أو دوس اختيار".into());
                }
                for p in st.shelf.iter().take(5) {
                    line(&mut v, "ملف", p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()));
                }
                line(&mut v, "على الرف", format!("{} ملف", st.shelf.len()));
                v.buttons = vec![Btn::lit(3001, "اختيار ملفات"), Btn::new(3002, "ضغط ZIP"), Btn::new(3003, "فك ضغط"), Btn::new(3004, "فضّي الرف")];
            }
            31 => {
                v.title = "تحويل وتصغير الصور".into();
                line(&mut v, "بيحوّل", "أول صورة على الرف (من رف الملفات)".into());
                v.buttons = vec![Btn::new(3101, "PNG"), Btn::new(3102, "JPG"), Btn::new(3103, "JPG صغيرة 800"), Btn::lit(3104, "اختيار صورة")];
            }
            32 => {
                v.title = "دمج PDF".into();
                let pdfs = st.shelf.iter().filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"))).count();
                line(&mut v, "على الرف", format!("{pdfs} ملف PDF"));
                line(&mut v, "الترتيب", "زي ترتيبهم على الرف".into());
                v.buttons = vec![Btn::lit(3201, "ادمجهم"), Btn::new(3202, "اختيار ملفات")];
            }
            33 => {
                v.title = "مساحة الهارد".into();
                match tools_files::disk_free_gb() {
                    Some((free, total)) => {
                        v.big = format!("{free:.0} GB فاضي");
                        line(&mut v, "من", format!("{total:.0} GB"));
                    }
                    None => line(&mut v, "المساحة", "مش عارفين نقراها".into()),
                }
                line(&mut v, "ملفات مؤقتة", format!("{:.0} MB", tools_files::temp_size_mb()));
                line(&mut v, "تنبيه لما يقل عن", format!("{:.0} GB", st.disk_alert_gb));
                v.hint = "حد التنبيه بالجيجا".into();
                v.buttons = vec![Btn::lit(3301, "نضّف المؤقت"), Btn::new(3302, "حط الحد")];
            }
            40 => {
                v.title = "فواتير وأقساط".into();
                if st.bills.is_empty() {
                    line(&mut v, "فاضية", "اكتب: كهربا 15 450 (الاسم اليوم المبلغ)".into());
                }
                for b in st.bills.iter().take(5) {
                    line(&mut v, &b.0.clone(), format!("يوم {} · {} جنيه", b.1, tools_logic::fmt_num(b.2)));
                }
                v.hint = "الاسم يوم المبلغ".into();
                v.buttons = vec![Btn::lit(4001, "إضافة"), Btn::new(4002, "امسح الأخير")];
            }
            41 => {
                v.title = "عدّاد المناسبات والامتحانات".into();
                line(&mut v, "موجود", "في تبويب المؤقت: أيامك المعدودة".into());
                for d in self.days.iter().take(4) {
                    line(&mut v, &d.0.clone(), d.1.clone());
                }
                v.buttons = vec![Btn::lit(4101, "افتح المؤقت")];
            }
            42 => {
                v.title = "متابعة العادات".into();
                if st.habits.is_empty() {
                    line(&mut v, "فاضية", "اكتب عادة ودوس إضافة".into());
                }
                let (date, ..) = today();
                for h in st.habits.iter().take(5) {
                    line(&mut v, &h.0.clone(), format!("سلسلة {} يوم{}", h.2, if h.1 == date { " · اتعملت النهارده ✓" } else { "" }));
                }
                v.hint = "عادة جديدة (رياضة، قراءة…)".into();
                v.buttons = (0..st.habits.len().min(5)).map(|i| Btn::new(4200 + i as u32, format!("عملتها {}", i + 1)))
                    .chain([Btn::lit(4210, "إضافة عادة")]).collect();
            }
            43 => {
                v.title = "تتبع شحنة".into();
                if !st.shipment.is_empty() {
                    line(&mut v, "رقم الشحنة", st.shipment.clone());
                }
                line(&mut v, "ازاي", "بيفتح تتبع شركة الشحن برقمك".into());
                v.hint = "رقم الشحنة".into();
                v.buttons = vec![Btn::lit(4301, "تتبع DHL"), Btn::new(4302, "تتبع Aramex"), Btn::new(4303, "تتبع FedEx"), Btn::new(4304, "بحث عام")];
            }
            44 => {
                v.title = "تنبيه الطقس".into();
                match weather(&self.dir) {
                    Some(w) => {
                        line(&mut v, "الحرارة", format!("{}° · العظمى {}°", w["temp"].as_f64().unwrap_or(0.0), w["hi"].as_f64().unwrap_or(0.0)));
                        line(&mut v, "الحالة", weather_words(w["code"].as_u64().unwrap_or(0)).into());
                    }
                    None => line(&mut v, "الطقس", "لسه ما اتجابش".into()),
                }
                line(&mut v, "التنبيه", if st.weather_alerts { "شغال: مطر أو حر 40+ الصبح".into() } else { "مقفول".into() });
                v.buttons = vec![Btn::lit(4401, if st.weather_alerts { "اقفل التنبيه" } else { "شغّل التنبيه" })];
            }
            _ => {}
        }
        if self.facts.tools != v {
            self.facts.tools = v;
            self.dirty = true;
        }
    }

    /// The place, for the qibla: manual city first, then the found one.
    fn location(&self) -> Option<(f64, f64, String)> {
        let read = |n: &str| serde_json::from_slice::<Value>(&std::fs::read(self.dir.join(n)).ok()?).ok().filter(|v| v["lat"].is_number());
        let l = read("location.json").or_else(|| read("location-cache.json"))?;
        let city = l["name"].as_str().or_else(|| l["city"].as_str()).unwrap_or("مكانك").to_string();
        Some((l["lat"].as_f64()?, l["lon"].as_f64()?, city))
    }

    /// A gram of 24k gold in EGP from the last prices, when known.
    fn gold_gram_egp(&self) -> Option<f64> {
        self.tools.prices.as_ref()?["GOLD24"].as_f64()
    }
}

/// WMO weather code in Arabic words.
fn weather_words(code: u64) -> &'static str {
    match code {
        0 => "صافي",
        1..=3 => "غائم جزئياً",
        45 | 48 => "ضباب",
        51..=57 => "رذاذ",
        61..=67 => "مطر",
        71..=77 => "تلج",
        80..=82 => "زخات مطر",
        95..=99 => "عواصف رعدية",
        _ => "—",
    }
}

impl App {
    pub(super) fn tool_msg(&mut self, msg: impl Into<String>) {
        self.tools.msg = msg.into();
        self.tools.save(&self.dir);
        self.show_tools();
        self.dirty = true;
    }

    fn open_url(&mut self, url: &str) {
        if self.trial.hidden {
            return self.sent.push(format!("open {url}"));
        }
        unsafe {
            use windows::{core::HSTRING, Win32::UI::Shell::ShellExecuteW};
            ShellExecuteW(None, &HSTRING::from("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL);
        }
    }

    /// Choose files with Windows' dialog (its own process), onto the shelf.
    fn pick_to_shelf(&mut self) {
        if self.trial.hidden {
            return self.sent.push("pick to shelf".into());
        }
        let (tx, window) = (self.tx.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            let out = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).arg("--pick").stderr(std::process::Stdio::null()).output());
            let files: Vec<String> = out.map_or(vec![], |o| String::from_utf8_lossy(&o.stdout).lines().map(str::to_string).collect());
            if !files.is_empty() {
                let _ = tx.send(Event::Service("shelf-files".into(), json!(files)));
                let _ = unsafe { PostMessageW(Some(HWND(window as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
            }
        });
    }

    /// Fetch currency + gold on a thread; the answer comes back as a service event.
    pub(super) fn fetch_prices(&mut self) {
        if self.trial.hidden {
            return;
        }
        let (tx, window) = (self.tx.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            let rates = nova_core::http::get_json("https://open.er-api.com/v6/latest/USD", 15000).ok();
            let gold = nova_core::http::get_json("https://api.gold-api.com/price/XAU", 15000).ok();
            let mut out = json!({});
            if let Some(r) = &rates {
                let egp = r["rates"]["EGP"].as_f64().unwrap_or(0.0);
                if egp > 0.0 {
                    out["USD"] = json!(egp);
                    for c in ["EUR", "SAR", "AED", "GBP", "KWD"] {
                        if let Some(x) = r["rates"][c].as_f64().filter(|x| *x > 0.0) {
                            out[c] = json!(egp / x);
                        }
                    }
                    if let Some(oz) = gold.as_ref().and_then(|g| g["price"].as_f64()).filter(|x| *x > 0.0) {
                        let gram24 = oz * egp / 31.1035;
                        out["GOLD24"] = json!(gram24);
                        out["GOLD21"] = json!(gram24 * 21.0 / 24.0);
                    }
                }
            }
            let t = unsafe { GetLocalTime() };
            out["at"] = json!(format!("{:02}:{:02}", t.wHour, t.wMinute));
            let _ = tx.send(Event::Service("prices".into(), out));
            let _ = unsafe { PostMessageW(Some(HWND(window as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
        });
    }

    pub(super) fn prices_arrived(&mut self, now: Instant, v: &Value) {
        if v["USD"].as_f64().is_none() {
            return self.tool_msg("مش قادرين نجيب الأسعار دلوقتي — جرّب تاني");
        }
        self.tools.prices = Some(v.clone());
        self.tools.prices_at = now_ms();
        let usd = v["USD"].as_f64().unwrap_or(0.0);
        if self.tools.price_alert > 0.0 && usd >= self.tools.price_alert && !self.tools.price_alerted {
            self.tools.price_alerted = true;
            self.toast(now, Toast { label: format!("الدولار وصل {} جنيه", tools_logic::fmt_num(usd)), value: "تنبيه سعر".into(), ..Default::default() }, 8000);
        }
        if usd < self.tools.price_alert {
            self.tools.price_alerted = false;
        }
        self.tool_msg("الأسعار اتحدّثت");
    }

    /// The heaviest processes now: (name, cpu% approx by memory order, MB).
    fn top_processes(&self) -> Vec<(String, f64, f64)> {
        use windows::Win32::System::{Diagnostics::ToolHelp::*, ProcessStatus::*};
        let mut out: Vec<(String, f64, f64, u32)> = Vec::new();
        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![] };
            let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            if Process32FirstW(snap, &mut e).is_ok() {
                loop {
                    let name = String::from_utf16_lossy(&e.szExeFile).trim_end_matches('\0').to_string();
                    let mut mem = 0.0;
                    if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID) {
                        let mut c = PROCESS_MEMORY_COUNTERS::default();
                        if GetProcessMemoryInfo(p, &mut c, std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32).is_ok() {
                            mem = c.WorkingSetSize as f64 / 1048576.0;
                        }
                        let _ = CloseHandle(p);
                    }
                    if e.th32ProcessID > 4 && mem > 20.0 {
                        out.push((name, 0.0, mem, e.th32ProcessID));
                    }
                    if Process32NextW(snap, &mut e).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
        out.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        out.into_iter().take(5).map(|(n, c, m, _)| (n, c, m)).collect()
    }

    fn kill_process(&mut self, i: usize) {
        use windows::Win32::System::Diagnostics::ToolHelp::*;
        let names: Vec<String> = self.top_processes().into_iter().map(|p| p.0).collect();
        let Some(name) = names.get(i) else { return };
        if self.tools.msg != format!("دوس تاني عشان تقفل {name}") {
            return self.tool_msg(format!("دوس تاني عشان تقفل {name}"));
        }
        let mut done = false;
        unsafe {
            if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
                if Process32FirstW(snap, &mut e).is_ok() {
                    loop {
                        let n = String::from_utf16_lossy(&e.szExeFile).trim_end_matches('\0').to_string();
                        if &n == name && e.th32ProcessID != std::process::id() {
                            if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, e.th32ProcessID) {
                                done = TerminateProcess(p, 1).is_ok() || done;
                                let _ = CloseHandle(p);
                            }
                        }
                        if Process32NextW(snap, &mut e).is_err() {
                            break;
                        }
                    }
                }
                let _ = CloseHandle(snap);
            }
        }
        self.tool_msg(if done { format!("اتقفل {name}") } else { format!("مش قادرين نقفل {name}") });
    }

    /// Colour picker / ruler: wait for clicks anywhere, report back.
    fn pick_colour(&mut self, ruler: bool) {
        if self.trial.hidden {
            return;
        }
        let (tx, window) = (self.tx.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
            let down = || unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0;
            let wait_click = || {
                while down() {
                    std::thread::sleep(Duration::from_millis(30));
                }
                for _ in 0..600 {
                    if down() {
                        let mut p = POINT::default();
                        let _ = unsafe { GetCursorPos(&mut p) };
                        return Some(p);
                    }
                    std::thread::sleep(Duration::from_millis(30));
                }
                None
            };
            let msg = match (wait_click(), ruler) {
                (Some(a), true) => match wait_click() {
                    Some(b) => {
                        let px = ((b.x - a.x) as f64).hypot((b.y - a.y) as f64);
                        format!("المسافة {:.0} بكسل · {:.1} سم تقريباً", px, px * 2.54 / 96.0)
                    }
                    None => "المسطرة اتلغت".into(),
                },
                (Some(a), false) => unsafe {
                    let dc = GetDC(None);
                    let c = GetPixel(dc, a.x, a.y).0;
                    ReleaseDC(None, dc);
                    format!("COLOR:#{:02X}{:02X}{:02X}", c & 0xff, (c >> 8) & 0xff, (c >> 16) & 0xff)
                },
                _ => "اتلغت".into(),
            };
            let _ = tx.send(Event::Service("tool-msg".into(), json!(msg)));
            let _ = unsafe { PostMessageW(Some(HWND(window as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
        });
        self.tool_msg(if ruler { "دوس على نقطتين في الشاشة" } else { "دوس على أي حتة في الشاشة" });
    }
}

impl App {
    /// A tool picked from the grid.
    pub(super) fn tool_pick(&mut self, now: Instant, id: u32) {
        self.tools.tool = id;
        self.tools.msg.clear();
        self.facts.lists.write = Default::default();
        if id == 21 && self.tools.prices.is_none() {
            self.fetch_prices();
        }
        if id == 26 {
            self.tools.msg = "الأتقل في الذاكرة دلوقتي".into();
        }
        let _ = now;
        self.show_tools();
        self.dirty = true;
    }

    fn input_num(&self) -> Option<f64> {
        self.facts.lists.write.text.trim().replace(',', ".").parse().ok()
    }

    /// A button in a tool's panel.
    pub(super) fn tool_btn(&mut self, now: Instant, id: u32) {
        let input = self.facts.lists.write.text.trim().to_string();
        match id {
            101 => { self.tools.kahf_on = !self.tools.kahf_on; self.tool_msg(if self.tools.kahf_on { "تنبيه الكهف شغال" } else { "تنبيه الكهف مقفول" }); }
            102 => self.open_url("https://quran.com/18"),
            201 => self.tasbih_count(),
            202 => { self.tools.dhikr = (self.tools.dhikr + 1) % tools_logic::DHIKR.len(); self.tools.tasbih = 0; self.tool_msg(tools_logic::DHIKR[self.tools.dhikr]); }
            203 => { self.tools.tasbih_target = match self.tools.tasbih_target { 33 => 100, 100 => 500, _ => 33 }; self.tool_msg(format!("الهدف {}", self.tools.tasbih_target)); }
            204 => { self.tools.tasbih = 0; self.tool_msg("اتصفّرت"); }
            301 => self.select(now, 1),
            401 => { self.tools.fasting_on = !self.tools.fasting_on; self.tool_msg(if self.tools.fasting_on { "تنبيه الصيام شغال" } else { "تنبيه الصيام مقفول" }); }
            501 => {
                let Some(amount) = self.input_num() else { return self.tool_msg("اكتب رقم الأول") };
                let (nisab, unit) = match self.tools.zakat_kind {
                    1 => (tools_logic::GOLD_NISAB_GRAMS, "جرام دهب"),
                    2 => (tools_logic::SILVER_NISAB_GRAMS, "جرام فضة"),
                    _ => (self.gold_gram_egp().map_or(0.0, |g| g * 85.0), "جنيه"),
                };
                if nisab <= 0.0 {
                    self.fetch_prices();
                    return self.tool_msg("محتاجين سعر الدهب — بنجيبه دلوقتي");
                }
                let z = tools_logic::zakat(amount, nisab);
                self.tool_msg(if z > 0.0 {
                    format!("الزكاة {} {unit} (2.5%)", tools_logic::fmt_num(z))
                } else {
                    format!("تحت النصاب ({}) — مفيش زكاة", tools_logic::fmt_num(nisab))
                });
            }
            502 => { self.tools.zakat_kind = (self.tools.zakat_kind + 1) % 3; self.show_tools(); self.dirty = true; }
            503 => { self.fetch_prices(); self.tool_msg("بنجيب سعر الدهب…"); }
            1001 => self.select(now, 3),
            1201 => self.ask(Ask::Mic),
            1301 | 1302 | 1303 => {
                let mins = [15, 30, 60][(id - 1301) as usize];
                self.tools.sleep_until = Some(now + Duration::from_secs(mins * 60));
                self.tool_msg(format!("هنوقف الراديو والأغنية بعد {mins} دقيقة"));
            }
            1304 => { self.tools.sleep_until = None; self.tool_msg("مؤقت النوم اتلغى"); }
            1401 | 1402 | 1403 => {
                let mins = [30, 60, 180][(id - 1401) as usize];
                self.tools.keep_until = Some(now + Duration::from_secs(mins * 60));
                keep_awake(true);
                self.tool_msg(format!("الجهاز صاحي {mins} دقيقة"));
            }
            1404 => { self.tools.keep_until = None; keep_awake(false); self.tool_msg("منع السكون اتلغى"); }
            1501 => {
                self.tools.presentation = !self.tools.presentation;
                self.tool_msg(if self.tools.presentation { "وضع العرض شغال — التنبيهات مخفية" } else { "وضع العرض مقفول" });
            }
            2001 => {
                if let Some(r) = convert_words(&input) {
                    self.tools.msg = r;
                } else if let Some(v) = tools_logic::eval_expr(&input) {
                    self.tools.msg = format!("= {}", tools_logic::fmt_num(v));
                } else {
                    self.tools.msg = "مش فاهمها — جرّب 12*3 أو 5 km to mi".into();
                }
                self.show_tools();
                self.dirty = true;
            }
            2002 => {
                let r = self.tools.msg.trim_start_matches("= ").to_string();
                if !r.is_empty() && self.put_copy(&r) {
                    self.tool_msg("اتنسخ الناتج");
                }
            }
            2101 => { self.fetch_prices(); self.tool_msg("بنجيب الأسعار…"); }
            2102 => match self.input_num() {
                Some(x) if x > 0.0 => { self.tools.price_alert = x; self.tools.price_alerted = false; self.tool_msg(format!("هننبهك لما الدولار يوصل {} جنيه", tools_logic::fmt_num(x))); }
                _ => self.tool_msg("اكتب سعر الأول"),
            },
            2103 => { self.tools.price_alert = 0.0; self.tool_msg("تنبيه السعر اتشال"); }
            2201 => self.pick_colour(false),
            2202 => self.pick_colour(true),
            2300..=2347 => {
                let e = tools_logic::EMOJI[(id - 2300) as usize];
                if self.put_copy(e) {
                    self.tool_msg(format!("اتنسخ {e}"));
                }
            }
            2401 => {
                if input.is_empty() {
                    return self.tool_msg("اكتب النص الأول");
                }
                let fixed = tools_logic::layout_fix(&input);
                self.put_copy(&fixed);
                self.tool_msg(format!("اتصحح واتنسخ: {fixed}"));
            }
            2402 => {
                let clip = nova_sys::clip::read_text();
                if clip.trim().is_empty() {
                    return self.tool_msg("الحافظة فاضية");
                }
                let fixed = tools_logic::layout_fix(&clip);
                self.put_copy(&fixed);
                self.tool_msg(format!("اتصححت الحافظة: {}", fixed.chars().take(40).collect::<String>()));
            }
            2500..=2504 => {
                if let Some(s) = self.tools.snippets.get((id - 2500) as usize).cloned() {
                    self.put_copy(&s);
                    self.tool_msg("اتنسخ النص — الصقه في أي حتة");
                }
            }
            2510 => {
                if input.is_empty() {
                    return self.tool_msg("اكتب النص الأول");
                }
                self.tools.snippets.push(input);
                self.facts.lists.write = Default::default();
                self.tool_msg("اتحفظ النص");
            }
            2511 => { self.tools.snippets.pop(); self.tool_msg("اتمسح آخر نص"); }
            2600..=2604 => self.kill_process((id - 2600) as usize),
            2610 => self.tool_msg("اتحدّثت القايمة"),
            3001 | 3104 | 3202 => self.pick_to_shelf(),
            3002 => {
                let files = self.tools.shelf.clone();
                self.tool_msg(tools_files::zip_files(&files).unwrap_or_else(|e| e));
            }
            3003 => {
                let zip = self.tools.shelf.iter().find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"))).cloned();
                match zip {
                    Some(z) => self.tool_msg(tools_files::unzip_file(&z).unwrap_or_else(|e| e)),
                    None => self.tool_msg("مفيش ملف ZIP على الرف"),
                }
            }
            3004 => { self.tools.shelf.clear(); self.tool_msg("الرف فضي"); }
            3101 | 3102 | 3103 => {
                let img = self.tools.shelf.iter().find(|p| p.extension().is_some_and(|e| ["png", "jpg", "jpeg", "bmp", "webp", "gif"].iter().any(|x| e.eq_ignore_ascii_case(x)))).cloned();
                match img {
                    Some(f) => {
                        let (fmt, side) = match id { 3101 => ("png", 0), 3102 => ("jpg", 0), _ => ("jpg", 800) };
                        self.tool_msg(tools_files::convert_image(&f, fmt, side).unwrap_or_else(|e| e));
                    }
                    None => self.tool_msg("حط صورة على الرف الأول"),
                }
            }
            3201 => {
                let pdfs: Vec<PathBuf> = self.tools.shelf.iter().filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"))).cloned().collect();
                if pdfs.len() < 2 {
                    return self.tool_msg("محتاج ملفين PDF على الأقل على الرف");
                }
                self.tool_msg(tools_files::merge_pdfs(&pdfs).unwrap_or_else(|e| e));
            }
            3301 => self.tool_msg(tools_files::clean_temp().unwrap_or_else(|e| e)),
            3302 => match self.input_num() {
                Some(x) if x > 0.0 => { self.tools.disk_alert_gb = x; self.tool_msg(format!("هننبهك لما الفاضي يقل عن {x:.0} GB")); }
                _ => self.tool_msg("اكتب الحد بالجيجا"),
            },
            4001 => {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.len() < 3 {
                    return self.tool_msg("اكتب: الاسم اليوم المبلغ");
                }
                let (day, amount) = (parts[parts.len() - 2].parse::<u32>().unwrap_or(0), parts[parts.len() - 1].parse::<f64>().unwrap_or(0.0));
                if !(1..=31).contains(&day) {
                    return self.tool_msg("اليوم من 1 لـ 31");
                }
                self.tools.bills.push((parts[..parts.len() - 2].join(" "), day, amount));
                self.facts.lists.write = Default::default();
                self.tool_msg("اتحفظت الفاتورة");
            }
            4002 => { self.tools.bills.pop(); self.tool_msg("اتمسحت آخر فاتورة"); }
            4101 => self.select(now, 2),
            4200..=4204 => {
                let i = (id - 4200) as usize;
                let (date, ..) = today();
                if let Some(h) = self.tools.habits.get_mut(i) {
                    if h.1 != date {
                        h.2 = if yesterday(&date) == h.1 { h.2 + 1 } else { 1 };
                        h.1 = date;
                    }
                    let msg = format!("{}: سلسلة {} يوم", h.0, h.2);
                    self.tool_msg(msg);
                }
            }
            4210 => {
                if input.is_empty() {
                    return self.tool_msg("اكتب العادة الأول");
                }
                self.tools.habits.push((input, String::new(), 0));
                self.facts.lists.write = Default::default();
                self.tool_msg("اتحفظت العادة");
            }
            4301 | 4302 | 4303 | 4304 => {
                let no = if input.is_empty() { self.tools.shipment.clone() } else { input };
                if no.is_empty() {
                    return self.tool_msg("اكتب رقم الشحنة الأول");
                }
                self.tools.shipment = no.clone();
                self.tools.save(&self.dir);
                let url = match id {
                    4301 => format!("https://www.dhl.com/eg-en/home/tracking.html?tracking-id={no}"),
                    4302 => format!("https://www.aramex.com/eg/en/track/shipments?ShipmentNumber={no}"),
                    4303 => format!("https://www.fedex.com/fedextrack/?trknbr={no}"),
                    _ => format!("https://www.google.com/search?q=track+package+{no}"),
                };
                self.open_url(&url);
                self.tool_msg("فتحنا صفحة التتبع برقمك");
            }
            4401 => { self.tools.weather_alerts = !self.tools.weather_alerts; self.tool_msg(if self.tools.weather_alerts { "تنبيه الطقس شغال" } else { "تنبيه الطقس مقفول" }); }
            _ => {}
        }
    }

    /// One tasbih count (button or Ctrl+Alt+T).
    pub(super) fn tasbih_count(&mut self) {
        self.tools.tasbih += 1;
        if self.tools.tasbih >= self.tools.tasbih_target {
            self.tools.tasbih = 0;
            self.tools.dhikr = (self.tools.dhikr + 1) % tools_logic::DHIKR.len();
            if !self.trial.hidden {
                prayer::chime();
            }
            self.toast(Instant::now(), Toast { label: format!("خلصت {} — اللي بعده {}", self.tools.tasbih_target, tools_logic::DHIKR[self.tools.dhikr]), ..Default::default() }, 3500);
        }
        self.tools.save(&self.dir);
        self.show_tools();
        self.dirty = true;
    }
}

/// "5 km to mi" / "100 c to f" in words.
fn convert_words(input: &str) -> Option<String> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.len() != 4 || !matches!(parts[2], "to" | "إلى" | "ل") {
        return None;
    }
    let value: f64 = parts[0].parse().ok()?;
    let out = tools_logic::convert_unit(value, parts[1], parts[3])?;
    Some(format!("{} {} = {} {}", tools_logic::fmt_num(value), parts[1], tools_logic::fmt_num(out), parts[3]))
}

/// Yesterday's yyyy-mm-dd (for habit streaks).
fn yesterday(date: &str) -> String {
    let p: Vec<i64> = date.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 {
        return String::new();
    }
    let days = nova_prayer::days_from_civil(p[0], p[1], p[2]) - 1;
    // civil from days (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", if m <= 2 { y + 1 } else { y }, m, d)
}

/// Keep the machine awake (or let it sleep again).
fn keep_awake(on: bool) {
    use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
    unsafe {
        SetThreadExecutionState(if on { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS });
    }
}

impl App {
    /// Once a second: sleep timer, keep-awake expiry, daily reminders
    /// (Kahf Friday, fasting eve, bills, weather, disk), price refresh.
    pub(super) fn tools_second(&mut self, now: Instant) {
        if self.tools.sleep_until.is_some_and(|u| now >= u) {
            self.tools.sleep_until = None;
            if self.facts.radio.playing.is_some() {
                self.radio_stop();
            }
            if self.song.has && self.song.playing {
                self.command(format!("pauseapp {}", self.song.app));
            }
            self.toast(now, Toast { label: "مؤقت النوم خلص — وقفنا الصوت".into(), ..Default::default() }, 4000);
        }
        if self.tools.keep_until.is_some_and(|u| now >= u) {
            self.tools.keep_until = None;
            keep_awake(false);
            self.toast(now, Toast { label: "منع السكون خلص".into(), ..Default::default() }, 3000);
        }
        let (date, wd, hour, minute, dom) = today();
        let mut remind = |app: &mut App, kind: &str, label: String, value: &str| {
            let key = format!("{date}:{kind}");
            if app.tools.reminded != key {
                app.tools.reminded = key;
                app.tools.save(&app.dir);
                app.toast(now, Toast { label, value: value.into(), ..Default::default() }, 9000);
            }
        };
        if self.tools.kahf_on && wd == 5 && hour == 9 && minute == 0 {
            remind(self, "kahf", "يوم الجمعة — اقرأ سورة الكهف".into(), "نور ما بين الجمعتين");
        }
        if self.tools.fasting_on && hour == 20 && minute == 0 {
            let (hd, _, _) = hijri(1);
            if let Some(reason) = tools_logic::fasting_tomorrow((wd + 1) % 7, hd) {
                remind(self, "fasting", format!("بكره صيام تطوع: {reason}"), "اتسحر الليلة");
            }
        }
        if hour == 9 && minute == 0 {
            for b in self.tools.bills.clone() {
                if b.1 == dom {
                    remind(self, &format!("bill-{}", b.0), format!("فاتورة {} النهارده", b.0), &format!("{} جنيه", tools_logic::fmt_num(b.2)));
                }
            }
            if self.tools.weather_alerts {
                if let Some(w) = weather(&self.dir) {
                    let code = w["code"].as_u64().unwrap_or(0);
                    let hi = w["hi"].as_f64().unwrap_or(0.0);
                    if (51..=67).contains(&code) || (80..=82).contains(&code) || code >= 95 {
                        remind(self, "rain", "فيه مطر النهارده".into(), "خد شمسية");
                    } else if hi >= 40.0 {
                        remind(self, "heat", format!("حر شديد النهارده: العظمى {hi:.0}°"), "اشرب مية");
                    }
                }
            }
        }
        // disk space, checked hourly
        if now_ms() - self.tools.disk_checked > 3600e3 {
            self.tools.disk_checked = now_ms();
            if let Some((free, _)) = tools_files::disk_free_gb() {
                if free < self.tools.disk_alert_gb {
                    remind(self, "disk", format!("الهارد قرب يمتلئ: فاضي {free:.0} GB"), "نضّف من أدوات › ملفات");
                }
            }
        }
        // prices: refresh hourly while a price alert is set
        if self.tools.price_alert > 0.0 && now_ms() - self.tools.prices_at > 3600e3 && !self.trial.hidden {
            self.tools.prices_at = now_ms();
            self.fetch_prices();
        }
        if self.facts.tab == TOOLS && self.mode == Mode::Open {
            self.show_tools();
        }
    }
}
