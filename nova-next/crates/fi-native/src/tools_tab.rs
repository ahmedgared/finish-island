//! (3.6.64) «أدوات» — every tool Ahmed asked for in one tab («اعمل كله مرة
//! واحدة»): ديني، صوت وشاشة، أدوات سريعة، ملفات، حياة يومية. The tab itself is
//! a generic surface — category chips, a grid of tools, then one tool's panel
//! (lines of words, an input line, action buttons) — and app.rs owns the state
//! and does the work, so no button here is decorative.

/// The five shelves of tools, in Ahmed's order.
pub const CATS: [&str; 5] = ["ديني", "صوت وشاشة", "أدوات سريعة", "ملفات", "حياة يومية"];

/// One tool in the grid: its id (app.rs numbers them) and its Arabic name.
#[derive(Clone, PartialEq, Debug)]
pub struct Tool {
    pub id: u32,
    pub name: &'static str,
    pub hint: &'static str,
}

/// The tools of each category.
pub fn tools(cat: usize) -> &'static [Tool] {
    match cat {
        0 => &[
            Tool { id: 1, name: "سورة الكهف", hint: "تنبيه يوم الجمعة" },
            Tool { id: 2, name: "المسبحة", hint: "عدّاد بالكيبورد" },
            Tool { id: 3, name: "إمساكية رمضان", hint: "إفطار وسحور" },
            Tool { id: 4, name: "صيام تطوع", hint: "اثنين وخميس وأيام بيض" },
            Tool { id: 5, name: "حاسبة الزكاة", hint: "مال ودهب وفضة" },
            Tool { id: 6, name: "اتجاه القبلة", hint: "بالدرجات وبوصلة" },
        ],
        1 => &[
            Tool { id: 10, name: "صوت كل برنامج", hint: "من تبويب الصوت" },
            Tool { id: 11, name: "السماعة والمايك", hint: "تبديل بدوسة" },
            Tool { id: 12, name: "كتم المايك", hint: "Ctrl+Alt+K" },
            Tool { id: 13, name: "مؤقت النوم", hint: "يوقف الراديو والأغنية" },
            Tool { id: 14, name: "منع السكون", hint: "الجهاز صاحي مؤقتاً" },
            Tool { id: 15, name: "وضع العرض", hint: "يخفي التنبيهات" },
        ],
        2 => &[
            Tool { id: 20, name: "آلة حاسبة", hint: "ومحوّل وحدات" },
            Tool { id: 21, name: "عملات ودهب", hint: "أسعار وتنبيه سعر" },
            Tool { id: 22, name: "مسطرة وقطّارة", hint: "قياس ولون من الشاشة" },
            Tool { id: 23, name: "إيموجي ورموز", hint: "دوسة تنسخ" },
            Tool { id: 24, name: "تصحيح اللغة", hint: "hgsghl ← السلام" },
            Tool { id: 25, name: "نصوص جاهزة", hint: "تتلصق بدوسة" },
            Tool { id: 26, name: "إنهاء برنامج", hint: "المعلّق يقفل" },
        ],
        3 => &[
            Tool { id: 30, name: "رف الملفات", hint: "اسحب وضغط وفك" },
            Tool { id: 31, name: "تحويل الصور", hint: "صيغة وتصغير" },
            Tool { id: 32, name: "دمج PDF", hint: "ملفات في ملف" },
            Tool { id: 33, name: "مساحة الهارد", hint: "تنبيه وتنضيف مؤقت" },
        ],
        _ => &[
            Tool { id: 40, name: "فواتير وأقساط", hint: "تنبيهات متكررة" },
            Tool { id: 41, name: "عدّاد المناسبات", hint: "امتحانات ومناسبات" },
            Tool { id: 42, name: "متابعة العادات", hint: "رياضة وقراءة وسلاسل" },
            Tool { id: 43, name: "تتبع شحنة", hint: "برقمها" },
            Tool { id: 44, name: "تنبيه الطقس", hint: "مطر أو حر شديد" },
        ],
    }
}

/// One action button in a tool's panel.
#[derive(Clone, PartialEq, Debug)]
pub struct Btn {
    pub id: u32,
    pub label: String,
    pub lit: bool,
}

impl Btn {
    pub fn new(id: u32, label: impl Into<String>) -> Btn {
        Btn { id, label: label.into(), lit: false }
    }
    pub fn lit(id: u32, label: impl Into<String>) -> Btn {
        Btn { id, label: label.into(), lit: true }
    }
}

/// What the Tools tab shows: the grid, or one tool's panel.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct View {
    pub cat: usize,
    /// the open tool's id; 0 is the grid
    pub tool: u32,
    pub title: String,
    /// (label, value) lines in the panel, right-aligned Arabic
    pub lines: Vec<(String, String)>,
    pub buttons: Vec<Btn>,
    /// the input line's hint; empty means no input line
    pub hint: String,
    /// a status line under the panel (what just happened, honestly)
    pub msg: String,
    /// big centred words (the tasbih count, the qibla degrees)
    pub big: String,
    /// the qibla arrow's bearing in degrees, when the compass shows
    pub compass: Option<f32>,
}

impl View {
    pub fn grid(cat: usize) -> View {
        View { cat, ..Default::default() }
    }
}
