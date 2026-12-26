//! macOS: decoding HEIC, AVIF, JPEG XL and camera RAW with Apple's own ImageIO (kept patched by
//! macOS updates), and the language of the system. Plain C interfaces, no extra library.

use crate::exif::Taken;
use crate::render::{Codec, Info, check_size, missing_codec};
use image::{DynamicImage, RgbImage};
use std::ffi::c_void;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

type Ref = *const c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(r: Ref);
    fn CFURLCreateFromFileSystemRepresentation(alloc: Ref, bytes: *const u8, len: isize, is_dir: u8) -> Ref;
    fn CFDictionaryGetValue(dict: Ref, key: Ref) -> Ref;
    fn CFGetTypeID(r: Ref) -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFDictionaryGetTypeID() -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFNumberGetValue(num: Ref, kind: isize, out: *mut c_void) -> u8;
    fn CFLocaleCopyPreferredLanguages() -> Ref;
    fn CFArrayGetCount(a: Ref) -> isize;
    fn CFArrayGetValueAtIndex(a: Ref, i: isize) -> Ref;
    fn CFStringGetCString(s: Ref, buf: *mut u8, len: isize, encoding: u32) -> u8;
}

#[link(name = "ImageIO", kind = "framework")]
unsafe extern "C" {
    fn CGImageSourceCreateWithURL(url: Ref, options: Ref) -> Ref;
    fn CGImageSourceCopyPropertiesAtIndex(src: Ref, i: usize, options: Ref) -> Ref;
    fn CGImageSourceCreateImageAtIndex(src: Ref, i: usize, options: Ref) -> Ref;
    static kCGImagePropertyPixelWidth: Ref;
    static kCGImagePropertyPixelHeight: Ref;
    static kCGImagePropertyOrientation: Ref;
    static kCGImagePropertyDPIWidth: Ref;
    static kCGImagePropertyExifDictionary: Ref;
    static kCGImagePropertyExifDateTimeOriginal: Ref;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGImageGetWidth(i: Ref) -> usize;
    fn CGImageGetHeight(i: Ref) -> usize;
    fn CGColorSpaceCreateWithName(name: Ref) -> Ref;
    fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bits: usize, stride: usize, space: Ref, info: u32) -> Ref;
    fn CGContextDrawImage(ctx: Ref, r: Rect, img: Ref);
    static kCGColorSpaceSRGB: Ref;
}

/// A Core Foundation object we own: released when it goes out of scope.
struct Owned(Ref);

