//! The day a photo was taken, from the EXIF data in the file. Files come from anywhere, so every
//! offset is checked, only a few values are read, and anything odd simply means "no date".

use std::io::{Read, Seek, SeekFrom};

/// Day a photo was taken, as the camera's clock said.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Taken {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Taken {
    /// From the EXIF form "2026:12:24 18:30:00" (only the date is used).
    pub fn parse(s: &[u8]) -> Option<Taken> {
        let num = |from: usize, len: usize| -> Option<u16> {
            let part = s.get(from..from + len)?;
            part.iter().all(u8::is_ascii_digit).then(|| part.iter().fold(0, |n, d| n * 10 + (d - b'0') as u16))
        };
        let sep = |i: usize| matches!(s.get(i), Some(b':' | b'-' | b'/' | b'.'));
        if !sep(4) || !sep(7) || s.get(10).is_some_and(u8::is_ascii_digit) {
            return None;
        }
        let (year, month, day) = (num(0, 4)?, num(5, 2)? as u8, num(8, 2)? as u8);
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        ((1826..=2200).contains(&year) && (1..=days).contains(&day)).then_some(Taken { year, month, day })
    }

    pub fn text(self) -> String {
        let Taken { year, month, day } = self;
        crate::i18n::ts(format!("{day:02}.{month:02}.{year}"), format!("{year}-{month:02}-{day:02}"))
    }
}

/// Most entries looked at in one directory (cameras write a few dozen).
const MAX_ENTRIES: u16 = 1000;

/// The date in an EXIF block, with or without its "Exif\0\0" start.
pub fn taken(exif: &[u8]) -> Option<Taken> {
    let tiff = exif.strip_prefix(b"Exif\0\0").unwrap_or(exif);
    taken_from_tiff(&mut std::io::Cursor::new(tiff))
}

/// The date in TIFF-shaped data: an EXIF block or a TIFF file itself.
pub fn taken_from_tiff<R: Read + Seek>(r: &mut R) -> Option<Taken> {
    let head: [u8; 8] = read_at(r, 0)?;
    let little = match &head[..4] {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let n16 = |b: [u8; 2]| if little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) };
    let n32 = |b: [u8; 4]| if little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) };
    // One entry: tag, type, count, value (or where the value is).
    let find = |r: &mut R, dir: u32, tag: u16| -> Option<(u16, u32, u32)> {
        let n = n16(read_at(r, dir as u64)?).min(MAX_ENTRIES);
        for i in 0..n as u64 {
            let e: [u8; 12] = read_at(r, dir as u64 + 2 + i * 12)?;
            if n16([e[0], e[1]]) == tag {
                return Some((n16([e[2], e[3]]), n32([e[4], e[5], e[6], e[7]]), n32([e[8], e[9], e[10], e[11]])));
            }
        }
        None
    };
    const EXIF_DIR: u16 = 0x8769;
    const TAKEN: u16 = 0x9003;
    const DIGITISED: u16 = 0x9004;
    const ASCII: u16 = 2;
    let (_, _, exif_dir) = find(r, n32([head[4], head[5], head[6], head[7]]), EXIF_DIR)?;
    // The date the file was last changed (0x0132) is left out on purpose: a wrong day on paper is
    // worse than none.
    for tag in [TAKEN, DIGITISED] {
        let Some((kind, count, at)) = find(r, exif_dir, tag) else { continue };
        if kind == ASCII && (10..=64).contains(&count) {
            if let Some(d) = read_at::<10>(r, at as u64).and_then(|s| Taken::parse(&s)) {
                return Some(d);
            }
        }
    }
    None
}

fn read_at<const N: usize>(r: &mut (impl Read + Seek), at: u64) -> Option<[u8; N]> {
    let mut b = [0u8; N];
    r.seek(SeekFrom::Start(at)).ok()?;
    r.read_exact(&mut b).ok()?;
    Some(b)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A small EXIF block with one date, in either byte order.
    pub fn block(little: bool, tag: u16, date: &[u8]) -> Vec<u8> {
        let w16 = |v: u16| if little { v.to_le_bytes() } else { v.to_be_bytes() };
        let w32 = |v: u32| if little { v.to_le_bytes() } else { v.to_be_bytes() };
        let mut b = if little { b"II*\0".to_vec() } else { b"MM\0*".to_vec() };
        b.extend(w32(8));
        for (tag, kind, count, value) in [(0x8769, 4, 1, 26), (tag, 2, date.len() as u32, 44)] {
            b.extend(w16(1));
            b.extend(w16(tag));
            b.extend(w16(kind));
            b.extend(w32(count));
            b.extend(w32(value));
            b.extend(w32(0));
        }
        assert_eq!(b.len(), 44);
        b.extend(date);
        b
    }

    const XMAS: Taken = Taken { year: 2026, month: 12, day: 24 };

    #[test]
    fn date_is_found_in_both_byte_orders() {
        for little in [true, false] {
            let b = block(little, 0x9003, b"2026:12:24 18:30:00\0");
            assert_eq!(taken(&b), Some(XMAS));
            assert_eq!(taken(&[&b"Exif\0\0"[..], &b].concat()), Some(XMAS));
        }
        assert_eq!(taken(&block(true, 0x9004, b"2026:12:24 18:30:00\0")), Some(XMAS), "digitised");
        assert_eq!(taken(&block(true, 0x9010, b"2026:12:24 18:30:00\0")), None, "another entry");
    }

    #[test]
    fn impossible_dates_are_refused() {
        for s in ["0000:00:00 00:00:00", "2026:13:01 00:00:00", "2026:02:29 00:00:00", "2026:04:31 00:00:00", "    :  :     :  :  ", "2026-1-1", "20261224", "", "2026:12:241", "+026:12:24"] {
            assert_eq!(Taken::parse(s.as_bytes()), None, "{s}");
        }
        assert!(Taken::parse(b"2028:02:29 10:00:00").is_some(), "leap year");
        assert!(Taken::parse(b"2026-12-24").is_some());
    }

    /// Every possible cut and every single changed byte: a wrong or missing date is fine, a crash
    /// or an endless loop is not.
    #[test]
    fn broken_blocks_do_no_harm() {
        let good = block(true, 0x9003, b"2026:12:24 18:30:00\0");
        for n in 0..good.len() {
            let _ = taken(&good[..n]);
        }
        for i in 0..good.len() {
            for v in [0, 1, 0x7f, 0x80, 0xff] {
                let mut b = good.clone();
                b[i] = v;
                let _ = taken(&b);
            }
        }
        let mut looped = good.clone();
        looped[18..22].copy_from_slice(&8u32.to_le_bytes()); // the inner list points to the outer one
        assert_eq!(taken(&looped), None);
        assert_eq!(taken(&[0xff; 4096]), None);
    }
}
