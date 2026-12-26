//! The date, the file name or a text of one's own in a corner of the photo. Where it goes is worked
//! out once (`place`), for the preview and for the printer alike. For printing, the letters are
//! drawn with the same fonts the window uses, so no extra library is needed.

use crate::exif::Taken;
use crate::i18n::t;
use crate::layout::RectMm;
use egui::Color32;
use image::{GrayImage, Luma, RgbImage, imageops};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CaptionKind {
    Off,
    /// The day the photo was taken.
    Date,
    /// The file name without its ending.
    Name,
    /// The person's own text.
    Text,
}

impl CaptionKind {
    pub const ALL: [CaptionKind; 4] = [Self::Off, Self::Date, Self::Name, Self::Text];
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => t("Aus", "Off"),
            Self::Date => t("Datum", "Date"),
            Self::Name => t("Dateiname", "File name"),
            Self::Text => "Text",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [Corner; 4] = [Self::TopLeft, Self::TopRight, Self::BottomLeft, Self::BottomRight];
    pub fn label(self) -> &'static str {
        match self {
            Self::TopLeft => t("Oben links", "Top left"),
            Self::TopRight => t("Oben rechts", "Top right"),
            Self::BottomLeft => t("Unten links", "Bottom left"),
            Self::BottomRight => t("Unten rechts", "Bottom right"),
        }
    }
    /// Counted clockwise from the top left, so a quarter turn is one step.
    fn clockwise(self) -> i32 {
        match self {
            Self::TopLeft => 0,
            Self::TopRight => 1,
            Self::BottomRight => 2,
            Self::BottomLeft => 3,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TextSize {
    Small,
    Medium,
    Large,
}

impl TextSize {
    pub const ALL: [TextSize; 3] = [Self::Small, Self::Medium, Self::Large];
    pub fn label(self) -> &'static str {
        match self {
            Self::Small => t("Klein", "Small"),
            Self::Medium => t("Mittel", "Medium"),
            Self::Large => t("Groß", "Large"),
        }
    }
    /// Letter height as a share of the photo's shorter side.
    fn share(self) -> f32 {
        match self {
            Self::Small => 0.035,
            Self::Medium => 0.05,
            Self::Large => 0.08,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TextColor {
    White,
    Black,
    Yellow,
    Orange,
    Red,
}

impl TextColor {
    pub const ALL: [TextColor; 5] = [Self::White, Self::Black, Self::Yellow, Self::Orange, Self::Red];
    pub fn label(self) -> &'static str {
        match self {
            Self::White => t("Weiß", "White"),
            Self::Black => t("Schwarz", "Black"),
            Self::Yellow => t("Gelb", "Yellow"),
            Self::Orange => "Orange",
            Self::Red => t("Rot", "Red"),
        }
    }
    pub fn ink(self) -> Color32 {
        match self {
            Self::White => Color32::WHITE,
            Self::Black => Color32::BLACK,
            Self::Yellow => Color32::from_rgb(255, 221, 51),
            Self::Orange => Color32::from_rgb(255, 140, 26),
            Self::Red => Color32::from_rgb(224, 32, 32),
        }
    }
    /// A soft edge in the opposite tone keeps the text readable on any photo.
    pub fn halo(self) -> Color32 {
        if self == Self::Black { Color32::WHITE } else { Color32::BLACK }
    }
}

/// Longest text of one's own, in characters.
pub const MAX_TEXT: usize = 120;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Caption {
    pub kind: CaptionKind,
    pub text: String,
    pub corner: Corner,
    pub size: TextSize,
    pub color: TextColor,
}

impl Default for Caption {
    fn default() -> Self {
        Self { kind: CaptionKind::Off, text: String::new(), corner: Corner::BottomRight, size: TextSize::Medium, color: TextColor::White }
    }
}

/// One line without control characters, at most `max` characters.
pub fn one_line(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect()
}

impl Caption {
    pub fn sanitize(mut self) -> Self {
        self.text = one_line(&self.text, MAX_TEXT);
        self
    }

    /// What is written on a photo; None when there is nothing to write.
    pub fn line(&self, file_name: &str, taken: Option<Taken>) -> Option<String> {
        let s = match self.kind {
            CaptionKind::Off => return None,
            CaptionKind::Date => taken?.text(),
            CaptionKind::Name => one_line(&std::path::Path::new(file_name).file_stem()?.to_string_lossy(), MAX_TEXT),
            CaptionKind::Text => one_line(&self.text, MAX_TEXT),
        };
        let s = s.trim();
        (!s.is_empty()).then(|| s.to_string())
    }
}

/// Room around the letters for the soft edge, as a share of the letter height.
pub const PAD: f32 = 0.08;
/// Width of the soft edge.
pub const HALO: f32 = 0.05;
/// How strongly it covers the photo.
pub const HALO_ALPHA: f32 = 0.6;
/// Distance from the photo's edges, as a share of its shorter side.
const INSET: f32 = 0.03;

/// Where the text goes: its box on the page and the letter height, in millimetres.
/// `seen` is the visible part of the photo, `turn` how far the text is turned clockwise and
/// `ratio` the width and height of the text (with `PAD`) for a letter height of 1.
pub fn place(seen: &RectMm, paper: &RectMm, turn: i32, c: &Caption, ratio: (f32, f32)) -> Option<(RectMm, f32)> {
    // A borderless photo reaches past the paper; the text must not.
    let b = seen.intersect(paper)?;
    let short = b.w.min(b.h);
    let inset = short * INSET;
    let (bw, bh) = (b.w - 2.0 * inset, b.h - 2.0 * inset);
    let upright = turn.rem_euclid(180) == 0;
    let (along, across) = if upright { (bw, bh) } else { (bh, bw) };
    if !(ratio.0 > 0.0 && ratio.1 > 0.0 && along > 0.0 && across > 0.0) {
        return None;
    }
    // A long text gets smaller until it fits.
    let size = (c.size.share() * short).min(along / ratio.0).min(across / ratio.1);
    let (tw, th) = (ratio.0 * size, ratio.1 * size);
    let (w, h) = if upright { (tw, th) } else { (th, tw) };
    let k = (c.corner.clockwise() + turn.rem_euclid(360) / 90) % 4;
    let x = if k == 1 || k == 2 { b.right() - inset - w } else { b.x + inset };
    let y = if k >= 2 { b.bottom() - inset - h } else { b.y + inset };
    Some((RectMm::new(x, y, w, h), size))
}

/// Letter height the text is drawn with before it is brought to its final size.
const RASTER: f32 = 160.0;

/// The letters and their soft edge as coverage, 0 to 255.
struct Mask {
    ink: GrayImage,
    halo: GrayImage,
}

fn raster(text: &str) -> Option<Mask> {
    use egui::epaint::{FontColorTransferFunction, text::{Fonts, TextOptions}};
    let options = TextOptions { max_texture_side: 4096, color_transfer_function: FontColorTransferFunction::Off, font_hinting: false, ..Default::default() };
    let mut fonts = Fonts::new(options, crate::theme::font_definitions().clone());
    let galley = fonts.with_pixels_per_point(1.0).layout_no_wrap(text.to_string(), crate::theme::bold(RASTER), Color32::WHITE);
    let atlas = fonts.image();
    let pad = (RASTER * PAD).round() as i32;
    let size = galley.rect.size();
    if !(size.x >= 1.0 && size.y >= 1.0) {
        return None;
    }
    let (w, h) = (size.x.ceil() as u32 + 2 * pad as u32, size.y.ceil() as u32 + 2 * pad as u32);
    let mut ink = GrayImage::new(w, h);
    let mut empty = true;
    for row in &galley.rows {
        for g in &row.glyphs {
            let (min, max) = (g.uv_rect.min, g.uv_rect.max);
            let at = row.pos + g.pos.to_vec2() + g.uv_rect.offset;
            let (x0, y0) = (at.x.round() as i32 + pad, at.y.round() as i32 + pad);
            for v in min[1]..max[1] {
                for u in min[0]..max[0] {
                    let (x, y) = (x0 + (u - min[0]) as i32, y0 + (v - min[1]) as i32);
                    let a = atlas.pixels.get(v as usize * atlas.size[0] + u as usize).map_or(0, |p| p.a());
                    if a > 0 && x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                        let p = &mut ink.get_pixel_mut(x as u32, y as u32).0[0];
                        *p = a.max(*p);
                        empty = false;
                    }
                }
            }
        }
    }
    if empty {
        return None;
    }
    let steps: Vec<(i32, i32)> = halo_steps().map(|d| ((d.x * RASTER * HALO).round() as i32, (d.y * RASTER * HALO).round() as i32)).collect();
    let halo = GrayImage::from_fn(w, h, |x, y| {
        let a = steps.iter().map(|(dx, dy)| {
            let (x, y) = (x as i32 + dx, y as i32 + dy);
            if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 { ink.get_pixel(x as u32, y as u32).0[0] } else { 0 }
        });
        Luma([a.max().unwrap_or(0)])
    });
    Some(Mask { ink, halo })
}

/// Directions in which the letters are repeated for the soft edge.
pub fn halo_steps() -> impl Iterator<Item = egui::Vec2> {
    (0..12).map(|i| egui::Vec2::angled(i as f32 * std::f32::consts::TAU / 12.0))
}

/// Write `text` onto the pixels of a photo. `img` shows exactly the part `seen` of the page.
pub fn draw(img: &mut RgbImage, seen: &RectMm, paper: &RectMm, turn: i32, c: &Caption, text: &str) {
    let Some(m) = raster(text) else { return };
    let ratio = (m.ink.width() as f32 / RASTER, m.ink.height() as f32 / RASTER);
    let Some((r, _)) = place(seen, paper, turn, c, ratio) else { return };
    let (kx, ky) = (img.width() as f32 / seen.w, img.height() as f32 / seen.h);
    let (w, h) = ((r.w * kx).round() as u32, (r.h * ky).round() as u32);
    if w == 0 || h == 0 || w > img.width() || h > img.height() {
        return;
    }
    let fit = |g: &GrayImage| {
        let g = match turn.rem_euclid(360) / 90 {
            1 => imageops::rotate90(g),
            2 => imageops::rotate180(g),
            3 => imageops::rotate270(g),
            _ => g.clone(),
        };
        imageops::resize(&g, w, h, imageops::FilterType::Triangle)
    };
    let (ink, halo) = (fit(&m.ink), fit(&m.halo));
    let x0 = (((r.x - seen.x) * kx).round().max(0.0) as u32).min(img.width() - w);
    let y0 = (((r.y - seen.y) * ky).round().max(0.0) as u32).min(img.height() - h);
    let mix = |under: &mut [u8; 3], over: Color32, a: f32| {
        for (u, o) in under.iter_mut().zip([over.r(), over.g(), over.b()]) {
            *u = (*u as f32 + (o as f32 - *u as f32) * a).round() as u8;
        }
    };
    for y in 0..h {
        for x in 0..w {
            let p = &mut img.get_pixel_mut(x0 + x, y0 + y).0;
            mix(p, c.color.halo(), halo.get_pixel(x, y).0[0] as f32 / 255.0 * HALO_ALPHA);
            mix(p, c.color.ink(), ink.get_pixel(x, y).0[0] as f32 / 255.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn cap(kind: CaptionKind, corner: Corner) -> Caption {
        Caption { kind, text: "Urlaub 2026".into(), corner, ..Default::default() }
    }

    #[test]
    fn the_right_words() {
        let day = Some(Taken { year: 2026, month: 12, day: 24 });
        let c = |kind| cap(kind, Corner::TopLeft);
        assert_eq!(c(CaptionKind::Off).line("a.jpg", day), None);
        assert!(["24.12.2026", "2026-12-24"].contains(&c(CaptionKind::Date).line("a.jpg", day).unwrap().as_str()));
        assert_eq!(c(CaptionKind::Date).line("a.jpg", None), None, "no wrong date, rather none");
        assert_eq!(c(CaptionKind::Name).line("Strand.2.jpg", day).unwrap(), "Strand.2");
        assert_eq!(c(CaptionKind::Text).line("a.jpg", day).unwrap(), "Urlaub 2026");
        let blank = Caption { text: " \u{7} \n ".into(), ..c(CaptionKind::Text) };
        assert_eq!(blank.line("a.jpg", day), None);
    }

    #[test]
    fn texts_from_files_are_cleaned() {
        let c = Caption { text: format!("a\nb\0c\u{1b}{}", "ä".repeat(5000)), ..Default::default() }.sanitize();
        assert!(c.text.starts_with("abcä") && c.text.chars().count() == MAX_TEXT);
    }

    #[test]
    fn text_stays_in_its_corner_and_on_the_paper() {
        // Borderless: the photo reaches 1 mm past the paper.
        let (seen, paper) = (RectMm::new(-1.0, -1.0, 104.0, 154.0), RectMm::new(0.0, 0.0, 102.0, 152.0));
        for corner in Corner::ALL {
            for turn in [0, 90, 180, 270] {
                for ratio in [(5.0, 1.4), (90.0, 1.4)] {
                    let (r, size) = place(&seen, &paper, turn, &cap(CaptionKind::Text, corner), ratio).unwrap();
                    assert!(r.x > 2.0 && r.y > 2.0 && r.right() < 100.0 && r.bottom() < 150.0, "{corner:?} {turn} {r:?}");
                    assert!(size > 0.0 && size <= 5.11);
                }
            }
        }
        let at = |corner, turn| {
            let (r, _) = place(&seen, &paper, turn, &cap(CaptionKind::Text, corner), (5.0, 1.4)).unwrap();
            (r.x > 40.0, r.y > 70.0)
        };
        assert_eq!(at(Corner::BottomRight, 0), (true, true));
        assert_eq!(at(Corner::TopRight, 0), (true, false));
        // The photo lies on its side (turned clockwise): its top left corner is now top right.
        assert_eq!(at(Corner::TopLeft, 90), (true, false));
        assert_eq!(at(Corner::BottomRight, 90), (false, true));
        assert_eq!(at(Corner::BottomRight, 180), (false, false));
        assert_eq!(at(Corner::TopLeft, 270), (false, true));
        assert!(place(&RectMm::new(200.0, 0.0, 10.0, 10.0), &paper, 0, &Caption::default(), (5.0, 1.4)).is_none(), "outside the paper");
    }

    /// Letters arrive on the photo, in the chosen corner and colour, and nowhere else.
    #[test]
    fn letters_reach_the_photo() {
        let page = RectMm::new(0.0, 0.0, 150.0, 100.0);
        for (corner, turn, right, bottom) in [(Corner::BottomRight, 0, true, true), (Corner::TopLeft, 0, false, false), (Corner::TopLeft, 90, true, false)] {
            let mut img = RgbImage::from_pixel(1200, 800, Rgb([40, 90, 160]));
            let c = Caption { color: TextColor::Yellow, ..cap(CaptionKind::Text, corner) };
            draw(&mut img, &page, &page, turn, &c, "Urlaub 2026");
            let yellow: Vec<(u32, u32)> = img.enumerate_pixels().filter(|(_, _, p)| p.0 == [255, 221, 51]).map(|(x, y, _)| (x, y)).collect();
            assert!(yellow.len() > 200, "{corner:?} {turn}: {}", yellow.len());
            assert!(yellow.iter().all(|&(x, y)| (x > 600) == right && (y > 400) == bottom), "{corner:?} {turn}");
            let wide = yellow.iter().map(|p| p.0).max().unwrap() - yellow.iter().map(|p| p.0).min().unwrap();
            let high = yellow.iter().map(|p| p.1).max().unwrap() - yellow.iter().map(|p| p.1).min().unwrap();
            assert_eq!(high > wide, turn == 90, "the text follows the photo");
            assert_eq!(img.get_pixel(600, 400).0, [40, 90, 160], "the rest is untouched");
        }
    }

    #[test]
    fn odd_texts_and_sizes_do_no_harm() {
        let page = RectMm::new(0.0, 0.0, 100.0, 100.0);
        for text in [" ", "\u{200d}", "漢字かな交じり文", "🎄🎅", "مرحبا", &"W".repeat(MAX_TEXT), "e\u{301}\u{301}\u{301}"] {
            for side in [1, 3, 40, 500] {
                let mut img = RgbImage::from_pixel(side, side, Rgb([128; 3]));
                draw(&mut img, &page, &page, 0, &cap(CaptionKind::Text, Corner::BottomRight), text);
            }
        }
    }
}
