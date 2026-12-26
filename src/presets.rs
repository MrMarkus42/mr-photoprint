//! Presets of one's own: all print settings under a name. Papers have different numbers on every
//! printer, so the paper size is remembered too and looked up when the printer is another one.

use crate::app::paper_matches;
use crate::caption::one_line;
use crate::model::JobSettings;
use crate::printer::PaperDef;
use serde::{Deserialize, Serialize};

pub const MAX_PRESETS: usize = 50;
/// Longest name, in characters.
pub const MAX_NAME: usize = 40;

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    /// Everything that was set, with the printer it was set for.
    pub job: JobSettings,
    /// Width and height of the chosen paper in millimetres.
    pub paper_mm: Option<(f32, f32)>,
}

pub fn clean_name(s: &str) -> String {
    one_line(s, MAX_NAME).trim().to_string()
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Presets from the settings file, which anyone could have edited.
pub fn sanitize(list: Vec<Preset>) -> Vec<Preset> {
    let mut out: Vec<Preset> = Vec::new();
    for mut p in list {
        p.name = clean_name(&p.name);
        if p.name.is_empty() || out.iter().any(|o| same_name(&o.name, &p.name)) {
            continue;
        }
        p.job = p.job.sanitize();
        p.job.export_dir.clear();
        p.paper_mm = p.paper_mm.filter(|(w, h)| [w, h].iter().all(|v| (10.0..=5000.0).contains(*v)));
        out.push(p);
        if out.len() == MAX_PRESETS {
            break;
        }
    }
    out
}

pub fn position(list: &[Preset], name: &str) -> Option<usize> {
    list.iter().position(|p| same_name(&p.name, &clean_name(name)))
}

/// Save the settings under a name; an existing preset of that name is replaced. False when the
/// name is empty or there are too many.
pub fn store(list: &mut Vec<Preset>, name: &str, job: &JobSettings, papers: &[PaperDef]) -> bool {
    let name = clean_name(name);
    if name.is_empty() {
        return false;
    }
    let mut job = job.clone();
    job.export_dir.clear();
    let paper_mm = job.photo.paper.and_then(|id| papers.iter().find(|p| p.id == id)).map(|p| (p.w_mm, p.h_mm));
    let new = Preset { name, job, paper_mm };
    match position(list, &new.name) {
        Some(i) => list[i] = new,
        None if list.len() >= MAX_PRESETS => return false,
        None => list.push(new),
    }
    true
}

/// Give a preset another name. False when the name is empty or already taken.
pub fn rename(list: &mut [Preset], i: usize, name: &str) -> bool {
    let name = clean_name(name);
    if name.is_empty() || position(list, &name).is_some_and(|k| k != i) {
        return false;
    }
    list[i].name = name;
    true
}

/// The settings a preset gives on the current printer. The flag is false when the printer has no
/// paper of that size (the paper then stays as it is).
pub fn applied(p: &Preset, now: &JobSettings, papers: &[PaperDef]) -> (JobSettings, bool) {
    let mut job = p.job.clone();
    job.printer = now.printer.clone();
    job.export_dir = now.export_dir.clone();
    let known = job.photo.paper.is_none_or(|id| papers.iter().any(|x| x.id == id));
    if p.job.printer == now.printer && known {
        return (job, true);
    }
    // Another printer: its own numbers for sources and paper types mean something else.
    job.photo.tray = None;
    job.photo.media = None;
    if p.job.photo.paper.is_none() {
        return (job, true);
    }
    let found = p.paper_mm.and_then(|(w, h)| papers.iter().find(|x| paper_matches(x.w_mm, x.h_mm, w, h)));
    job.photo.paper = found.map_or(now.photo.paper, |x| Some(x.id));
    (job, found.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ScaleMode;

    fn paper(id: i16, w: f32, h: f32) -> PaperDef {
        PaperDef { id, name: format!("paper {id}"), w_mm: w, h_mm: h }
    }

    fn job(printer: &str, paper: Option<i16>) -> JobSettings {
        let mut j = JobSettings { printer: printer.into(), cols: 2, export_dir: "C:\\Bilder".into(), ..Default::default() };
        j.photo.paper = paper;
        j.photo.tray = Some(4);
        j.photo.media = Some(7);
        j.photo.scale = ScaleMode::Fill;
        j.photo.look.contrast = 20;
        j
    }

    #[test]
    fn save_replace_rename() {
        let papers = [paper(9, 210.0, 297.0)];
        let mut l = Vec::new();
        assert!(!store(&mut l, "  \n ", &job("A", None), &papers), "needs a name");
        assert!(store(&mut l, " Oma ", &job("A", Some(9)), &papers));
        assert_eq!((l[0].name.as_str(), l[0].paper_mm), ("Oma", Some((210.0, 297.0))));
        assert!(l[0].job.export_dir.is_empty(), "folders are not part of a preset");
        assert!(store(&mut l, "oma", &job("A", None), &papers));
        assert_eq!(l.len(), 1, "same name: replaced");
        assert!(store(&mut l, "Album", &job("A", None), &papers));
        assert!(!rename(&mut l, 1, "OMA"), "name taken");
        assert!(!rename(&mut l, 1, " "));
        assert!(rename(&mut l, 1, "album"), "only the spelling changes");
        for i in 0..MAX_PRESETS + 5 {
            store(&mut l, &format!("n{i}"), &job("A", None), &papers);
        }
        assert_eq!(l.len(), MAX_PRESETS);
    }

    #[test]
    fn paper_is_found_again_on_another_printer() {
        let a = [paper(9, 210.0, 297.0), paper(300, 102.0, 152.0)];
        let b = [paper(9, 127.0, 178.0), paper(55, 152.4, 101.6)];
        let mut l = Vec::new();
        store(&mut l, "x", &job("A", Some(300)), &a);
        let mut now = job("A", Some(9));
        now.export_dir = "D:\\Export".into();
        let (j, ok) = applied(&l[0], &now, &a);
        assert!(ok && j.photo.paper == Some(300) && j.photo.tray == Some(4) && j.photo.media == Some(7));
        assert_eq!((j.export_dir.as_str(), j.photo.look.contrast), ("D:\\Export", 20));
        now.printer = "B".into();
        let (j, ok) = applied(&l[0], &now, &b);
        assert!(ok && j.photo.paper == Some(55) && j.photo.tray.is_none() && j.photo.media.is_none());
        assert_eq!((j.printer.as_str(), j.cols), ("B", 2));
        let (j, ok) = applied(&l[0], &now, &b[..1]);
        assert!(!ok && j.photo.paper == Some(9), "unknown size: the paper stays");
    }

    #[test]
    fn edited_files_are_cleaned() {
        let bad = |name: &str| Preset { name: name.into(), job: JobSettings { cols: 9999, ..job("A", None) }, paper_mm: Some((f32::NAN, 5.0)) };
        let mut list = vec![bad("a"), bad("A "), bad(""), bad("\u{1b}b")];
        list.extend((0..200).map(|i| bad(&format!("n{i}{}", "ä".repeat(500)))));
        let l = sanitize(list);
        assert_eq!(l.len(), MAX_PRESETS);
        assert_eq!((l[0].name.as_str(), l[1].name.as_str()), ("a", "b"));
        assert!(l.iter().all(|p| p.job.cols == 10 && p.paper_mm.is_none() && p.job.export_dir.is_empty() && p.name.chars().count() <= MAX_NAME));
    }
}
