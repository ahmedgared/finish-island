//! Finish Island's icon by the clock and its menu, also under the right button on the island
//! (after Notchy's tray.rs, GPL-3.0).
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

pub const TRAY: u32 = WM_APP + 5;

#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    Show = 1,
    Vertical,
    Reset,
    Startup,
    Toggle,
    Settings,
    Record,
    Quit,
}

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 1, ..Default::default() }
}

pub fn add(hwnd: HWND, dir: &std::path::Path) {
    let path = dir.join("tray.ico");
    if let Some((bytes, _)) = nova_web::asset("build/icon.ico") {
        let _ = std::fs::write(&path, bytes);
    }
    let mut d = icon_data(hwnd);
    (d.uFlags, d.uCallbackMessage) = (NIF_MESSAGE | NIF_ICON | NIF_TIP, TRAY);
    for (to, c) in d.szTip.iter_mut().zip("Finish Island".encode_utf16()) {
        *to = c;
    }
    unsafe {
        d.hIcon = LoadImageW(None, &HSTRING::from(path.as_path()), IMAGE_ICON, 16, 16, LR_LOADFROMFILE).map(|h| HICON(h.0)).unwrap_or_default();
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
    }
}

/// What Windows tells every window when its taskbar starts (again).
pub fn started() -> u32 {
    static ID: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

pub fn remove(hwnd: HWND) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd));
    }
}

/// The menu at the cursor.
pub fn menu(hwnd: HWND, shown: bool, side: bool, recording: bool, kept: bool) -> Option<Pick> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        let line = || {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        };
        let item = |id: Pick, s| {
            let _ = AppendMenuW(menu, MF_STRING, id as usize, s);
        };
        let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, w!("Finish Island"));
        line();
        item(Pick::Show, w!("إظهار الجزيرة"));
        let check = |id: Pick, on: bool| CheckMenuItem(menu, id as u32, if on { MF_CHECKED } else { MF_UNCHECKED }.0);
        check(Pick::Show, shown);
        item(Pick::Vertical, w!("عمودي (على الشمال / اليمين)"));
        check(Pick::Vertical, side);
        item(Pick::Reset, w!("إعادة المكان"));
        item(Pick::Startup, w!("التشغيل مع ويندوز"));
        check(Pick::Startup, crate::startup::on());
        item(Pick::Toggle, w!("خليها مفتوحة\tCtrl+Alt+I"));
        check(Pick::Toggle, kept);
        item(Pick::Record, if recording { w!("إيقاف التسجيل\tCtrl+Alt+R") } else { w!("تسجيل الشاشة\u{2026}\tCtrl+Alt+R") });
        item(Pick::Settings, w!("الإعدادات\u{2026}"));
        line();
        item(Pick::Quit, w!("خروج"));
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // the menu closes at a press elsewhere only if its owner is in front
        let _ = SetForegroundWindow(hwnd);
        let id = TrackPopupMenuEx(menu, (TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON).0, p.x, p.y, hwnd, None).0;
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        [Pick::Show, Pick::Vertical, Pick::Reset, Pick::Startup, Pick::Toggle, Pick::Settings, Pick::Record, Pick::Quit].into_iter().find(|x| *x as i32 == id)
    }
}
