//! (3.6.57) «محطات راديو إسلامي»: the stations in a native panel right beside the
//! island, in Ahmed's reference structure — collapsible section pills, station rows
//! with a round emblem, a heart on each station and a favourites filter in the header.
//! Same process, same player: a press posts the station back to the island, which plays
//! and saves it; a heart posts the toggle, which the island saves. Esc, a press
//! elsewhere, or choosing a station closes it.
use std::sync::Once;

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
    radio_tab::{self, PickRow},
    scene::{self, PICK_H, PICK_W},
};

/// A station was chosen (wParam: its place in the stations).
pub const CHOSEN: u32 = WM_APP + 9;
/// The panel closed itself (Esc or a press elsewhere).
pub const CLOSED: u32 = WM_APP + 10;
/// A station's heart was pressed (wParam: its place); the panel stays open.
pub const FAVOURITE: u32 = WM_APP + 11;

struct State {
    owner: HWND,
    kit: Kit,
    s: Surface,
    view: radio_tab::View,
    open: Vec<bool>,
    favourites_only: bool,
    scroll: f32,
    hover: Option<PickRow>,
    k: f32,
}

impl State {
    fn draw(&mut self, hwnd: HWND) {
        if scene::draw_station_picker(&self.kit, &self.s, &self.view, &self.open, self.favourites_only, self.scroll, self.hover).is_err() {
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
    /// The line under the mouse, and its place on the panel.
    fn row_at(&self, x: f32, y: f32) -> Option<(PickRow, Rect)> {
        scene::pick_layout(&self.view, &self.open, self.favourites_only)
            .into_iter()
            .map(|(row, b)| (row, Rect { y: 64.0 + b.y - self.scroll, ..b }))
            .find(|(_, b)| b.has(x, y) && (64.0..=444.0).contains(&y))
    }
    fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.clamp(0.0, scene::pick_scroll_max(&self.view, &self.open, self.favourites_only));
    }
    fn tell(&self, msg: u32, w: usize) {
        unsafe {
            let _ = PostMessageW(Some(self.owner), msg, WPARAM(w), LPARAM(0));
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
            let hover = st.row_at(x, y).map(|(row, _)| row);
            if hover != st.hover {
                st.hover = hover;
                st.draw(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let down = ((w.0 >> 16) as i16) < 0;
            st.scroll += if down { 72.0 } else { -72.0 };
            st.clamp_scroll();
            st.hover = None;
            st.draw(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if scene::pick_filter().has(x, y) {
                st.favourites_only = !st.favourites_only;
                st.scroll = 0.0;
                st.hover = None;
                st.draw(hwnd);
            } else if let Some((row, b)) = st.row_at(x, y) {
                match row {
                    PickRow::Head(si) => {
                        if let Some(open) = st.open.get_mut(si) {
                            *open = !*open;
                        }
                        st.clamp_scroll();
                        st.draw(hwnd);
                    }
                    PickRow::Station(n) if scene::pick_heart(b).inset(-4.0).has(x, y) => {
                        st.view.toggle_favourite(n);
                        st.tell(FAVOURITE, n);
                        st.clamp_scroll();
                        st.draw(hwnd);
                    }
                    PickRow::Station(n) => st.tell(CHOSEN, n),
                }
            } else {
                st.tell(CLOSED, 0);
            }
            LRESULT(0)
        }
        WM_KEYDOWN if w.0 == VK_ESCAPE.0 as usize => {
            st.tell(CLOSED, 0);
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
    pub fn open(owner: HWND, island: RECT, work: RECT, k: f32, view: radio_tab::View) -> Option<Picker> {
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
            let state = Box::new(State { owner, kit, s, view, open, favourites_only: false, scroll, hover: None, k });
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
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
