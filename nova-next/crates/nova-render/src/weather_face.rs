//! (3.6.0) The weather card: the reference's own card as a desktop widget - the sun or the moon,
//! the degrees, the sky in a word and the place under them, with the line along the bottom.
//!
//! The numbers are not this file's: they are `weather-cache.json`, the same file the island and the
//! dock read (Open-Meteo, the place the app resolved). No reading, no card - it says it is waiting
//! instead of drawing a number it made up.
use serde_json::Value;
use windows::core::{Result, HSTRING};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;

use crate::paint::{rect, rgba, P};
use crate::widget::{Ctx, Face};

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
    read: Box<dyn Fn() -> Value>,
}

impl WeatherCard {
    pub fn new(read: Box<dyn Fn() -> Value>) -> Self {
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
        let rt = ctx.rt;
        let (w, h) = self.size();
        let p = P::new(ctx);
        unsafe {
            // the card: the glass tint over the acrylic, and a hairline edge
            let tint = rt.CreateSolidColorBrush(&rgba(22, 26, 46, 0.42), None)?;
            let edge = rt.CreateSolidColorBrush(&rgba(255, 255, 255, 0.10), None)?;
            let card = D2D1_ROUNDED_RECT { rect: rect(0.5, 0.5, w - 0.5, h - 0.5), radiusX: 22.0, radiusY: 22.0 };
            rt.FillRoundedRectangle(&card, &tint);
            rt.DrawRoundedRectangle(&card, &edge, 1.0, None);

            let white = p.solid(rgba(255, 255, 255, 1.0))?;
            let soft = p.solid(rgba(255, 255, 255, 0.62))?;
            let glow = p.solid(rgba(255, 214, 120, 0.95))?;

            let Some((temp, code, day, city)) = self.now() else {
                let f = ctx.fonts.format(UI, 13.0, DWRITE_FONT_WEIGHT_NORMAL, false)?;
                let txt: Vec<u16> = "Weather loading".encode_utf16().collect();
                rt.DrawText(&txt, &f, &rect(0.0, 0.0, w, h), &soft, D2D1_DRAW_TEXT_OPTIONS_NONE, Default::default());
                return Ok(());
            };

            // the glyph: a sun with its rays by day, a crescent at night, a cloud when the sky is
            // covered. Drawn here, so it takes the card's own colours and needs no image file.
            let (gx, gy, gr) = (w - 42.0, 44.0, 15.0);
            let cloudy = matches!(code, 2 | 3 | 45 | 48 | 51..=57 | 61..=67 | 71..=77 | 80..=82 | 95..=99);
            if day {
                p.fill_circle(gx, gy, gr, &glow);
                for i in 0..8 {
                    let a = (i as f32) * std::f32::consts::PI / 4.0;
                    let (c, s) = (a.cos(), a.sin());
                    p.line((gx + c * (gr + 5.0), gy + s * (gr + 5.0)), (gx + c * (gr + 10.0), gy + s * (gr + 10.0)), &glow, 1.8, true)?;
                }
            } else {
                // the moon: a lit disc, and a second disc of the card's own tint cutting the crescent
                let cut = p.solid(rgba(22, 26, 46, 0.92))?;
                p.fill_circle(gx, gy, gr, &soft);
                p.fill_circle(gx + 7.0, gy - 5.0, gr * 0.92, &cut);
            }
            if cloudy {
                let cloud = p.solid(rgba(255, 255, 255, 0.9))?;
                p.fill_circle(gx - 22.0, gy + 12.0, 8.0, &cloud);
                p.fill_circle(gx - 10.0, gy + 9.0, 10.0, &cloud);
                p.fill_circle(gx + 2.0, gy + 13.0, 7.5, &cloud);
                p.fill_round(rect(gx - 30.0, gy + 14.0, gx + 9.0, gy + 22.0), 4.0, &cloud);
            }

            // the degrees, the sky in a word, the place
            let line = |text: &str, fmt: &IDWriteTextFormat, top: f32, bottom: f32, brush: &ID2D1SolidColorBrush| {
                let t: Vec<u16> = text.encode_utf16().collect();
                rt.DrawText(&t, fmt, &rect(12.0, top, w - 12.0, bottom), brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, Default::default());
            };
            let f_temp = ctx.fonts.format(UI, 40.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?;
            let f_sky = ctx.fonts.format(UI, 13.0, DWRITE_FONT_WEIGHT_NORMAL, true)?;
            let f_city = ctx.fonts.format(UI, 11.5, DWRITE_FONT_WEIGHT_NORMAL, true)?;
            line(&format!("{}°", temp.round() as i64), &f_temp, 44.0, 100.0, &white);
            line(sky(code, day), &f_sky, 98.0, 120.0, &soft);
            line(&city, &f_city, 118.0, 140.0, &soft);

            // the line along the bottom, the reference's own wave
            let wave = p.solid(rgba(147, 197, 253, 0.85))?;
            let (x0, y0, x1) = (16.0, h - 22.0, w - 16.0);
            let step = (x1 - x0) / 6.0;
            let mut prev = (x0, y0);
            for i in 1..=6 {
                let x = x0 + step * i as f32;
                let y = y0 + if i % 2 == 0 { 3.5 } else { -3.5 };
                p.line(prev, (x, y), &wave, 2.0, true)?;
                prev = (x, y);
            }
            let _ = HSTRING::new();
        }
        Ok(())
    }
}
