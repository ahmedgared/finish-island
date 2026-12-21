//! (3.6.0) The clock card: the time big, the Arabic date under it, and the calendar glyph - the
//! reference's own card, as a widget on the desktop.
//!
//! It reads the clock the app already keeps (the same one the island and the dock show), so the
//! card never runs on a second clock of its own.
use windows::core::{Interface, Result};
use windows::Win32::Graphics::Direct2D::{Common::*, *};

use crate::{
    clock::{Now, DAYS, MONTHS},
    paint::*,
    widget::{Ctx, Face},
};

/// The minute changes: a redraw each 15 s is plenty.
const TICK: u32 = 15_000;

pub struct ClockCard;

impl ClockCard {
    pub fn new() -> ClockCard {
        ClockCard
    }
}

impl Face for ClockCard {
    fn size(&self) -> (f32, f32) {
        (176.0, 176.0)
    }
    fn id(&self) -> &str {
        "clock"
    }
    fn tick(&self) -> u32 {
        TICK
    }
    fn draw(&mut self, ctx: &Ctx) -> Result<()> {
        let p = P::new(ctx);
        let (w, h) = self.size();
        p.card(w, h)?;
        let now = Now::get();
        let full: ID2D1Brush = p.solid(white(1.0))?.cast()?;
        let soft: ID2D1Brush = p.solid(white(0.62))?.cast()?;

        // the calendar glyph, top right
        let icon: ID2D1Brush = p.solid(white(0.75))?.cast()?;
        let (x0, y0) = (w - 40.0, 22.0);
        p.stroke_round(rect(x0, y0, x0 + 22.0, y0 + 20.0), 5.0, &icon, 1.4);
        p.line((x0, y0 + 6.5), (x0 + 22.0, y0 + 6.5), &icon, 1.4, false)?;
        p.line((x0 + 6.0, y0 - 2.0), (x0 + 6.0, y0 + 3.0), &icon, 1.4, true)?;
        p.line((x0 + 16.0, y0 - 2.0), (x0 + 16.0, y0 + 3.0), &icon, 1.4, true)?;

        // the date, then the time: the reference's own two lines, the time the biggest thing there
        let date = format!("{}، {} {}", DAYS[now.wd as usize], now.d, MONTHS[now.mo as usize - 1]);
        p.text(&date, ui(12.5, 400), rect(14.0, 30.0, w - 46.0, 54.0), Align::Right, &soft)?;
        // the app's own clock format, so the 12/24-hour setting reaches the card too
        let time = crate::clock::show(&format!("{:02}:{:02}", now.h, now.mi));
        p.text(&time, ui(46.0, 700), rect(12.0, 58.0, w - 14.0, 124.0), Align::Right, &full)?;
        let _ = h;
        Ok(())
    }
}
