//! "Improve picture": brightness, contrast, saturation and an automatic correction. The same
//! filter runs on the small preview pictures and on what goes to the printer or into a file; the
//! photo itself is never changed.

use image::{DynamicImage, RgbImage};
use serde::{Deserialize, Serialize};

/// What the person has set. Each value goes from -100 to 100, 0 leaves the photo as it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    /// Measure each photo and use its full range from dark to bright.
    pub auto: bool,
    pub brightness: i32,
    pub contrast: i32,
    pub saturation: i32,
}

impl Look {
    pub fn neutral(&self) -> bool {
        *self == Self::default()
    }

    pub fn sanitize(mut self) -> Self {
        for v in [&mut self.brightness, &mut self.contrast, &mut self.saturation] {
            *v = (*v).clamp(-100, 100);
        }
        self
    }
}

/// Darkest and brightest tone that matter in a photo, and how far its middle has to be lifted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Levels {
    lo: f32,
    hi: f32,
    gamma: f32,
}

impl Default for Levels {
    fn default() -> Self {
        Self { lo: 0.0, hi: 1.0, gamma: 1.0 }
    }
}

/// Side of the small picture that is measured (the size of the thumbnails, so preview and print
/// come to the same result).
pub const MEASURE_SIDE: u32 = 220;

fn luma(p: [u8; 3]) -> u32 {
    (p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) >> 8
}

impl Levels {
    /// Measure a photo that is already as small as a thumbnail.
    pub fn of_thumb(img: &RgbImage) -> Levels {
        let mut hist = [0u32; 256];
        for p in img.pixels() {
            hist[luma(p.0) as usize] += 1;
        }
        let total = img.width() * img.height();
        let at = |share: f32| {
            let want = (total as f32 * share) as u32;
            let mut sum = 0;
            hist.iter().position(|n| { sum += n; sum > want }).unwrap_or(255) as f32 / 255.0
        };
        // Careful limits: fog and night shots shall keep their mood.
        let (lo, mid, hi) = (at(0.005).min(0.25), at(0.5), at(0.995).max(0.6));
        // A plain area has no dark and bright parts to spread.
        if total == 0 || at(0.995) - at(0.005) < 0.1 {
            return Levels::default();
        }
        let mid = ((mid - lo) / (hi - lo)).clamp(0.02, 0.98);
        let gamma = (0.47f32.ln() / mid.ln()).clamp(0.75, 1.2);
        Levels { lo, hi, gamma }
    }

    pub fn of(img: &DynamicImage) -> Levels {
        Levels::of_thumb(&img.thumbnail(MEASURE_SIDE, MEASURE_SIDE).to_rgb8())
    }
}

/// Everything worked out in advance, so a photo needs only table look-ups.
pub struct Filter {
    tone: [u8; 256],
    /// Saturation, 256 = unchanged.
    sat: i32,
}

impl Filter {
    /// None when nothing is to be done.
    pub fn new(look: Look, levels: Levels) -> Option<Filter> {
        let look = look.sanitize();
        if look.neutral() {
            return None;
        }
        let bright = 2f32.powf(-look.brightness as f32 / 100.0);
        let contrast = look.contrast as f32 / 100.0;
        let tone = std::array::from_fn(|i| {
            let mut v = i as f32 / 255.0;
            if look.auto {
                v = ((v - levels.lo) / (levels.hi - levels.lo)).clamp(0.0, 1.0).powf(levels.gamma);
            }
            // Lifts or lowers the middle tones; black stays black and white stays white.
            v = v.powf(bright);
            v += if contrast >= 0.0 { contrast * (v * v * (3.0 - 2.0 * v) - v) } else { contrast * 0.5 * (v - 0.5) };
            (v * 255.0).round().clamp(0.0, 255.0) as u8
        });
        Some(Filter { tone, sat: 256 + look.saturation * 256 / 100 })
    }

    #[inline]
    pub fn px(&self, p: [u8; 3]) -> [u8; 3] {
        let q = p.map(|v| self.tone[v as usize]);
        if self.sat == 256 {
            return q;
        }
        let l = luma(q) as i32;
        q.map(|v| (l + (((v as i32 - l) * self.sat) >> 8)).clamp(0, 255) as u8)
    }

    pub fn apply(&self, img: &mut RgbImage) {
        for p in img.pixels_mut() {
            p.0 = self.px(p.0);
        }
    }

