# Arbeitsregeln für dieses Projekt

- **Zweck:** viele Fotos auf einmal passend aufs Papier drucken (Windows, macOS in Vorbereitung).
- **Basisprojekt:** keins, eigener Code.
- **Verteilung:** GitHub Releases, mit minisign signiert.
- **Pflichtdateien:** `README.md`; Entscheidungen und Änderungen in `CHANGELOG.md`;
  Sicherheitskonzept in `SECURITY.md`; Prüfprotokoll je Release in `docs/PRUEFPROTOKOLL.md`.
- **Prüfungen:** `.github/workflows/ci.yml` (Tests, Codeanalyse, Schwachstellen, Lizenzen,
  14-Tage-Regel, Secret-Scan, SBOM). Der Release-Ablauf startet nur, wenn alle grün sind.
- **Einmal je Klon:** `git config core.hooksPath .githooks` (hält Geheimnisse aus Commits heraus).
- **Tests wirken nie nach außen:** Drucken, Netzwerk und Programmstarts laufen über
  `src/outside.rs`, in Tests ist das abgeschaltet.
- **Texte** auf dem Bildschirm immer zweisprachig: `t("Deutsch", "English")`.
- Signieren und veröffentlichen geschieht nur von Hand, siehe `docs/RELEASING.md`.
