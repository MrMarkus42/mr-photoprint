# Changelog

All notable changes. Format: [Keep a Changelog](https://keepachangelog.com), versions:
[SemVer](https://semver.org).

## [1.2.0] (in preparation)

### English
- New: improve pictures, automatically or with sliders for brightness, contrast and saturation, for all
  photos or single ones. The photo files stay untouched.
- New: date taken, file name or your own text in a corner of the photo.
- New: own presets. Save all settings under a name, rename, replace, delete.
- New: undo and redo for settings, removed photos and moved crops (Ctrl+Z, Ctrl+Y).

### Deutsch
- Neu: Bild verbessern, automatisch oder mit Reglern für Helligkeit, Kontrast und Sättigung, für alle
  Fotos oder einzelne. Die Fotodateien bleiben unverändert.
- Neu: Aufnahmedatum, Dateiname oder eigener Text in einer Ecke des Fotos.
- Neu: eigene Vorlagen. Alle Einstellungen unter einem Namen speichern, umbenennen, ersetzen, löschen.
- Neu: Rückgängig und Wiederholen für Einstellungen, entfernte Fotos und verschobene Ausschnitte
  (Strg+Z, Strg+Y).

## [1.1.0] (2026-12-25)

### English
- New: Mr. PhotoPrint for Macs with Apple silicon (macOS 12 or newer), with borderless printing, paper
  types, HEIC and signed updates.
- True colours: the colour profile of a photo is used (iPhone photos: Display P3). Until now such
  photos could print duller than they are.
- Exported JPEG files carry their resolution and colour space, so photo services print them in the
  right size.

### Deutsch
- Neu: Mr. PhotoPrint für Macs mit Apple-Chip (macOS 12 oder neuer), mit Randlos-Druck, Papierarten,
  HEIC und signierten Updates.
- Echte Farben: Das Farbprofil eines Fotos wird beachtet (iPhone-Fotos: Display P3). Bisher konnten
  solche Fotos blasser drucken, als sie sind.
- Exportierte JPEG-Dateien enthalten Auflösung und Farbraum, damit Fotodienste sie in der richtigen Größe
  drucken.

## [1.0.2] (2026-12-25)

### English
- No more blank sheets: a sheet whose photos can no longer be read is left out and reported.
- "Printed" now means Windows has accepted the page. If a job is stopped or fails, photos whose
  document was cancelled are no longer counted as printed.
- Photos that failed can be tried again (right-click), error messages can be copied.
- Saving as JPEG never overwrites earlier files, it adds a number instead.
- Updates find copies installed for all users in a folder of your own choice.
- The log file no longer contains the name of your home folder.
- Updated libraries (serde_json, url, wgpu). None of the known problems could be reached in 1.0.1.
- Every build is now checked for vulnerabilities, secrets and suspicious code; each release comes
  with a parts list (SBOM).

### Deutsch
- Keine leeren Blätter mehr: Ein Blatt, dessen Fotos nicht mehr lesbar sind, wird ausgelassen und
  gemeldet.
- „Gedruckt“ heißt jetzt, dass Windows die Seite angenommen hat. Wird ein Auftrag gestoppt oder
  schlägt er fehl, zählen Fotos aus dem verworfenen Auftrag nicht mehr als gedruckt.
- Fehlgeschlagene Fotos lassen sich erneut versuchen (Rechtsklick), Fehlermeldungen kopieren.
- Das Speichern als JPEG überschreibt nie frühere Dateien, sondern hängt eine Nummer an.
- Updates erkennen auch Installationen für alle Benutzer in einem selbst gewählten Ordner.
- Die Protokolldatei enthält den Namen des Benutzerordners nicht mehr.
- Bibliotheken aktualisiert (serde_json, url, wgpu). Keins der bekannten Probleme war in 1.0.1
  erreichbar.
- Jeder Build wird jetzt auf Schwachstellen, Geheimnisse und verdächtigen Code geprüft, jede
  Version bringt eine Stückliste (SBOM) mit.

## [1.0.1] – 2026-11-12

### English
- The sheet preview is always shown – also right after the start and on small windows (before it
  only appeared after resizing the window). The print-setup controls scroll instead.
- Settings: labels above full-width fields, so nothing overlaps the preview any more; Program,
  Help and About use the whole width; the heading names the open page.
- Update settings are always visible (greyed out in builds without an update key).

### Deutsch
- Die Blatt-Vorschau ist immer zu sehen – auch direkt nach dem Start und in kleinen Fenstern (bisher
  erst nach einer Größenänderung des Fensters). Die Einstellungen im Druck-Setup scrollen stattdessen.
- Einstellungen: Beschriftung über Feldern in voller Breite, nichts überlappt mehr die Vorschau;
  Programm, Hilfe und Über nutzen die ganze Breite; die Überschrift nennt die geöffnete Seite.
- Update-Einstellungen sind immer sichtbar (ausgegraut in Versionen ohne Update-Schlüssel).

## [1.0.0] – 2026-11-12

First public release. / Erste öffentliche Version.

### English
- Print many photos at once, each fitted to the paper: Fill, Fit, Shrink, Actual size, Zoom.
- Presets: 10×15 and 13×18 borderless, A4 whole photo, 4 on A4, contact sheet.
- Several photos per sheet with gaps, frames and cut marks; own settings per photo.
- Live preview of every sheet; drag to move the crop. "Blurry?" warning below 150 dpi.
- Paper type (from the printer driver, e.g. glossy photo paper) per job or per photo; the
  driver's own settings (gear icon) are remembered per printer.
- Real borderless printing: uses the driver's borderless paper source or size automatically,
  with 1 mm bleed, and warns if the printer still keeps an edge.
- Save sheets as JPEG files instead of printing.
- JPEG, PNG, TIFF, WebP, BMP, GIF and more; HEIC/HEIF, AVIF, JPEG XL and camera RAW via Windows.
- Hardened against hostile files (content-based format detection, size limits, crash-safe decoders).
- German and English user interface, built-in help (F1), dark and light theme.
- Signed automatic updates from GitHub (optional, with your consent); installer with per-user
  (no admin rights) or all-users installation; portable ZIP.

### Deutsch
- Viele Fotos auf einmal drucken, jedes passend zum Papier: Füllen, Anpassen, Verkleinern,
  Original, Zoom.
- Vorlagen: 10×15 und 13×18 randlos, A4 ganzes Foto, 4 auf A4, Kontaktbogen.
- Mehrere Fotos pro Blatt mit Abstand, Rahmen und Schnittmarken; eigene Einstellungen pro Foto.
- Live-Vorschau jedes Blatts; Bildausschnitt mit der Maus verschieben. Warnung „unscharf?“ unter
  150 dpi.
- Papierart (aus dem Druckertreiber, z. B. Glossy-Fotopapier) für alle oder einzelne Fotos; die
  Treiber-Einstellungen (Zahnrad) werden pro Drucker gemerkt.
- Echter Randlos-Druck: nutzt automatisch die randlose Papierquelle bzw. -größe des Treibers, mit
  1 mm Überstand, und warnt, wenn der Drucker trotzdem einen Rand lässt.
- Blätter als JPEG-Dateien speichern statt drucken.
- JPEG, PNG, TIFF, WebP, BMP, GIF u. v. m.; HEIC/HEIF, AVIF, JPEG XL und Kamera-RAW über Windows.
- Geschützt gegen manipulierte Dateien (Formaterkennung am Inhalt, Größengrenzen, absturzsichere
  Decoder).
- Oberfläche auf Deutsch und Englisch, eingebaute Hilfe (F1), dunkles und helles Design.
- Signierte automatische Updates von GitHub (optional, nur mit Ihrer Zustimmung); Installer für
  „nur mich“ (ohne Administratorrechte) oder „alle Benutzer“; portable ZIP-Version.

[1.0.2]: https://github.com/MrMarkus42/mr-photoprint/releases/tag/v1.0.2
[1.0.1]: https://github.com/MrMarkus42/mr-photoprint/releases/tag/v1.0.1
[1.0.0]: https://github.com/MrMarkus42/mr-photoprint/releases/tag/v1.0.0
