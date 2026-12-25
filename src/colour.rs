//! Colour profiles. Phones and cameras often save photos in a wider colour space than sRGB
//! (iPhones: Display P3). Printers and screens are fed sRGB, so without conversion such photos
//! come out duller than they are.

use image::DynamicImage;
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformExecutor, TransformOptions};

/// Larger embedded profiles are ignored (real ones are a few KB, big printer profiles ~2 MB).
pub const MAX_PROFILE: usize = 4 * 1024 * 1024;

/// The picture in sRGB. Without a usable RGB profile it stays as it is – a broken profile must
/// never stop a photo from being printed.
pub fn to_srgb(img: DynamicImage, profile: Option<Vec<u8>>) -> DynamicImage {
    let Some(icc) = profile.filter(|p| !p.is_empty() && p.len() <= MAX_PROFILE) else { return img };
    // Grey pictures and CMYK profiles (their pixels are already converted) are left alone.
    if !img.color().has_color() {
        return img;
    }
    let alpha = img.color().has_alpha();
    let (layout, n) = if alpha { (Layout::Rgba, 4) } else { (Layout::Rgb, 3) };
    // The profile comes from the file, so it is as untrusted as the picture itself.
    let tf = std::panic::catch_unwind(|| {
        let src = ColorProfile::new_from_slice(&icc).ok()?;
        if src.color_space != DataColorSpace::Rgb {
            return None;
        }
        let tf = src.create_transform_8bit(layout, &ColorProfile::new_srgb(), layout, TransformOptions::default()).ok()?;
        (!changes_nothing(&*tf, n)).then_some(tf)
    });
    let Ok(Some(tf)) = tf else { return img };
    // Row by row, so a big photo needs no second copy in memory.
    let convert = |pixels: &mut [u8], width: u32| {
        let mut row = vec![0u8; width as usize * n];
        for line in pixels.chunks_exact_mut(width as usize * n) {
            if tf.transform(line, &mut row).is_ok() {
                line.copy_from_slice(&row);
            }
        }
    };
    if alpha {
        let mut p = img.into_rgba8();
        let w = p.width();
        convert(&mut p, w);
        p.into()
    } else {
        let mut p = img.into_rgb8();
        let w = p.width();
        convert(&mut p, w);
        p.into()
    }
}

/// Most photos carry an sRGB profile; converting those would only cost time.
fn changes_nothing(tf: &(impl TransformExecutor<u8> + ?Sized), n: usize) -> bool {
    let mut src = Vec::new();
    for i in 0..216u32 {
        let c = [i / 36, i / 6 % 6, i % 6, 5];
        src.extend(c[..n].iter().map(|v| (v * 51) as u8));
    }
    let mut dst = vec![0u8; src.len()];
    tf.transform(&src, &mut dst).is_ok() && src.iter().zip(&dst).all(|(a, b)| a.abs_diff(*b) <= 1)
}

/// The sRGB profile that is written into exported pictures.
pub fn srgb_profile() -> Option<Vec<u8>> {
    ColorProfile::new_srgb().encode().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GrayImage, Luma, Rgb, RgbImage, Rgba, RgbaImage};

    fn p3() -> Option<Vec<u8>> {
        ColorProfile::new_display_p3().encode().ok()
    }

    #[test]
    fn iphone_colours_are_converted() {
        let img = RgbImage::from_pixel(5, 3, Rgb([200, 80, 60]));
        let out = to_srgb(img.into(), p3()).to_rgb8();
        assert_eq!(out.dimensions(), (5, 3));
        let c = out.get_pixel(4, 2).0;
        // The same colour needs a stronger red and less green in the smaller sRGB space.
        assert!(c[0] > 208 && c[1] < 76, "{c:?}");
        // White stays white: no colour cast on the paper.
        let white = to_srgb(RgbImage::from_pixel(1, 1, Rgb([255; 3])).into(), p3()).to_rgb8();
        assert!(white.get_pixel(0, 0).0.iter().all(|&v| v >= 254));
    }

    #[test]
    fn transparency_is_kept() {
        let img = RgbaImage::from_pixel(2, 2, Rgba([200, 80, 60, 77]));
        let out = to_srgb(img.into(), p3());
        assert_eq!(out.to_rgba8().get_pixel(1, 1).0[3], 77);
        assert!(out.color().has_alpha());
    }

    #[test]
    fn srgb_grey_and_unmarked_photos_stay_untouched() {
        let img: DynamicImage = RgbImage::from_fn(16, 16, |x, y| Rgb([x as u8 * 16, y as u8 * 16, 90])).into();
        assert_eq!(to_srgb(img.clone(), None), img);
        assert_eq!(to_srgb(img.clone(), srgb_profile()), img);
        let grey: DynamicImage = GrayImage::from_pixel(4, 4, Luma([120])).into();
        assert_eq!(to_srgb(grey.clone(), p3()), grey);
    }

    #[test]
    fn hostile_profiles_never_stop_a_photo() {
        let img: DynamicImage = RgbImage::from_pixel(4, 4, Rgb([10, 200, 30])).into();
        let good = p3().unwrap();
        assert_eq!(to_srgb(img.clone(), Some(vec![])), img);
        assert_eq!(to_srgb(img.clone(), Some(b"not a profile".to_vec())), img);
        assert_eq!(to_srgb(img.clone(), Some(vec![0xff; MAX_PROFILE + 1])), img);
        // Cut off anywhere, or with any byte broken: a picture of the same size comes back.
        for cut in 0..good.len() {
            assert_eq!(to_srgb(img.clone(), Some(good[..cut].to_vec())).width(), 4);
            for v in [0x00, 0x7f, 0xff] {
                let mut bad = good.clone();
                bad[cut] = v;
                assert_eq!(to_srgb(img.clone(), Some(bad)).height(), 4);
            }
        }
    }
}
