//! Printing on macOS through CUPS, the printing system macOS itself uses: printers, papers with
//! their margins, borderless papers, paper types and sources come from the printer. Each sheet is
//! computed here in full resolution and sent as a PDF page of exactly the paper's size.

use super::*;
use crate::pdf::Pdf;
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::ptr::null_mut;
use std::sync::Mutex;

#[repr(C)]
struct CupsOption {
    name: *mut c_char,
    value: *mut c_char,
}

#[repr(C)]
struct CupsDest {
    name: *mut c_char,
    instance: *mut c_char,
    is_default: c_int,
    num_options: c_int,
    options: *mut CupsOption,
}

/// All sizes in 1/100 mm.
#[repr(C)]
#[derive(Clone, Copy)]
struct CupsSize {
    media: [c_char; 128],
    width: c_int,
    length: c_int,
    bottom: c_int,
    left: c_int,
    right: c_int,
    top: c_int,
}

const BORDERLESS: c_uint = 1;
const HTTP_CONTINUE: c_int = 100;
const IPP_OK_MAX: c_int = 0x00ff;

#[link(name = "cups")]
unsafe extern "C" {
    fn cupsGetDests(dests: *mut *mut CupsDest) -> c_int;
    fn cupsFreeDests(n: c_int, dests: *mut CupsDest);
    fn cupsGetOption(name: *const c_char, n: c_int, options: *mut CupsOption) -> *const c_char;
    fn cupsAddOption(name: *const c_char, value: *const c_char, n: c_int, options: *mut *mut CupsOption) -> c_int;
    fn cupsFreeOptions(n: c_int, options: *mut CupsOption);
    fn cupsCopyDestInfo(http: *mut c_void, dest: *mut CupsDest) -> *mut c_void;
    fn cupsFreeDestInfo(info: *mut c_void);
    fn cupsGetDestMediaCount(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, flags: c_uint) -> c_int;
    fn cupsGetDestMediaByIndex(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, i: c_int, flags: c_uint, size: *mut CupsSize) -> c_int;
    fn cupsGetDestMediaDefault(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, flags: c_uint, size: *mut CupsSize) -> c_int;
    fn cupsLocalizeDestMedia(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, flags: c_uint, size: *mut CupsSize) -> *const c_char;
    fn cupsLocalizeDestValue(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, option: *const c_char, value: *const c_char) -> *const c_char;
    fn cupsFindDestSupported(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, option: *const c_char) -> *mut c_void;
    fn cupsCreateDestJob(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, job: *mut c_int, title: *const c_char, n: c_int, options: *mut CupsOption) -> c_int;
    fn cupsStartDestDocument(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void, job: c_int, name: *const c_char, format: *const c_char, n: c_int, options: *mut CupsOption, last: c_int) -> c_int;
    fn cupsWriteRequestData(http: *mut c_void, data: *const c_char, len: usize) -> c_int;
    fn cupsFinishDestDocument(http: *mut c_void, dest: *mut CupsDest, info: *mut c_void) -> c_int;
    fn cupsCancelDestJob(http: *mut c_void, dest: *mut CupsDest, job: c_int) -> c_int;
    fn cupsLastErrorString() -> *const c_char;
    fn ippGetCount(attr: *mut c_void) -> c_int;
    fn ippGetString(attr: *mut c_void, i: c_int, lang: *mut *const c_char) -> *const c_char;
}

fn text(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().trim().to_string()).filter(|s| !s.is_empty())
}

fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

/// The list of printers; freed when dropped.
struct Dests {
    n: c_int,
    p: *mut CupsDest,
}

impl Dests {
    fn get() -> Dests {
        let mut p = null_mut();
        let n = unsafe { cupsGetDests(&mut p) };
        Dests { n: if p.is_null() { 0 } else { n.max(0) }, p }
    }