impl Owned {
    fn new(r: Ref) -> Option<Owned> {
        // `then`, not `then_some`: that would build (and release) an Owned even for null.
        (!r.is_null()).then(|| Owned(r))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

fn number(dict: &Owned, key: Ref) -> Option<f64> {
    const F64: isize = 13; // kCFNumberDoubleType
    unsafe {
        let v = CFDictionaryGetValue(dict.0, key);
        if v.is_null() || CFGetTypeID(v) != CFNumberGetTypeID() {
            return None;
        }
        let mut out = 0f64;
        CFNumberGetValue(v, F64, &mut out as *mut f64 as *mut c_void);
        out.is_finite().then_some(out)
    }
}

/// The day the photo was taken, as the camera wrote it.
fn taken(props: &Owned) -> Option<Taken> {
    const UTF8: u32 = 0x0800_0100;
    unsafe {
        let exif = CFDictionaryGetValue(props.0, kCGImagePropertyExifDictionary);
        if exif.is_null() || CFGetTypeID(exif) != CFDictionaryGetTypeID() {
            return None;
        }
        let s = CFDictionaryGetValue(exif, kCGImagePropertyExifDateTimeOriginal);
        if s.is_null() || CFGetTypeID(s) != CFStringGetTypeID() {
            return None;
        }
        let mut buf = [0u8; 64];
        if CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, UTF8) == 0 {
            return None;
        }
        Taken::parse(std::ffi::CStr::from_bytes_until_nul(&buf).ok()?.to_bytes())
    }
}

struct Source {
    src: Owned,
    /// As stored, before the camera's orientation is applied.
    size: (u32, u32),
    orientation: u8,
    dpi: Option<f32>,
    taken: Option<Taken>,
}

fn open(path: &Path, c: Codec) -> Result<Source, String> {
    let bad = || missing_codec(c).to_string();
    unsafe {
        let bytes = path.as_os_str().as_bytes();
        let url = Owned::new(CFURLCreateFromFileSystemRepresentation(std::ptr::null(), bytes.as_ptr(), bytes.len() as isize, 0)).ok_or_else(bad)?;
        let src = Owned::new(CGImageSourceCreateWithURL(url.0, std::ptr::null())).ok_or_else(bad)?;
        let props = Owned::new(CGImageSourceCopyPropertiesAtIndex(src.0, 0, std::ptr::null())).ok_or_else(bad)?;
        let w = number(&props, kCGImagePropertyPixelWidth).ok_or_else(bad)?;
        let h = number(&props, kCGImagePropertyPixelHeight).ok_or_else(bad)?;
        let size = (w.clamp(0.0, 4e9) as u32, h.clamp(0.0, 4e9) as u32);
        check_size(size.0, size.1)?; // before any pixel memory is taken
        let orientation = number(&props, kCGImagePropertyOrientation).filter(|o| (1.0..=8.0).contains(o)).unwrap_or(1.0) as u8;
        let dpi = number(&props, kCGImagePropertyDPIWidth).map(|d| d as f32).filter(|d| (10.0..=10_000.0).contains(d));
        Ok(Source { src, size, orientation, dpi, taken: taken(&props) })
    }
}

pub fn info(path: &Path, c: Codec) -> Result<Info, String> {
    let s = open(path, c)?;
    let (w, h) = s.size;
    Ok(Info { px: if s.orientation >= 5 { (h, w) } else { (w, h) }, dpi: s.dpi, taken: s.taken })
}

/// The picture in sRGB (Core Graphics converts from the photo's own colour space), upright.
pub fn load(path: &Path, c: Codec) -> Result<DynamicImage, String> {
    let s = open(path, c)?;
    let bad = || missing_codec(c).to_string();
    let (w, h, buf) = unsafe {
        let img = Owned::new(CGImageSourceCreateImageAtIndex(s.src.0, 0, std::ptr::null())).ok_or_else(bad)?;
        let (w, h) = (CGImageGetWidth(img.0), CGImageGetHeight(img.0));
        check_size(u32::try_from(w).unwrap_or(u32::MAX), u32::try_from(h).unwrap_or(u32::MAX))?;
        let space = Owned::new(CGColorSpaceCreateWithName(kCGColorSpaceSRGB)).ok_or_else(bad)?;
        // White paper shows through transparent parts.
        let mut buf = vec![0xffu8; w * h * 4];
        const RGBX: u32 = 5; // kCGImageAlphaNoneSkipLast
        let ctx = Owned::new(CGBitmapContextCreate(buf.as_mut_ptr() as *mut c_void, w, h, 8, w * 4, space.0, RGBX)).ok_or_else(bad)?;
        CGContextDrawImage(ctx.0, Rect { x: 0.0, y: 0.0, w: w as f64, h: h as f64 }, img.0);
        drop(ctx);
        (w as u32, h as u32, buf)
    };
    let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
    for p in buf.chunks_exact(4) {
        rgb.extend_from_slice(&p[..3]);
    }
    drop(buf);
    let mut img: DynamicImage = RgbImage::from_raw(w, h, rgb).ok_or_else(bad)?.into();
    if let Some(o) = image::metadata::Orientation::from_exif(s.orientation) {
        img.apply_orientation(o);
    }
    Ok(img)
}

/// The first language in System Settings, e.g. "de-DE".
pub fn language() -> Option<String> {
    const UTF8: u32 = 0x0800_0100;
    unsafe {
        let list = Owned::new(CFLocaleCopyPreferredLanguages())?;
        if CFArrayGetCount(list.0) < 1 {
            return None;
        }
        let mut buf = [0u8; 64];
        if CFStringGetCString(CFArrayGetValueAtIndex(list.0, 0), buf.as_mut_ptr(), buf.len() as isize, UTF8) == 0 {
            return None;
        }
        std::ffi::CStr::from_bytes_until_nul(&buf).ok()?.to_str().ok().map(str::to_string)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join("mrphotoprint-tests").join("mac");
        std::fs::create_dir_all(&d).unwrap();
        d.join(name)
    }

    /// Apple's own converter makes the HEIC, so the file is a real one.
    #[test]
    fn heic_opens_upright_and_in_the_right_colours() {
        let (png, heic) = (tmp("a.png"), tmp("a.heic"));
        RgbImage::from_fn(320, 200, |x, _| if x < 160 { Rgb([220, 30, 30]) } else { Rgb([30, 30, 220]) }).save(&png).unwrap();
        let _ = std::fs::remove_file(&heic);
        let ok = std::process::Command::new("/usr/bin/sips").args(["-s", "format", "heic"]).arg(&png).arg("--out").arg(&heic).output().unwrap();
        if !heic.exists() {
            eprintln!("this Mac has no HEIC encoder, skipped: {}", String::from_utf8_lossy(&ok.stderr));
            return;
        }
        assert_eq!(crate::render::codec_of(&heic), Codec::Heif);
        assert_eq!(crate::render::read_info(&heic).unwrap().px, (320, 200));
        let img = crate::render::load_oriented(&heic).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (320, 200));
        let (l, r) = (img.get_pixel(20, 20).0, img.get_pixel(300, 180).0);
        assert!(l[0] > 190 && l[2] < 70 && r[2] > 190 && r[0] < 70, "{l:?} {r:?}");
    }

    #[test]
    fn broken_files_are_refused() {
        let p = tmp("broken.heic");
        std::fs::write(&p, b"\0\0\0\x18ftypheic\0\0\0\0 nothing that could be a picture").unwrap();
        assert!(info(&p, Codec::Heif).is_err());
        assert!(load(&p, Codec::Heif).is_err());
        assert!(load(Path::new("/does/not/exist.heic"), Codec::Heif).is_err());
    }

    #[test]
    fn the_system_language_is_readable() {
        assert!(language().is_some_and(|l| l.len() >= 2));
    }
}
