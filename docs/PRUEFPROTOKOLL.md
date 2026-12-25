# Prüfprotokoll

## 1.0.2 (in Vorbereitung)

| Prüfung | Womit | Ergebnis |
|---|---|---|
| Tests, auch mit kaputten und manipulierten Dateien | `cargo test` (GitHub, Windows) | siehe CI-Lauf des Release-Tags |
| Codeanalyse | CodeQL (Rust, Actions), clippy | siehe CI-Lauf |
| Schwachstellen, Lizenzen, Quellen | cargo-deny (RustSec) | siehe CI-Lauf |
| Alter neuer Bibliotheken (mindestens 14 Tage) | `tools/check-crate-age.sh` | siehe CI-Lauf |
| Geheimnisse in der ganzen Historie | gitleaks | siehe CI-Lauf |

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