    fn all(&self) -> impl Iterator<Item = *mut CupsDest> + '_ {
        (0..self.n as usize).map(|i| unsafe { self.p.add(i) })
    }

    /// Name on screen: what the person called the printer, otherwise its queue name.
    fn label(d: *mut CupsDest) -> String {
        unsafe {
            let d = &*d;
            let name = text(d.name).unwrap_or_default();
            let info = text(cupsGetOption(c"printer-info".as_ptr(), d.num_options, d.options)).unwrap_or_else(|| name.clone());
            match text(d.instance) {
                Some(i) => format!("{info} ({i})"),
                None => info,
            }
        }
    }

    fn find(&self, label: &str) -> Option<*mut CupsDest> {
        self.all().find(|&d| Dests::label(d) == label)
    }
}

impl Drop for Dests {
    fn drop(&mut self) {
        unsafe { cupsFreeDests(self.n, self.p) }
    }
}

struct Info(*mut c_void);

impl Info {
    fn get(d: *mut CupsDest) -> Option<Info> {
        let p = unsafe { cupsCopyDestInfo(null_mut(), d) };
        (!p.is_null()).then(|| Info(p))
    }
}

impl Drop for Info {
    fn drop(&mut self) {
        unsafe { cupsFreeDestInfo(self.0) }
    }
}

