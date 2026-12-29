# Tasks

## 1. Editor-Tastenkombinationen (#24)

- [x] 1.1 `RichTextEditor.svelte`: `Mod-z`, `Mod-Shift-z`, `Mod-y` auf Desktop an `undo`/`redo` binden; verify: Vitest simuliert Tastenkürzel, Undo/Redo-Status und Toolbar bleiben synchron, Mobile unverändert

## 2. Kategorie beim Text-Einfügen (#16)

- [x] 2.1 `PasteNoteDialog` mit Kategorie-/Tag-Auswahl und Übergabe an `createPastedNote`; verify: Vitest wählt Kategorie, erzeugte Notiz trägt sie, Dialog zurückgesetzt

## 3. Hinweise bei leerem Import (#22)

- [x] 3.1 `ImportArea` + `ImportSettings` + `BibleArea`/`ReadingSurface`: jw.org-Links (NWT, Arbeitsheft) + Hinweis „EPUB herunterladen und importieren“ bei fehlender Bibel bzw. fehlendem Arbeitsheft; verify: Vitest prüft Links und Sichtbarkeit je Status, `plugin-opener` wird verwendet

## 4. Mobile Tastatur (#21)

- [x] 4.1 Bibelstellen-Popup / `ReferencePicker` blurrt auf Mobile das aktive Eingabefeld beim Öffnen; verify: Vitest mit fokussiertem Textfeld + Mobile-Flag prüft `blur()`, Desktop blurrt nicht

## 5. Resizebares Desktop-Popup (#14)

- [x] 5.1 `ReadingSurface` im Popup-Modus mit Größengriff nur bei `platform_kind() === "desktop"` (alle Desktop-Plattformen), Min/Max-Clamping und Persistenz; verify: Vitest zieht Griff, prüft Grenzen und Persistenz, Mobile ohne Griff

## 6. „Neue Notiz erstellen“ mit Bibeltext-Zitat (#19)

- [x] 6.1 `BibleArea`-Schaltfläche umbenennen, neue Notiz mit Referenz + markiertem Bibeltext als Zitat anlegen und direkt öffnen; verify: Vitest prüft Label, erzeugte Notiz mit Zitat und Navigation zum Editor

## 7. Bibel-Suche stabilisieren (#23)

- [x] 7.1 Rust-Regressionstests in `bible.rs` für Referenz- und Stichwortsuche (Umlaute, ß/ss, Diakritika, Sonderzeichen, lange Query, leere DB); verify: `cargo test` grün
- [x] 7.2 `search_core`, `fold_with_map`, `build_snippet` gegen Panics härten und Trefferzuverlässigkeit verbessern; Frontend zeigt Suchfehler als Meldung statt Absturz; verify: Rust- + Vitest-Tests, manuelle Suche mit Referenzen und Stichwörtern

## 8. RTF-Import (#15)

- [x] 8.1 RTF-Parser in `epub.rs` + Dateifilter `.rtf` in `importFlow`/`GenericImportDialog`; verify: Rust-Test mit synthetischem RTF (Umlaute, `\uN?`, Fett, Absätze) liefert strukturiertes Dokument, Vitest prüft Dateifilter

## 9. MWB-Erkennung und Gesamtnotiz (#17)

- [x] 9.1 `detect_import_kind` in Rust prüft EPUB-Struktur auf MWB vor dem Dialog; `importFlow` öffnet den passenden Dialog; verify: Rust-Tests für MWB- und normale EPUB, Vitest für Dialog-Wahl
- [x] 9.2 Option „Als eine gesamte Notiz hinzufügen“ in `MwbImportDialog` und `GenericImportDialog` (mit Command/Service für eine einzelne Notiz); verify: Rust- + Vitest-Tests für beide Fälle, Auswahl und Tag/Kategorie bleiben wirksam

## 10. Einzelnote-Export (#18)

- [x] 10.1 `export.rs` mit `txt`, `md`, `doc`, `rtf`, `pdf` + Tauri-Befehl; verify: Rust-Tests prüfen Header/Inhalt/Umlaute/Mehrseitigkeit/PDF-Struktur für jedes Format
- [x] 10.2 UI: bestehenden Download-Button in `NoteEditorPane` zu „Notiz exportieren …“ mit Formatauswahl (txt/md/doc/rtf/pdf) und `save`-Dialog ausbauen (Desktop + Android über URI-Brücke), Markdown-Pfad aus `backup.rs` wiederverwenden; verify: Vitest prüft Formatwahl, Dateiname und Android-Sichtbarkeit, `check:content` grün

## 11. Mobil-Design (#20)

- [x] 11.1 Mobile-first-Durchgang gegen `docs/mockups/phone-*.html` (AppShell, BottomNav, Liste, Editor, Bibel-Picker, Lesefläche, Einstellungen), Touch-Ziele ≥ 44 px, Insets + Back-Kette; verify: Vitest + svelte-check grün, Gerätecheck Pixel 4a + Tablet

## 12. App-weite Schriftgröße (#25)

- [x] 12.1 `theme.svelte.ts` setzt Root-Token `--font-size` aus `appearance.fontSize`; `app.css` verbindet `:root { font-size: var(--font-size) }`; alle `font-size: Npx` in Komponenten-Styles auf `rem` umstellen; Beschreibungen in `AppearanceSection`/`settingsCatalog` anpassen; verify: Vitest prüft Token + Root-Größe, bestehende Appearance-Tests grün
- [x] 12.2 Festen Höhen texttragender Steuerelemente (Buttons, Segmente, Chips, Tabs, Selects, Navigation) auf `min-height` umstellen, damit sie bei 28 px mitwachsen; Touch-Ziele ≥ 44 px; verify: Vitest + manuelle Prüfung der Extremwerte 14/28 px auf Phone-Breite

## 13. Abschluss

- [x] 13.1 Gesamtsuite `npx vitest run`, `cargo test`, `npm run check`, `npm run check:content`, `npm run check:version` grün; Desktop- und Android-Debug-Build erfolgreich
- [x] 13.2 Manuelle Abnahme und Schließen der GitHub-Issues #14–#25
