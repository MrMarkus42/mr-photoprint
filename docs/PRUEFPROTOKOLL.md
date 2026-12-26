# Prüfprotokoll

## 1.2.0 (26.12.2026)

Prüflauf: https://github.com/MrMarkus42/mr-photoprint/actions/runs/51932883412. Der Release-Ablauf
wiederholt alle Prüfungen für das Tag, außer dem Test von Hand.

| Prüfung | Womit | Ergebnis |
|---|---|---|
| Tests, auch mit kaputten und manipulierten Dateien | `cargo test` (GitHub, Windows und macOS auf Apple-Chip) | bestanden (118 und 125 Tests) |
| Programmstart auf Windows und Mac | Bildschirmfotos, auch mit Beispielfotos, Aufdruck und Farbkorrektur | in Ordnung |
| Randloser Druck auf dem Mac | simulierter Drucker (`tools/test-fake-printer.sh`) | Seite angekommen |
| Test von Hand | Testversion (Stand vor der letzten kleinen Änderung am Rollbalken) | bestanden |
| Codeanalyse | CodeQL (Rust, Actions), clippy | keine Funde |
| Schwachstellen, Lizenzen, Quellen | cargo-deny (RustSec), GitHub-Meldungen | keine offenen Meldungen |
| Alter neuer Bibliotheken (mindestens 14 Tage) | `tools/check-crate-age.sh` | eingehalten, keine neue Bibliothek |
| Geheimnisse in der ganzen Historie | gitleaks | keine gefunden |

Neue Eingaben von außen: Aufnahmedatum in den Fotos, eigene Vorlagen in der Einstellungsdatei und der
Text für den Aufdruck. Alle drei werden begrenzt und mit kaputten Werten getestet.

Bei der Durchsicht der Bildschirmfotos behoben: Sehr kleiner Text ging in der Vorschau in seinem
Schatten unter, und in niedrigen Fenstern war nicht zu sehen, dass es weiter unten mehr Optionen gibt.

Offene Punkte:
- Kleine Updates der Bibliotheken (unter anderem zune-jpeg und zlib-rs) sind verfügbar und
  zurückgestellt, damit der getestete Stand veröffentlicht wird. Zu keiner verwendeten Version liegt
  eine Schwachstellenmeldung vor. Sie sind für die nächste Version vorgesehen.
- Das automatische Update auf dem Mac läuft mit dieser Version zum ersten Mal in der Praxis.
- Die offenen Punkte von 1.0.2 und 1.1.0 gelten sonst weiter.

## 1.1.0 (25.12.2026)

Prüflauf: https://github.com/MrMarkus42/mr-photoprint/actions/runs/51781310316. Der Release-Ablauf
wiederholt alle Prüfungen für das Tag, außer dem Test von Hand.

| Prüfung | Womit | Ergebnis |
|---|---|---|
| Tests, auch mit kaputten und manipulierten Dateien | `cargo test` (GitHub, Windows und macOS auf Apple-Chip) | bestanden |
| Programmstart auf dem Mac | Bildschirmfoto des Fensters | in Ordnung |
| Randloser Druck auf dem Mac | simulierter Drucker (`tools/test-fake-printer.sh`) | Seite angekommen |
| Test von Hand | DMG auf einem Mac mit M3 | bestanden |
| Codeanalyse | CodeQL (Rust, Actions), clippy | keine Funde |
| Schwachstellen, Lizenzen, Quellen | cargo-deny (RustSec), GitHub-Meldungen | keine offenen Meldungen |
| Alter neuer Bibliotheken (mindestens 14 Tage) | `tools/check-crate-age.sh` | eingehalten |
| Geheimnisse in der ganzen Historie | gitleaks | keine gefunden |

Verfügbare Updates der Bibliotheken wurden angesehen und zurückgestellt: egui 0.38, wgpu 31 und
windows 0.101 sind größere Umstellungen, minisign-verify 0.3.2 ergänzt nur ein weiteres
Signaturverfahren. Keine davon behebt eine gemeldete Schwachstelle.

Offene Punkte:
- Das Mac-Programm ist nicht bei Apple beglaubigt: Beim ersten Start ist eine Freigabe in den
  Systemeinstellungen nötig.
- Das automatische Update auf dem Mac ist nur durch Tests geprüft. In der Praxis geht das erst mit
  der nächsten Version.
- Die offenen Punkte von 1.0.2 gelten weiter.

Nach der Veröffentlichung am 26.12.2026 geprüft: Prüfsummen aller Dateien stimmen, alle vier
Signaturen sind mit dem Schlüssel im Programm gültig, `latest` zeigt auf v1.1.0.

## 1.0.2 (25.12.2026)

Prüflauf: https://github.com/MrMarkus42/mr-photoprint/actions/runs/51753551682. Der Release-Ablauf
wiederholt alle Prüfungen für das Tag.

| Prüfung | Womit | Ergebnis |
|---|---|---|
| Tests, auch mit kaputten und manipulierten Dateien | `cargo test` (GitHub, Windows) | bestanden (87 Tests) |
| Codeanalyse | CodeQL (Rust, Actions), clippy | keine Funde. Ein Hinweis auf eine Testausgabe wurde behoben |
| Schwachstellen, Lizenzen, Quellen | cargo-deny (RustSec) | keine offenen Meldungen |
| Alter neuer Bibliotheken (mindestens 14 Tage) | `tools/check-crate-age.sh` | eingehalten |
| Geheimnisse in der ganzen Historie | gitleaks | keine gefunden |

Bewertung der Meldungen zu den Bibliotheken von 1.0.1 (Abgleich mit OSV am 25.12.2026):

| Meldung | Paket | Bewertung | Korrektur |
|---|---|---|---|
| RUSTSEC-2026-0650, 0649, 0659 | serde_json 1.0.154 | nicht erreichbar: das Programm liest nur in feste Strukturen, nie `Value`, `RawValue` oder Tabellen mit `bool`-Schlüssel | 1.0.157 |
| RUSTSEC-2026-0592 | url 2.5.8 | nicht erreichbar: nur eigene, feste Links | 2.5.9 |
| RUSTSEC-2026-0620 | curve25519-dalek 4.1.3 | nur in Tests, nicht im Programm | 5.1.0 |
| RUSTSEC-2026-0370, 0371, 0372 | zvariant, zbus_names | nur unter Linux verwendet, nicht im ausgelieferten Programm | keine nötig |

Von den Herausgebern zurückgezogene Versionen (gefunden von cargo-deny): serde 1.0.229 und
pin-project-lite 0.2.17. Geprüft: gleicher Herausgeber, gleicher Stand wie im öffentlichen Quellcode,
ersetzt wegen kleiner Fehler. Aktualisiert auf serde 1.0.230 und pin-project-lite 0.2.19.

Dazu wgpu 30.0.2: behebt einen Zugriff auf freigegebenen Speicher beim Ausfall der Grafikkarte.

Offene Punkte:
- Das Programm ist nicht mit einem Herausgeber-Zertifikat signiert (SmartScreen-Hinweis).
- Fotos werden im Programm selbst dekodiert, nicht in einem eigenen Prozess mit weniger Rechten.

Nach der Veröffentlichung am 25.12.2026 geprüft: Prüfsummen aller Dateien stimmen, beide Signaturen
sind mit dem Schlüssel im Programm gültig, `latest` zeigt auf v1.0.2.
