//! (3.6.57) «محطات راديو إسلامي»: the stations in a native window right beside the
//! island, in Ahmed's exact structure — his nine sections as collapsible pills,
//! station rows with emblem, name, «تعمل الآن» and play, a heart on each station
//! with a favourites filter, a hide button, and a footer with «+ إضافة محطة» and
//! «إدارة المحطات». Adding, editing, removing his own stations and hiding built-ins
//! all really save (radio-custom.json) and the island reloads its list. Same process,
//! same player: choosing posts the station back to the island, which plays and saves
//! it. Esc, a press elsewhere, the hide button, or choosing a station closes it.
use std::{path::PathBuf, sync::Once};

use nova_core::settings::Store;
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

use crate::{
    paint::{Kit, Rect, Surface},
    radio_tab::{self, Custom, PickRow, Station},
    scene::{self, PickForm, PickMode, PickUi, PICK_H, PICK_W},
};

/// A station was chosen (wParam: its place in the stations).
pub const CHOSEN: u32 = WM_APP + 9;
/// The panel closed itself (Esc, the hide button, or a press elsewhere).
pub const CLOSED: u32 = WM_APP + 10;
/// A station's heart was pressed (wParam: its place); the panel stays open.
pub const FAVOURITE: u32 = WM_APP + 11;
/// His stations changed (added, edited, removed, hidden): reload the list.
pub const CHANGED: u32 = WM_APP + 12;

struct State {
    owner: HWND,
    kit: Kit,
    s: Surface,
    view: radio_tab::View,
    ui: PickUi,
    dir: PathBuf,
    k: f32,
}

