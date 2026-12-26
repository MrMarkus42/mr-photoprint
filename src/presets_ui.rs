//! The window for presets of one's own: save the current settings, rename, delete.

use crate::app::FotoApp;
use crate::i18n::{t, ts};
use crate::presets::{self, MAX_NAME, MAX_PRESETS};
use crate::theme::{bold, p};
use egui::{RichText, TextEdit, vec2};

#[derive(Default)]
pub struct PresetDialog {
    name: String,
    /// The preset being renamed and its new name.
    rename: Option<(usize, String)>,
    note: String,
    opened: bool,
}

enum Do {
    Save,
    Rename(usize, String),
    Delete(usize),
}

impl FotoApp {
    pub fn presets_window(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.preset_dialog.take() else { return };
        let c = p();
        let mut todo = None;
        let mut close = false;
        let window = egui::Modal::new(egui::Id::unique("own_presets")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(RichText::new(t("Eigene Vorlagen", "Own presets")).font(bold(18.0)));
            ui.add_space(4.0);
            ui.label(RichText::new(t("Alle aktuellen Einstellungen unter einem Namen speichern:", "Save all current settings under a name:")).color(c.dim));
            ui.horizontal(|ui| {
                let field = ui.add(TextEdit::singleline(&mut d.name).char_limit(MAX_NAME).hint_text(t("z. B. Album 10×15 glänzend", "e.g. Album 10×15 glossy")).desired_width(320.0));
                if !d.opened {
                    d.opened = true;
                    field.request_focus();
                }
                let known = presets::position(&self.presets, &d.name).is_some();
                let label = if known { t("Ersetzen", "Replace") } else { t("Speichern", "Save") };
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let ready = !presets::clean_name(&d.name).is_empty();
                if ui.add_enabled(ready, egui::Button::new(label).min_size(vec2(100.0, 30.0))).clicked() || (enter && ready) {
                    todo = Some(Do::Save);
                }
            });
            if !d.note.is_empty() {
                ui.label(RichText::new(&d.note).color(c.accent2));
            }
            if !self.presets.is_empty() {
                ui.separator();
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for (i, pr) in self.presets.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let editing = matches!(&d.rename, Some((k, _)) if *k == i);
                            if let (true, Some((_, name))) = (editing, &mut d.rename) {
                                let field = ui.add(TextEdit::singleline(name).char_limit(MAX_NAME).desired_width(240.0));
                                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if ui.button("OK").clicked() || enter {
                                    todo = Some(Do::Rename(i, name.clone()));
                                }
                            } else {
                                ui.add_sized(vec2(240.0, 30.0), egui::Label::new(&pr.name).truncate());
                                if ui.button(t("Umbenennen", "Rename")).clicked() {
                                    d.rename = Some((i, pr.name.clone()));
                                }
                            }
                            if ui.button(t("Löschen", "Delete")).clicked() {
                                todo = Some(Do::Delete(i));
                            }
                        });
                    }
                });
                let undo = if cfg!(target_os = "macos") {
                    t("Aus Versehen gelöscht? Cmd+Z im Hauptfenster holt die Vorlage zurück.", "Deleted by mistake? Cmd+Z in the main window brings the preset back.")
                } else {
                    t("Aus Versehen gelöscht? Strg+Z im Hauptfenster holt die Vorlage zurück.", "Deleted by mistake? Ctrl+Z in the main window brings the preset back.")
                };
                ui.label(RichText::new(undo).size(12.5).color(c.dim));
            }
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                close = ui.add(egui::Button::new(t("Schließen", "Close")).min_size(vec2(110.0, 32.0))).clicked();
            });
        });
        match todo {
            Some(Do::Save) => {
                let printer = self.job.printer.clone();
                let papers = self.printers.caps(&printer).papers.clone();
                let name = presets::clean_name(&d.name);
                d.note = if presets::store(&mut self.presets, &name, &self.job, &papers) {
                    d.name.clear();
                    ts(format!("„{name}“ ist gespeichert."), format!("\"{name}\" is saved."))
                } else {
                    ts(format!("Mehr als {MAX_PRESETS} Vorlagen sind nicht möglich."), format!("There can't be more than {MAX_PRESETS} presets."))
                };
                d.rename = None;
                self.unsaved = true;
            }
            Some(Do::Rename(i, name)) => {
                if presets::rename(&mut self.presets, i, &name) {
                    d.note.clear();
                    d.rename = None;
                    self.unsaved = true;
                } else {
                    d.note = t("Dieser Name ist leer oder schon vergeben.", "This name is empty or already taken.").into();
                }
            }
            Some(Do::Delete(i)) => {
                let gone = self.presets.remove(i);
                d.note = ts(format!("„{}“ ist gelöscht.", gone.name), format!("\"{}\" is deleted.", gone.name));
                d.rename = None;
                self.unsaved = true;
            }
            None => {}
        }
        if !close && !window.should_close() {
            self.preset_dialog = Some(d);
        }
    }
}