    /// The same for a preview picture.
    pub fn preview(&self, img: &egui::ColorImage) -> egui::ColorImage {
        let mut out = img.clone();
        for p in &mut out.pixels {
            let [r, g, b, a] = p.to_array();
            let [r, g, b] = self.px([r, g, b]);
            *p = egui::Color32::from_rgba_premultiplied(r.min(a), g.min(a), b.min(a), a);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn filter(brightness: i32, contrast: i32, saturation: i32) -> Filter {
        Filter::new(Look { auto: false, brightness, contrast, saturation }, Levels::default()).unwrap()
    }

    #[test]
    fn neutral_settings_do_nothing() {
        assert!(Filter::new(Look::default(), Levels::default()).is_none());
        let auto = Filter::new(Look { auto: true, ..Default::default() }, Levels::default()).unwrap();
        for v in 0..=255u8 {
            assert_eq!(auto.px([v, 255 - v, 7]), [v, 255 - v, 7]);
        }
    }

    #[test]
    fn each_slider_does_what_it_says() {
        let grey = [100, 100, 100];
        assert!(filter(50, 0, 0).px(grey)[0] > 115);
        assert!(filter(-50, 0, 0).px(grey)[0] < 85);
        for b in [-100, -30, 30, 100] {
            assert_eq!(filter(b, 0, 0).px([0, 0, 0]), [0; 3], "black stays black");
            assert_eq!(filter(b, 0, 0).px([255; 3]), [255; 3], "white stays white");
        }
        let c = filter(0, 60, 0);
        assert!(c.px([60; 3])[0] < 60 && c.px([200; 3])[0] > 200);
        let c = filter(0, -60, 0);
        assert!(c.px([60; 3])[0] > 60 && c.px([200; 3])[0] < 200);
        let p = filter(0, 0, 60).px([180, 100, 100]);
        assert!(p[0] > 190 && p[1] < 95, "{p:?}");
        let p = filter(0, 0, -100).px([180, 100, 30]);
        assert!(p[0] == p[1] && p[1] == p[2], "no colour left: {p:?}");
    }

    #[test]
    fn tones_never_change_their_order() {
        for b in [-100, 0, 100] {
            for c in [-100, 0, 100] {
                if let Some(f) = Filter::new(Look { auto: true, brightness: b, contrast: c, saturation: 0 }, Levels { lo: 0.25, hi: 0.6, gamma: 0.75 }) {
                    assert!(f.tone.is_sorted(), "{b} {c}");
                }
            }
        }
    }

    #[test]
    fn automatic_spreads_a_flat_photo_and_leaves_a_good_one() {
        let ramp = |lo: u32, hi: u32| RgbImage::from_fn(200, 100, |x, _| Rgb([(lo + x * (hi - lo) / 199) as u8; 3]));
        let auto = Look { auto: true, ..Default::default() };
        let mut flat = ramp(50, 170);
        let f = Filter::new(auto, Levels::of_thumb(&flat)).unwrap();
        f.apply(&mut flat);
        assert!(flat.get_pixel(0, 0)[0] < 10 && flat.get_pixel(199, 0)[0] > 245);
        let f = Filter::new(auto, Levels::of_thumb(&ramp(0, 255))).unwrap();
        assert!((f.px([128; 3])[0] as i32 - 128).abs() < 20);
        assert_eq!(Levels::of_thumb(&RgbImage::from_pixel(20, 20, Rgb([90, 20, 20]))), Levels::default(), "a plain area stays");
        assert_eq!(Levels::of_thumb(&RgbImage::new(0, 0)), Levels::default());
    }

    #[test]
    fn preview_and_print_agree() {
        let img = RgbImage::from_fn(300, 200, |x, y| Rgb([(40 + x / 2) as u8, (60 + y / 2) as u8, 90]));
        let small = DynamicImage::ImageRgb8(img.clone()).thumbnail(MEASURE_SIDE, MEASURE_SIDE);
        let levels = Levels::of(&DynamicImage::ImageRgb8(img));
        assert_eq!(levels, Levels::of_thumb(&small.to_rgb8()));
        let f = Filter::new(Look { auto: true, brightness: 20, contrast: 10, saturation: 30 }, levels).unwrap();
        let rgba = small.to_rgba8();
        let shown = f.preview(&egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()));
        let mut printed = small.to_rgb8();
        f.apply(&mut printed);
        for (a, b) in shown.pixels.iter().zip(printed.pixels()) {
            assert_eq!([a.r(), a.g(), a.b()], b.0);
        }
    }

    #[test]
    fn wild_values_are_clamped() {
        let l = Look { auto: true, brightness: i32::MAX, contrast: i32::MIN, saturation: 101 }.sanitize();
        assert_eq!((l.brightness, l.contrast, l.saturation), (100, -100, 100));
        assert!(Filter::new(Look { saturation: i32::MAX, ..Default::default() }, Levels::default()).is_some());
    }
}