impl State {
    fn draw(&mut self, hwnd: HWND) {
        if scene::draw_station_picker(&self.kit, &self.s, &self.view, &self.ui).is_err() {
            return;
        }
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(hwnd, &mut r);
        }
        let size = SIZE { cx: self.s.w, cy: self.s.h };
        let at = POINT { x: r.left, y: r.top };
        let zero = POINT::default();
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let info = UPDATELAYEREDWINDOWINFO {
            cbSize: std::mem::size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            pptDst: &at,
            psize: &size,
            hdcSrc: self.s.dc,
            pptSrc: &zero,
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: std::ptr::null(),
            ..Default::default()
        };
        unsafe {
            let _ = UpdateLayeredWindowIndirect(hwnd, &info);
        }
    }
    fn row_at(&self, x: f32, y: f32) -> Option<(PickRow, Rect)> {
        if !(64.0..=496.0).contains(&y) {
            return None;
        }
        scene::pick_layout(&self.view, &self.ui.open, self.ui.favourites_only)
            .into_iter()
            .map(|(row, b)| (row, Rect { y: 64.0 + b.y - self.ui.scroll, ..b }))
            .find(|(_, b)| b.has(x, y))
    }
    fn manage_at(&self, x: f32, y: f32) -> Option<(usize, Rect)> {
        if !(64.0..=496.0).contains(&y) {
            return None;
        }
        scene::manage_layout(&self.view)
            .into_iter()
            .enumerate()
            .map(|(i, b)| (i, Rect { y: 64.0 + b.y - self.ui.manage_scroll, ..b }))
            .find(|(_, b)| b.has(x, y))
    }
    fn clamp_scrolls(&mut self) {
        self.ui.scroll = self.ui.scroll.clamp(0.0, scene::pick_scroll_max(&self.view, &self.ui.open, self.ui.favourites_only));
        self.ui.manage_scroll = self.ui.manage_scroll.clamp(0.0, scene::manage_scroll_max(&self.view));
    }
    fn tell(&self, msg: u32, w: usize) {
        unsafe {
            let _ = PostMessageW(Some(self.owner), msg, WPARAM(w), LPARAM(0));
        }
    }
    /// His stations as they now stand, written where the island reads them.
    fn save_custom(&self) {
        let custom = Custom {
            stations: self.view.all_stations.iter().filter(|s| s.custom).cloned().collect(),
            hidden: self.view.all_stations.iter().filter(|s| s.hidden && !s.custom).map(|s| s.id.clone()).collect(),
        };
        let _ = Store::new(self.dir.clone()).save("radio-custom.json", &custom.to_json());
        self.tell(CHANGED, 0);
    }
    fn open_form(&mut self, editing: Option<&Station>) {
        self.ui.form = match editing {
            Some(st) => PickForm {
                name: st.name.clone(),
                url: st.url.clone(),
                section: radio_tab::SECTIONS.iter().position(|g| *g == st.group).unwrap_or(0),
                field: 0,
                error: String::new(),
                editing: Some(st.id.clone()),
            },
            None => PickForm { section: 0, ..Default::default() },
        };
        self.ui.mode = PickMode::Form;
    }
    /// «حفظ المحطة»: checked, saved, and standing in its section at once.
    fn save_form(&mut self) {
        let form = self.ui.form.clone();
        if let Err(e) = radio_tab::valid_station(&form.name, &form.url) {
            self.ui.form.error = e;
            return;
        }
        let group = radio_tab::SECTIONS[form.section.min(8)].to_string();
        match &form.editing {
            Some(id) => {
                if let Some(st) = self.view.all_stations.iter_mut().find(|s| &s.id == id) {
                    (st.name, st.url, st.group) = (form.name.trim().into(), form.url.trim().into(), group);
                }
            }
            None => {
                let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                self.view.all_stations.push(Station {
                    id: format!("custom-{stamp}"),
                    name: form.name.trim().into(),
                    url: form.url.trim().into(),
                    group,
                    custom: true,
                    hidden: false,
                });
            }
        }
        self.view.resort();
        self.save_custom();
        // back to the list, its section open so he sees it standing there
        if let Some(open) = self.ui.open.get_mut(form.section.min(8)) {
            *open = true;
        }
        self.ui.favourites_only = false;
        self.ui.mode = PickMode::List;
        self.clamp_scrolls();
    }
    fn press_list(&mut self, x: f32, y: f32) {
        if scene::pick_hide().has(x, y) {
            return self.tell(CLOSED, 0);
        }
        if scene::pick_filter().has(x, y) {
            self.ui.favourites_only = !self.ui.favourites_only;
            self.ui.scroll = 0.0;
            self.ui.hover = None;
            return;
        }
        if scene::pick_add().has(x, y) {
            return self.open_form(None);
        }
        if scene::pick_manage().has(x, y) {
            self.ui.mode = PickMode::Manage;
            self.ui.manage_scroll = 0.0;
            return;
        }
        match self.row_at(x, y) {
            Some((PickRow::Head(si), _)) => {
                if let Some(open) = self.ui.open.get_mut(si) {
                    *open = !*open;
                }
                self.clamp_scrolls();
            }
            Some((PickRow::Station(n), b)) if scene::pick_heart(b).inset(-4.0).has(x, y) => {
                self.view.toggle_favourite(n);
                self.tell(FAVOURITE, n);
                self.clamp_scrolls();
            }
            Some((PickRow::Station(n), _)) => self.tell(CHOSEN, n),
            Some((PickRow::Empty(_), _)) => {}
            None => self.tell(CLOSED, 0),
        }
    }
    fn press_manage(&mut self, x: f32, y: f32) {
        if scene::pick_back().has(x, y) {
            self.ui.mode = PickMode::List;
            self.clamp_scrolls();
            return;
        }
        if scene::pick_add().has(x, y) {
            return self.open_form(None);
        }
        let Some((i, b)) = self.manage_at(x, y) else {
            return self.tell(CLOSED, 0);
        };
        let st = self.view.all_stations[i].clone();
        if st.custom && scene::manage_second(b).has(x, y) {
            self.view.all_stations.retain(|s| s.id != st.id);
            self.view.resort();
            self.save_custom();
        } else if st.custom && scene::manage_first(b, true).has(x, y) {
            self.open_form(Some(&st));
        } else if !st.custom && scene::manage_first(b, false).has(x, y) {
            self.view.all_stations[i].hidden = !st.hidden;
            self.view.resort();
            self.save_custom();
        }
        self.clamp_scrolls();
    }
    fn press_form(&mut self, x: f32, y: f32) {
        if scene::pick_back().has(x, y) || scene::pick_cancel().has(x, y) {
            self.ui.mode = PickMode::List;
            self.clamp_scrolls();
        } else if scene::pick_field_name().has(x, y) {
            self.ui.form.field = 0;
        } else if scene::pick_field_url().has(x, y) {
            self.ui.form.field = 1;
        } else if scene::pick_section_btn().has(x, y) {
            self.ui.form.section = (self.ui.form.section + 1) % radio_tab::SECTIONS.len();
        } else if scene::pick_save().has(x, y) {
            self.save_form();
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
    if state.is_null() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let st = &mut *state;
    let (x, y) = (((l.0 & 0xffff) as i16 as f32) / st.k, (((l.0 >> 16) & 0xffff) as i16 as f32) / st.k);
    match msg {
        WM_MOUSEMOVE => {
            let changed = match st.ui.mode {
                PickMode::List => {
                    let hover = st.row_at(x, y).map(|(row, _)| row);
                    let changed = hover != st.ui.hover;
                    st.ui.hover = hover;
                    changed
                }
                PickMode::Manage => {
                    let hover = st.manage_at(x, y).map(|(i, _)| i);
                    let changed = hover != st.ui.manage_hover;
                    st.ui.manage_hover = hover;
                    changed
                }
                PickMode::Form => false,
            };
            if changed {
                st.draw(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let down = ((w.0 >> 16) as i16) < 0;
            let by = if down { 72.0 } else { -72.0 };
            match st.ui.mode {
                PickMode::List => {
                    st.ui.scroll += by;
                    st.ui.hover = None;
                }
                PickMode::Manage => {
                    st.ui.manage_scroll += by;
                    st.ui.manage_hover = None;
                }
                PickMode::Form => {}
            }
            st.clamp_scrolls();
            st.draw(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            match st.ui.mode {
                PickMode::List => st.press_list(x, y),
                PickMode::Manage => st.press_manage(x, y),
                PickMode::Form => st.press_form(x, y),
            }
            if st.ui.mode == PickMode::Form {
                unsafe { crate::app::take_keyboard(hwnd) };
            }
            st.draw(hwnd);
            LRESULT(0)
        }
        WM_CHAR if st.ui.mode == PickMode::Form => {
            // typing into the form; Ctrl+V pastes the stream address
            let field = if st.ui.form.field == 0 { &mut st.ui.form.name } else { &mut st.ui.form.url };
            match w.0 as u32 {
                0x16 => {
                    let pasted = nova_sys::clip::read_text();
                    field.push_str(pasted.trim());
                }
                0x08 => {
                    field.pop();
                }
                0x01 => field.clear(),
                0x03 => {
                    let text = field.clone();
                    let _ = crate::app::copy_text(hwnd, &text);
                }
                c if c >= 0x20 => {
                    if let Some(ch) = char::from_u32(c) {
                        field.push(ch);
                    }
                }
                _ => {}
            }
            st.ui.form.error.clear();
            st.draw(hwnd);
            LRESULT(0)
        }
        WM_KEYDOWN if w.0 == VK_ESCAPE.0 as usize => {
            if st.ui.mode == PickMode::List {
                st.tell(CLOSED, 0);
            } else {
                st.ui.mode = PickMode::List;
                st.clamp_scrolls();
                st.draw(hwnd);
            }
            LRESULT(0)
        }
        WM_KEYDOWN if st.ui.mode == PickMode::Form && w.0 == VK_TAB.0 as usize => {
            st.ui.form.field = 1 - st.ui.form.field;
            st.draw(hwnd);
            LRESULT(0)
        }
        WM_KEYDOWN if st.ui.mode == PickMode::Form && w.0 == VK_RETURN.0 as usize => {
            st.save_form();
            st.draw(hwnd);
            LRESULT(0)
        }
        WM_ACTIVATE if (w.0 & 0xffff) == WA_INACTIVE as usize => {
            st.tell(CLOSED, 0);
            LRESULT(0)
        }
        WM_DESTROY => {
            drop(Box::from_raw(state));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

pub struct Picker(pub HWND);

impl Picker {
    /// Beside the island's open rect (screen px): its right when there is room, else its
    /// left, top-aligned and kept inside the work area — whatever shape the island wears,
    /// side rail included, because the anchor is the island's own rect.
    pub fn open(owner: HWND, island: RECT, work: RECT, k: f32, view: radio_tab::View, dir: PathBuf) -> Option<Picker> {
        static CLASS: Once = Once::new();
        unsafe {
            CLASS.call_once(|| {
                let class = WNDCLASSW {
                    lpfnWndProc: Some(proc),
                    hInstance: GetModuleHandleW(None).unwrap_or_default().into(),
                    lpszClassName: w!("FinishIslandStations"),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    ..Default::default()
                };
                RegisterClassW(&class);
            });
            let (w_px, h_px) = ((PICK_W * k) as i32, (PICK_H * k) as i32);
            let gap = (10.0 * k) as i32;
            let x = if island.right + gap + w_px <= work.right { island.right + gap } else { (island.left - gap - w_px).max(work.left) };
            let y = island.top.clamp(work.top, (work.bottom - h_px).max(work.top));
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                w!("FinishIslandStations"),
                None,
                WS_POPUP,
                x,
                y,
                w_px,
                h_px,
                Some(owner),
                None,
                Some(GetModuleHandleW(None).ok()?.into()),
                None,
            )
            .ok()?;
            let kit = Kit::new(k).ok()?;
            let s = Surface::new(&kit, w_px, h_px, k).ok()?;
            // open on the chosen station's section, scrolled so the station is in sight
            let open = view.pick_open();
            let scroll = scene::pick_layout(&view, &open, false)
                .into_iter()
                .find(|(row, _)| *row == PickRow::Station(view.picked))
                .map_or(0.0, |(_, b)| (b.y - 96.0).max(0.0))
                .min(scene::pick_scroll_max(&view, &open, false));
            let ui = PickUi { open, scroll, ..Default::default() };
            let state = Box::new(State { owner, kit, s, view, ui, dir, k });
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
            let _ = ShowWindow(hwnd, SW_SHOW);
            // plain SetForegroundWindow is refused from a background process,
            // and then the add-station form never hears a key (3.6.65)
            crate::app::take_keyboard(hwnd);
            let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
            (*state).draw(hwnd);
            Some(Picker(hwnd))
        }
    }
}

impl Drop for Picker {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}
