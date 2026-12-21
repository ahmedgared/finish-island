//! (3.6.0) The weather card: the reference's own card as a desktop widget - the sun or the moon,
//! the degrees, the sky in a word and the place under them, with the line along the bottom.
//!
//! The numbers are not this file's: they are `weather-cache.json`, the same file the island and the
//! dock read (Open-Meteo, the place the app resolved). No reading, no card - it says it is waiting
//! instead of drawing a number it made up.
use serde_json::Value;
use windows::core::{Interface, Result};
use windows::Win32::Graphics::Direct2D::{Common::*, *};

use crate::{
    paint::*,
    widget::{Ctx, Face},
};

pub type Read = Box<dyn Fn() -> Value>;

/// What the sky is, in his language, from the weather code the app already stores.
fn sky(code: u32, day: bool) -> &'static str {
    match code {
        0 => if day { "صافي" } else { "صافي الليل" },
        1 | 2 => "غائم جزئي",
        3 => "غائم",
        45 | 48 => "ضباب",
        51..=57 => "رذاذ",
        61..=67 => "مطر",
        71..=77 => "ثلج",
        80..=82 => "زخات مطر",
        95..=99 => "رعد",
        _ => "",
    }
}

pub struct WeatherCard {
    read: Read,
}

impl WeatherCard {
    pub fn new(read: Read) -> WeatherCard {
        WeatherCard { read }
    }

    /// (degrees, code, is it day, the place) - None until the app has a reading.
    fn now(&self) -> Option<(f64, u32, bool, String)> {
        let v = (self.read)();
        // the file is { "at": ..., "weather": { ... } }; a bare reading is accepted too
        let w = if v.get("weather").is_some() { v["weather"].clone() } else { v };
        let temp = w["temp"].as_f64()?;
        Some((temp, w["code"].as_u64().unwrap_or(0) as u32, w["isDay"].as_bool().unwrap_or(true), w["city"].as_str().unwrap_or("").to_string()))
    }
}

impl Face for WeatherCard {
    fn size(&self) -> (f32, f32) {
        (176.0, 176.0)
    }
    fn id(&self) -> &str {
        "weather"
    }
    fn tick(&self) -> u32 {
        // the reading comes every 20 minutes; a redraw each minute is plenty
        60_000
    }
    fn draw(&mut self, ctx: &Ctx) -> Result<()> {
        let p = P::new(ctx);
        let (w, h) = self.size();
        p.card(w, h)?;
        let full: ID2D1Brush = p.solid(white(1.0))?.cast()?;
        let soft: ID2D1Brush = p.solid(white(0.62))?.cast()?;

        let Some((temp, code, day, city)) = self.now() else {
            p.text("في انتظار الطقس", ui(13.0, 400), rect(0.0, 0.0, w, h), Align::Center, &soft)?;
            return Ok(());
        };

        // the glyph: a sun with its rays by day, a crescent at night, a cloud when the sky is
        // covered. Drawn here, so it takes the card's own colours and needs no image file.
        let (gx, gy, gr) = (w - 40.0, 42.0, 14.0);
        let cloudy = matches!(code, 2 | 3 | 45 | 48 | 51..=57 | 61..=67 | 71..=77 | 80..=82 | 95..=99);
        if day {
            let glow: ID2D1Brush = p.solid(rgba(255, 214, 120, 0.95))?.cast()?;
            p.fill_circle(gx, gy, gr, &glow);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::PI / 4.0;
                let (c, s) = (a.cos(), a.sin());
                p.line((gx + c * (gr + 4.0), gy + s * (gr + 4.0)), (gx + c * (gr + 9.0), gy + s * (gr + 9.0)), &glow, 1.6, true)?;
            }
        } else {
            // the moon: a lit disc, and a second disc of the card's tint cutting the crescent
            let lit: ID2D1Brush = p.solid(white(0.85))?.cast()?;
            let cut: ID2D1Brush = p.solid(rgba(22, 26, 46, 0.95))?.cast()?;
            p.fill_circle(gx, gy, gr, &lit);
            p.fill_circle(gx + 6.5, gy - 4.5, gr * 0.92, &cut);
        }
        if cloudy {
            let cloud: ID2D1Brush = p.solid(white(0.9))?.cast()?;
            p.fill_circle(gx - 20.0, gy + 11.0, 7.5, &cloud);
            p.fill_circle(gx - 9.0, gy + 8.0, 9.5, &cloud);
            p.fill_circle(gx + 2.0, gy + 12.0, 7.0, &cloud);
            p.fill_round(rect(gx - 27.0, gy + 13.0, gx + 8.0, gy + 20.0), 3.5, &cloud);
        }

        // the degrees, the sky in a word, the place
        p.text(&format!("{}°", temp.round() as i64), ui(40.0, 700), rect(12.0, 40.0, w - 14.0, 98.0), Align::Right, &full)?;
        p.text(sky(code, day), ui(13.0, 400), rect(12.0, 96.0, w - 14.0, 118.0), Align::Right, &soft)?;
        p.text(&city, ui(11.5, 400), rect(12.0, 116.0, w - 14.0, 138.0), Align::Right, &soft)?;

        // the line along the bottom, the reference's own wave
        let wave: ID2D1Brush = p.solid(rgba(147, 197, 253, 0.85))?.cast()?;
        let (x0, y0, x1) = (16.0, h - 22.0, w - 16.0);
        let step = (x1 - x0) / 6.0;
        let mut prev = (x0, y0);
        for i in 1..=6 {
            let x = x0 + step * i as f32;
            let y = y0 + if i % 2 == 0 { 3.5 } else { -3.5 };
            p.line(prev, (x, y), &wave, 2.0, true)?;
            prev = (x, y);
        }
        Ok(())
    }
}
