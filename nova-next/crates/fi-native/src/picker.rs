//! (3.6.56) «عرض الإذاعات»: the stations in a small native panel right beside the
//! island — not the far, centred radio window with a player of its own. Same process,
//! same player: a press posts the row back to the island, which plays and saves it.
//! Esc, a press elsewhere, or choosing a station closes it.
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
    paint::{Kit, Surface},
    radio_tab,
    scene::{self, PICK_H, PICK_ROWS, PICK_W},
};

/// A station row was chosen (wParam: its place in the view's rows).
pub const CHOSEN: u32 = WM_APP + 9;
/// The panel closed itself (Esc or a press elsewhere).
pub const CLOSED: u32 = WM_APP + 10;

struct State {
    owner: HWND,
    kit: Kit,
    s: Surface,
    view: radio_tab::View,
    at: usize,
    hover: Option<usize>,
    k: f32,
}

impl State {
    fn last(&self) -> usize {
        self.view.rows.len().saturating_sub(PICK_ROWS)
    }
    fn draw(&mut self, hwnd: HWND) {
        if scene::draw_station_picker(&self.kit, &self.s, &self.view, self.at, self.hover).is_err() {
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
    fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        (0..PICK_ROWS).find(|i| scene::picker_row(*i).has(x, y) && matches!(self.view.rows.get(self.at + i), Some(radio_tab::Row::Station(_)))).map(|i| self.at + i)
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
            let hover = st.row_at(x, y);
            if hover != st.hover {
                st.hover = hover;
                st.draw(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let down = ((w.0 >> 16) as i16) < 0;
            st.at = if down { (st.at + 2).min(st.last()) } else { st.at.saturating_sub(2) };
            st.hover = None;
            st.draw(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(row) = st.row_at(x, y) {
                st.tell(CHOSEN, row);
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
    /// left, top-aligned and kept inside the work area.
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
            // open on the chosen station, a couple of rows down
            let at = view
                .rows
                .iter()
                .position(|r| *r == radio_tab::Row::Station(view.picked))
                .map_or(0, |i| i.saturating_sub(2).min(view.rows.len().saturating_sub(PICK_ROWS)));
            let state = Box::new(State { owner, kit, s, view, at, hover: None, k });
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