/// A stable small number for a CUPS name (the settings store papers and sources as numbers).
pub(crate) fn id_of(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

fn id16(name: &str) -> i16 {
    let h = id_of(name);
    ((h ^ (h >> 16)) & 0x7fff) as i16
}

/// Many printers only give the technical name of a paper, a paper type or a source. The usual ones
/// get a readable name; whatever a printer names itself (e.g. "Epson Premium Glossy") is kept.
fn paper_name(w: i32, h: i32) -> String {
    const KNOWN: [(i32, i32, &str); 13] = [
        (8_900, 12_700, "9 × 13 cm"),
        (10_160, 15_240, "10 × 15 cm (4 × 6 in)"),
        (12_700, 17_780, "13 × 18 cm (5 × 7 in)"),
        (20_320, 25_400, "20 × 25 cm (8 × 10 in)"),
        (10_500, 14_800, "A6"),
        (14_800, 21_000, "A5"),
        (21_000, 29_700, "A4"),
        (29_700, 42_000, "A3"),
        (32_900, 48_300, "A3+"),
        (21_590, 27_940, "Letter"),
        (21_590, 35_560, "Legal"),
        (11_000, 22_000, "DL"),
        (10_477, 24_130, "Envelope #10"),
    ];
    let near = |a: i32, b: i32| (a - b).abs() <= 60;
    let (s, l) = (w.min(h), w.max(h));
    match KNOWN.iter().find(|k| near(k.0, s) && near(k.1, l)) {
        Some(k) => k.2.to_string(),
        None => format!("{:.0} × {:.0} mm", w as f32 / 100.0, h as f32 / 100.0),
    }
}

fn keyword_name(k: &str) -> String {
    let known = match k {
        "auto" => t("Automatisch", "Automatic"),
        "stationery" => t("Normalpapier", "Plain paper"),
        "stationery-inkjet" => t("Inkjet-Papier", "Inkjet paper"),
        "stationery-coated" => t("Beschichtetes Papier", "Coated paper"),
        "stationery-letterhead" => t("Briefpapier", "Letterhead"),
        "photographic" => t("Fotopapier", "Photo paper"),
        "photographic-glossy" => t("Fotopapier glänzend", "Photo paper, glossy"),
        "photographic-high-gloss" => t("Fotopapier hochglänzend", "Photo paper, high gloss"),
        "photographic-semi-gloss" => t("Fotopapier seidenglänzend", "Photo paper, semi-gloss"),
        "photographic-satin" => t("Fotopapier satiniert", "Photo paper, satin"),
        "photographic-matte" => t("Fotopapier matt", "Photo paper, matte"),
        "cardstock" => t("Karton", "Card stock"),
        "envelope" => t("Umschlag", "Envelope"),
        "labels" => t("Etiketten", "Labels"),
        "transparency" => t("Folie", "Transparency"),
        "disc" => t("CD/DVD", "CD/DVD"),
        "other" => t("Anderes", "Other"),
        "main" => t("Hauptfach", "Main tray"),
        "rear" => t("Einzug hinten", "Rear feed"),
        "photo" => t("Fotofach", "Photo tray"),
        "manual" | "by-pass-tray" => t("Manueller Einzug", "Manual feed"),
        _ => return k.replace('-', " "),
    };
    known.to_string()
}

#[derive(Clone, Debug)]
struct Paper {
    id: i16,
    name: String,
    /// 1/100 mm: width, length, then bottom, left, right, top margin.
    size: (i32, i32),
    margins: (i32, i32, i32, i32),
}

#[derive(Clone, Debug, Default)]
struct Printer {
    papers: Vec<Paper>,
    default: Option<Paper>,
    /// (number, CUPS keyword, name on screen)
    media: Vec<(u32, String, String)>,
    trays: Vec<(i16, String, String)>,
}

/// Asking a network printer takes a moment, so each is asked once.
static KNOWN: Mutex<Option<HashMap<String, Printer>>> = Mutex::new(None);

fn printer(label: &str) -> Printer {
    let mut g = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    if let Some(p) = map.get(label) {
        return p.clone();
    }
    let p = ask(label);
    if !p.papers.is_empty() {
        map.insert(label.to_string(), p.clone());
    }
    p
}

fn ask(label: &str) -> Printer {
    let mut out = Printer::default();
    let dests = Dests::get();
    let Some(d) = dests.find(label) else { return out };
    let Some(info) = Info::get(d) else { return out };
    let empty = CupsSize { media: [0; 128], width: 0, length: 0, bottom: 0, left: 0, right: 0, top: 0 };
    let paper = |s: &mut CupsSize, flags| {
        // Continuous or nonsensical sizes are left out.
        if !(2_000..=200_000).contains(&s.width) || !(2_000..=200_000).contains(&s.length) {
            return None;
        }
        s.media[127] = 0;
        let borderless = s.bottom == 0 && s.left == 0 && s.right == 0 && s.top == 0;
        let keyword = text(s.media.as_ptr()).unwrap_or_default();
        let mut name = text(unsafe { cupsLocalizeDestMedia(null_mut(), d, info.0, flags, s) })
            .filter(|n| *n != keyword && !n.contains('_'))
            .unwrap_or_else(|| paper_name(s.width, s.length));
        if borderless && !is_borderless_name(&name) {
            name.push_str(t(" (randlos)", " (borderless)"));
        }
        let m = |v: c_int| v.clamp(0, 5_000);
        Some(Paper {
            id: id16(&format!("{}x{}{}", s.width, s.length, if borderless { "b" } else { "" })),
            name,
            size: (s.width, s.length),
            margins: (m(s.bottom), m(s.left), m(s.right), m(s.top)),
        })
    };
    unsafe {
        for flags in [0, BORDERLESS] {
            for i in 0..cupsGetDestMediaCount(null_mut(), d, info.0, flags).clamp(0, 2_000) {
                let mut s = empty;
                if cupsGetDestMediaByIndex(null_mut(), d, info.0, i, flags, &mut s) != 0 {
                    if let Some(p) = paper(&mut s, flags) {
                        if !out.papers.iter().any(|q| q.id == p.id) {
                            out.papers.push(p);
                        }
                    }
                }
            }
        }
        let mut s = empty;
        if cupsGetDestMediaDefault(null_mut(), d, info.0, 0, &mut s) != 0 {
            out.default = paper(&mut s, 0);
        }
        let keywords = |option: &CStr| {
            let a = cupsFindDestSupported(null_mut(), d, info.0, option.as_ptr());
            let n = if a.is_null() { 0 } else { ippGetCount(a).clamp(0, 500) };
            (0..n)
                .filter_map(|i| text(ippGetString(a, i, null_mut())))
                .map(|k| {
                    let shown = text(cupsLocalizeDestValue(null_mut(), d, info.0, option.as_ptr(), c(&k).as_ptr())).filter(|s| *s != k).unwrap_or_else(|| keyword_name(&k));
                    (k, shown)
                })
                .collect::<Vec<_>>()
        };
        out.media = keywords(c"media-type").into_iter().map(|(k, s)| (id_of(&k), k, s)).collect();
        out.trays = keywords(c"media-source").into_iter().map(|(k, s)| (id16(&k), k, s)).collect();
    }
    out
}

pub fn list_printers() -> (Vec<String>, Option<String>) {
    let dests = Dests::get();
    let mut names = Vec::new();
    let mut default = None;
    for d in dests.all() {
        let l = Dests::label(d);
        if l.is_empty() || names.contains(&l) {
            continue;
        }
        if unsafe { (*d).is_default } != 0 {
            default = Some(l.clone());
        }
        names.push(l);
    }
    names.sort_by_key(|n| n.to_lowercase());
    (names, default)
}

pub fn caps(name: &str, _dm: Option<&[u8]>) -> Caps {
    let p = printer(name);
    let mm = |v: i32| v as f32 / 100.0;
    Caps {
        papers: p.papers.iter().map(|p| PaperDef { id: p.id, name: p.name.clone(), w_mm: mm(p.size.0), h_mm: mm(p.size.1) }).collect(),
        trays: p.trays.iter().map(|x| TrayDef { id: x.0, name: x.2.clone() }).collect(),
        media: p.media.iter().map(|x| MediaDef { id: x.0, name: x.2.clone() }).collect(),
        resolutions: vec![],
    }
}

fn paper_for(p: &Printer, id: Option<i16>) -> Paper {
    let chosen = id.and_then(|id| p.papers.iter().find(|x| x.id == id));
    chosen.or(p.default.as_ref()).or(p.papers.first()).cloned().unwrap_or(Paper { id: 0, name: "A4".into(), size: (21_000, 29_700), margins: (300, 300, 300, 300) })
}

/// The page as it lies for the layout. A sheet printed in landscape is turned by a quarter
/// anticlockwise from the paper's own (portrait) position, and its margins with it.
fn to_info(p: &Paper, landscape: Option<bool>) -> PageInfo {
    let mm = |v: i32| v as f32 / 100.0;
    let (w, h) = (mm(p.size.0), mm(p.size.1));
    let (bottom, left, right, top) = (mm(p.margins.0), mm(p.margins.1), mm(p.margins.2), mm(p.margins.3));
    let bleed = p.margins == (0, 0, 0, 0);
    let turn = landscape.is_some_and(|l| l != (w > h));
    let (width_mm, height_mm, hard) = if turn { (h, w, [top, right, bottom, left]) } else { (w, h, [left, top, right, bottom]) };
    PageInfo { width_mm, height_mm, hard, dpi: (300.0, 300.0), bleed }
}

pub fn page_info(name: &str, _dm: Option<&[u8]>, paper: Option<i16>, _tray: Option<i16>, _media: Option<u32>, landscape: Option<bool>) -> PageInfo {
    to_info(&paper_for(&printer(name), paper), landscape)
}

/// macOS has no driver dialog of its own; the gear icon opens the printer settings instead.
pub fn properties_dialog(_name: &str, _hwnd: isize, _dm: Option<Vec<u8>>) -> Option<Vec<u8>> {
    if crate::outside::allowed() {
        let _ = std::process::Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.Print-Scan-Settings.extension").spawn();
    }
    None
}

/// Resolution the sheets are computed in: fine enough for photo printers, but never more than
/// about 60 megapixels per sheet.
fn sheet_dpi(quality: i32, page: &PageInfo) -> f32 {
    let want = match quality {
        crate::model::QUALITY_DRAFT | crate::model::QUALITY_LOW => 300.0,
        q if q > 0 => (q as f32).clamp(150.0, 720.0),
        _ => 600.0,
    };
    let inches = page.width_mm / 25.4 * page.height_mm / 25.4;
    want.min((60e6 / inches.max(0.1)).sqrt())
}

/// Paper, source and type in the form CUPS takes for every kind of printer.
fn media_col(p: &Paper, tray: Option<&str>, media: Option<&str>) -> String {
    let (b, l, r, t) = p.margins;
    let mut s = format!(
        "{{media-size={{x-dimension={} y-dimension={}}} media-bottom-margin={b} media-left-margin={l} media-right-margin={r} media-top-margin={t}",
        p.size.0, p.size.1
    );
    // Only plain keywords as the printer listed them; nothing that could end the group early.
    let plain = |v: &str| !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    for (key, v) in [("media-source", tray), ("media-type", media)] {
        if let Some(v) = v.filter(|v| plain(v)) {
            s.push_str(&format!(" {key}={v}"));
        }
    }
    s.push('}');
    s
}

/// Everything that has to be the same for sheets to share one print job.
fn options(job: &PrintJob, sheet: &Sheet, p: &Printer) -> Vec<(&'static str, String)> {
    let paper = paper_for(p, sheet.paper);
    let tray = sheet.tray.and_then(|id| p.trays.iter().find(|x| x.0 == id)).map(|x| x.1.as_str());
    let media = sheet.media.and_then(|id| p.media.iter().find(|x| x.0 == id)).map(|x| x.1.as_str());
    let mut o = vec![("media-col", media_col(&paper, tray, media)), ("print-scaling", "none".to_string()), ("sides", "one-sided".to_string())];
    match job.job.quality {
        crate::model::QUALITY_DRAFT | crate::model::QUALITY_LOW => o.push(("print-quality", "3".into())),
        crate::model::QUALITY_MEDIUM => o.push(("print-quality", "4".into())),
        crate::model::QUALITY_HIGH => o.push(("print-quality", "5".into())),
        _ => {}
    }
    match job.items[sheet.settings_of].settings(&job.job).color {
        ColorMode::Gray => o.push(("print-color-mode", "monochrome".into())),
        ColorMode::Color => o.push(("print-color-mode", "color".into())),
        ColorMode::AsPrinter => {}
    }
    o
}

struct Options {
    n: c_int,
    p: *mut CupsOption,
}

impl Options {
    fn new(list: &[(&'static str, String)]) -> Options {
        let mut o = Options { n: 0, p: null_mut() };
        for (k, v) in list {
            o.n = unsafe { cupsAddOption(c(k).as_ptr(), c(v).as_ptr(), o.n, &mut o.p) };
        }
        o
    }
}

impl Drop for Options {
    fn drop(&mut self) {
        unsafe { cupsFreeOptions(self.n, self.p) }
    }
}

/// Hand one finished document to macOS.
fn send_document(printer: &str, title: &str, options: &[(&'static str, String)], pdf: &[u8]) -> Result<(), String> {
    let failed = || {
        let why = text(unsafe { cupsLastErrorString() }).unwrap_or_default();
        format!("{} {why}", t("macOS hat den Druckauftrag nicht angenommen:", "macOS did not accept the print job:"))
    };
    let dests = Dests::get();
    let d = dests.find(printer).ok_or_else(|| ts(format!("Drucker „{printer}“ wurde nicht gefunden."), format!("Printer \"{printer}\" was not found.")))?;
    let info = Info::get(d).ok_or_else(failed)?;
    let opts = Options::new(options);
    let title = c(title);
    unsafe {
        let mut id = 0;
        if cupsCreateDestJob(null_mut(), d, info.0, &mut id, title.as_ptr(), opts.n, opts.p) > IPP_OK_MAX || id == 0 {
            return Err(failed());
        }
        let cancel = || {
            let e = failed();
            cupsCancelDestJob(null_mut(), d, id);
            Err(e)
        };
        if cupsStartDestDocument(null_mut(), d, info.0, id, title.as_ptr(), c"application/pdf".as_ptr(), opts.n, opts.p, 1) != HTTP_CONTINUE {
            return cancel();
        }
        for part in pdf.chunks(64 * 1024) {
            if cupsWriteRequestData(null_mut(), part.as_ptr() as *const c_char, part.len()) != HTTP_CONTINUE {
                return cancel();
            }
        }
        if cupsFinishDestDocument(null_mut(), d, info.0) > IPP_OK_MAX {
            return cancel();
        }
    }
    Ok(())
}

/// Sheets waiting to be sent together, and what to report once macOS has taken them.
struct Batch {
    pdf: Pdf,
    options: Vec<(&'static str, String)>,
    title: String,
    settings_of: usize,
    done: Vec<(usize, Option<String>)>,
}

pub fn run_print(job: &PrintJob, ctl: &JobControl, send: &dyn Fn(JobEvent)) -> Result<usize, String> {
    if !crate::outside::print_allowed() {
        return Err(crate::outside::OFF.into());
    }
    let p = printer(&job.printer);
    if p.papers.is_empty() {
        return Err(ts(format!("Drucker „{}“ ist nicht erreichbar.", job.printer), format!("Printer \"{}\" cannot be reached.", job.printer)));
    }
    let one_job = job.job.single_job || job.job.collage();
    let total = job.sheets.len();
    let mut cache: PhotoCache = None;
    let mut batch: Option<Batch> = None;
    let flush = |b: Option<Batch>| -> Result<(), String> {
        let Some(b) = b else { return Ok(()) };
        if b.pdf.page_count() > 0 {
            send_document(&job.printer, &b.title, &b.options, &b.pdf.finish())?;
        }
        for (item, err) in b.done {
            send(JobEvent::ItemDone { item, ok: err.is_none(), message: err.unwrap_or_else(|| t("Gedruckt", "Printed").into()) });
        }
        Ok(())
    };
    for (i, sheet) in job.sheets.iter().enumerate() {
        if !wait_if_paused(ctl) {
            return Err(t("Vom Benutzer gestoppt.", "Stopped by the user.").into());
        }
        let options = options(job, sheet, &p);
        // A new document for other options, for the next photo (unless all go in one job), and
        // before one gets too big for the printer's memory.
        if batch.as_ref().is_some_and(|b| b.options != options || (!one_job && b.settings_of != sheet.settings_of) || b.pdf.page_count() >= 50 || b.pdf.len() > 150_000_000) {
            flush(batch.take())?;
        }
        let first = &job.items[sheet.settings_of];
        let b = batch.get_or_insert_with(|| Batch {
            pdf: Pdf::new(),
            options,
            title: if one_job { "Mr. PhotoPrint".into() } else { first.name.clone() },
            settings_of: sheet.settings_of,
            done: Vec::new(),
        });
        // A sheet without a single readable photo is left out instead of printing blank paper.
        let (readable, mut errors) = first_readable(sheet, &job.items, &mut cache);
        if let Some(from) = readable {
            let dpi = sheet_dpi(job.job.quality, &sheet.page);
            // Photos that cannot be read leave their place empty; the others are still printed.
            let mut good = sheet.clone();
            good.cells = Vec::new();
            for cell in &sheet.cells[from..] {
                match cached(&mut cache, &job.items[cell.item]) {
                    Ok(_) => good.cells.push(cell.clone()),
                    Err(e) => errors.push((cell.item, e)),
                }
            }
            let img = crate::render::render_sheet(&good, &job.items, &job.job, dpi, &mut cache)?;
            // The PDF page lies the way the paper does.
            let paper = paper_for(&p, sheet.paper);
            let turned = (img.width() > img.height()) != (paper.size.0 > paper.size.1);
            let img = if turned { image::imageops::rotate90(&img) } else { img };
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95).encode_image(&img).map_err(|e| e.to_string())?;
            b.pdf.add_page(paper.size.0 as f32 / 100.0, paper.size.1 as f32 / 100.0, &jpeg, img.dimensions());
        }
        for item in finished_items(&job.sheets, i) {
            b.done.push((item, errors.iter().find(|e| e.0 == item).map(|e| e.1.clone())));
        }
        if i + 1 == total {
            flush(batch.take())?;
        }
        send(JobEvent::Sheet { done: i + 1, total });
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paper(w: i32, l: i32, m: (i32, i32, i32, i32)) -> Paper {
        Paper { id: 1, name: "x".into(), size: (w, l), margins: m }
    }

    #[test]
    fn landscape_turns_paper_and_margins() {
        let p = paper(10_160, 15_240, (400, 100, 200, 300));
        let up = to_info(&p, Some(false));
        assert_eq!((up.width_mm, up.height_mm, up.hard), (101.6, 152.4, [1.0, 3.0, 2.0, 4.0]));
        let side = to_info(&p, Some(true));
        // rotate90 (clockwise) of the finished sheet puts its left edge on top, its top edge right.
        assert_eq!((side.width_mm, side.height_mm, side.hard), (152.4, 101.6, [3.0, 2.0, 4.0, 1.0]));
        assert!(!up.bleed && to_info(&paper(10_160, 15_240, (0, 0, 0, 0)), None).bleed);
    }

    #[test]
    fn paper_choice_is_written_for_cups() {
        let p = paper(10_160, 15_240, (0, 0, 0, 0));
        assert_eq!(
            media_col(&p, Some("rear"), Some("photographic-glossy")),
            "{media-size={x-dimension=10160 y-dimension=15240} media-bottom-margin=0 media-left-margin=0 media-right-margin=0 media-top-margin=0 media-source=rear media-type=photographic-glossy}"
        );
        assert!(!media_col(&p, Some("x} evil=1"), None).contains("evil"), "odd names from a printer are left out");
    }

    #[test]
    fn technical_names_become_readable() {
        assert_eq!(paper_name(10_160, 15_240), "10 × 15 cm (4 × 6 in)");
        assert_eq!(paper_name(29_700, 21_000), "A4", "either way round");
        assert_eq!(paper_name(10_000, 20_000), "100 × 200 mm");
        assert_eq!(keyword_name("photographic-glossy"), "Fotopapier glänzend");
        assert_eq!(keyword_name("com.example-pearl"), "com.example pearl");
    }

    #[test]
    fn sheets_stay_within_memory() {
        let small = to_info(&paper(10_160, 15_240, (0, 0, 0, 0)), None);
        assert_eq!(sheet_dpi(crate::model::QUALITY_HIGH, &small), 600.0);
        assert_eq!(sheet_dpi(crate::model::QUALITY_DRAFT, &small), 300.0);
        let a3 = to_info(&paper(29_700, 42_000, (0, 0, 0, 0)), None);
        let d = sheet_dpi(crate::model::QUALITY_HIGH, &a3);
        assert!(d > 400.0 && d < 600.0, "{d}");
    }

    #[test]
    fn asking_macos_for_printers_works_without_any() {
        let _ = list_printers();
        assert!(caps("there is no such printer", None).papers.is_empty());
        assert!(page_info("there is no such printer", None, None, None, None, Some(true)).landscape());
    }

    /// Prints for real into a simulated printer. GitHub starts `ippeveprinter` for it; it needs
    /// `MRPP_FAKE_PRINTER=<printer name>` and never runs by itself.
    #[test]
    #[ignore]
    fn fake_printer_takes_a_borderless_photo() {
        let name = std::env::var("MRPP_FAKE_PRINTER").expect("MRPP_FAKE_PRINTER");
        let (list, _) = list_printers();
        assert!(list.contains(&name), "{list:?}");
        let caps = caps(&name, None);
        println!("{caps:#?}");
        let d = std::env::temp_dir().join("mrphotoprint-tests").join("fake-printer");
        std::fs::create_dir_all(&d).unwrap();
        let file = d.join("quer.png");
        image::RgbImage::from_pixel(1500, 1000, image::Rgb([200, 40, 40])).save(&file).unwrap();
        let mut it = Item::new(file);
        it.px = (1500, 1000);
        let mut job = JobSettings { printer: name.clone(), ignore_hard_margins: true, ..Default::default() };
        job.photo.scale = crate::model::ScaleMode::Fill;
        let four_by_six = caps.papers.iter().find(|p| (p.w_mm - 101.6).abs() < 1.0 && (p.h_mm - 152.4).abs() < 1.0).expect("4x6 paper").id;
        let (paper, tray) = borderless_variant(&caps, Some(four_by_six), None);
        job.photo.paper = paper;
        job.photo.tray = tray;
        job.photo.media = caps.media.first().map(|m| m.id);
        let items = vec![it];
        let sheets = crate::layout::plan_sheets(&items, &[0], &job, &mut |s, l| page_info(&name, None, s.paper, s.tray, s.media, l));
        println!("page {:?}", sheets[0].page);
        let pj = PrintJob { printer: name, devmode: None, sheets, items, job };
        let ctl = JobControl { pause: AtomicBool::new(false), stop: AtomicBool::new(false) };
        let ok = Mutex::new(0);
        run_print(&pj, &ctl, &|e| if matches!(e, JobEvent::ItemDone { ok: true, .. }) { *ok.lock().unwrap() += 1 }).unwrap();
        assert_eq!(*ok.lock().unwrap(), 1);
    }
}
