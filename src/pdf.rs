//! The smallest PDF that carries finished sheets to the printer: one JPEG picture per page.
//! Everything in it is made by this program; no text from outside goes into it.

use std::io::Write;

pub struct Pdf {
    out: Vec<u8>,
    /// Byte offset of each object (index 0 = object 1).
    offsets: Vec<usize>,
    pages: Vec<usize>,
}

impl Pdf {
    pub fn new() -> Pdf {
        // Objects 1 (catalogue) and 2 (page list) are written last.
        Pdf { out: b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec(), offsets: vec![0, 0], pages: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.out.len()
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    fn object(&mut self, body: &[&[u8]]) -> usize {
        self.offsets.push(self.out.len());
        let n = self.offsets.len();
        self.put(n, body);
        n
    }

    fn put(&mut self, n: usize, body: &[&[u8]]) {
        self.out.extend_from_slice(format!("{n} 0 obj\n").as_bytes());
        for b in body {
            self.out.extend_from_slice(b);
        }
        self.out.extend_from_slice(b"\nendobj\n");
    }

    /// Add a page of the given size that is completely covered by an RGB JPEG.
    pub fn add_page(&mut self, w_mm: f32, h_mm: f32, jpeg: &[u8], px: (u32, u32)) {
        let head = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            px.0,
            px.1,
            jpeg.len()
        );
        let image = self.object(&[head.as_bytes(), jpeg, b"\nendstream"]);
        let pt = |mm: f32| mm / 25.4 * 72.0;
        let (w, h) = (pt(w_mm), pt(h_mm));
        let draw = format!("q {w:.3} 0 0 {h:.3} 0 0 cm /I Do Q");
        let content = self.object(&[format!("<< /Length {} >>\nstream\n{draw}\nendstream", draw.len()).as_bytes()]);
        let page = self.object(&[format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.3} {h:.3}] /Resources << /XObject << /I {image} 0 R >> >> /Contents {content} 0 R >>"
        )
        .as_bytes()]);
        self.pages.push(page);
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.offsets[0] = self.out.len();
        self.put(1, &[b"<< /Type /Catalog /Pages 2 0 R >>"]);
        self.offsets[1] = self.out.len();
        let kids: Vec<String> = self.pages.iter().map(|p| format!("{p} 0 R")).collect();
        let list = format!("<< /Type /Pages /Count {} /Kids [{}] >>", kids.len(), kids.join(" "));
        self.put(2, &[list.as_bytes()]);
        let xref = self.out.len();
        let n = self.offsets.len() + 1;
        let _ = write!(self.out, "xref\n0 {n}\n0000000000 65535 f \n");
        for o in &self.offsets {
            let _ = write!(self.out, "{o:010} 00000 n \n");
        }
        let _ = write!(self.out, "trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n");
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        let mut p = Pdf::new();
        for w in [30u32, 40] {
            let mut jpeg = Vec::new();
            let img = image::RgbImage::from_pixel(w, 20, image::Rgb([200, 40, 40]));
            image::codecs::jpeg::JpegEncoder::new(&mut jpeg).encode_image(&img).unwrap();
            p.add_page(101.6, 152.4, &jpeg, (w, 20));
        }
        assert_eq!(p.page_count(), 2);
        p.finish()
    }

    #[test]
    fn every_object_is_where_the_table_says() {
        let pdf = sample();
        let find = |s: &[u8]| pdf.windows(s.len()).rposition(|w| w == s).unwrap();
        let xref: usize = std::str::from_utf8(&pdf[find(b"startxref\n") + 10..]).unwrap().lines().next().unwrap().parse().unwrap();
        assert!(pdf[xref..].starts_with(b"xref\n0 9\n"));
        let table = &pdf[xref + 9..];
        for n in 1..9usize {
            let line = std::str::from_utf8(&table[n * 20..n * 20 + 20]).unwrap();
            let at: usize = line[..10].parse().unwrap();
            assert!(pdf[at..].starts_with(format!("{n} 0 obj\n").as_bytes()), "object {n}");
        }
        assert!(find(b"/MediaBox [0 0 288.000 432.000]") > 0, "4 x 6 inch");
    }

    /// macOS itself can read it, in the size it states.
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_reads_the_pdf() {
        let d = std::env::temp_dir().join("mrphotoprint-tests").join("pdf");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.pdf"), sample()).unwrap();
        let out = std::process::Command::new("/usr/bin/sips").args(["-s", "format", "png"]).arg(d.join("a.pdf")).arg("--out").arg(d.join("a.png")).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let img = image::open(d.join("a.png")).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (288, 432));
        let c = img.get_pixel(140, 200).0;
        assert!(c[0] > 160 && c[1] < 90, "{c:?}");
    }
}
