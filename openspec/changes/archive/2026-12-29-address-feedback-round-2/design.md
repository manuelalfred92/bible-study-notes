# Design

## 1. Bibel-Suche (#23)

`search_core` in `src-tauri/src/bible.rs` bleibt zweistufig (Referenz zuerst,
dann gefaltetes Stichwort). Härtung:

- Alle String-Slices auf Byte-Grenzen aus dem Parser absichern; bei
  ungültigen Spänen Referenz-Zweig verlassen und Stichwort-Suche nutzen.
- `fold_with_map` / `build_snippet`: keine Annahme, dass `map` für jedes
  gefaltete Zeichen existiert; `orig_start`/`orig_end` mit `saturating_sub`
  und `min(text_chars.len())` clamping, `map.get()` statt Indexzugriff.
- `LIKE` bleibt auf `text_fold` mit `escape_like`, ergänzt um einen
  Obergrenzen-Check der Query-Länge (z. B. 200 Zeichen) und ein
  weniger striktes Fallback-Matching (Wort-/Teilwort-Treffer auf die
  gefalteteoriginalen Form), damit Umlaute, ß/ss und Diakritika zuverlässig
  gefunden werden.
- Frontend: `bible_search`-Fehler werden als Meldung angezeigt, nie als
  unbehandelter Promise-Rejection / Absturz.

## 2. Export einzelner Notizen (#18)

Bestehender Markdown-Einzelnote-Export (`NoteEditorPane` Download-Button →
`startMarkdownExport(id)` → `backup::markdown_export_core` mit `note_id`,
Desktop-only, Zielverzeichnis ohne Dateinamen-Dialog) wird erweitert statt
ersetzt: `doc_to_markdown` und `front_matter` aus `backup.rs` werden
wiederverwendet.

Neues Rust-Modul `src-tauri/src/export.rs` mit `export_note(id, format)` →
Dateiinhalt als `Vec<u8>` plus Dateiendung. Der Tauri-Befehl liefert den
Inhalt an das Frontend, das `save`-Dialog (`tauri-plugin-dialog`) und
`fs.writeFile` nutzt (funktioniert auch über die Android-URI-Brücke). Der
Download-Button erhält eine klare Beschriftung und eine Formatwahl.

- **txt:** Fließtext aus `body_json`, Absätze getrennt, Bibelstellen als
  Klartext.
- **md:** Überschriften `#`, Zitate `>`, Listen `-`/`1.`, fett/kursiv/link.
- **doc:** Word-kompatibles HTML-Dokument mit `.doc`-Endung (offline,
  ohne OLE2-Abhängigkeit).
- **rtf:** RTF 1.0 (`ansicpg1252`), Unicode-Escapes `\uN?` für alle
  Nicht-ASCII-Zeichen, `\par` für Absätze, Fett/Kursiv/Unterstrichen.
- **pdf:** eigener minimaler PDF-1.4-Schreiber mit eingebauter Type-1-Schrift
  `Helvetica` / `Helvetica-Bold` (WinAnsiEncoding), Seitenumbruch bei
  A4 mit 2-cm-Rand, escaped Klammern/Backslashes, keine externen Crates.
  Der Fließtext wird mit Umbruch nach Zeichenbreite (Näherung) auf Seiten
  verteilt.

Export zugänglich aus der Notizliste (Kontext-/Aktionsmenü) und aus dem
Editor („Notiz exportieren …“), mit Format-Auswahl.

## 3. Import (#15, #16, #17, #22)

- **#16:** `PasteNoteDialog` bekommt dieselbe Kategorie-/Tag-Auswahl wie
  `GenericImportDialog` (`createPastedNote(text, category)`).
- **#15:** Dateifilter der „Eigene EPUB-Datei“ um `.rtf` erweitern;
  `src-tauri/src/epub.rs` erhält einen RTF-Parser (Steuerwörter,
  `\'xx`-Hex-Escapes, `\uN?` Unicode, Gruppen/Formatierung →
  Absätze/Zeichen). Vorschau und Commit nutzen denselben
  `GenericDocument`-Pfad wie EPUB.
- **#17:** Vor dem Dialog `detect_import_kind(path)` in Rust: erkennt MWB
  an der EPUB-Struktur (OPF Spine/Manifest + typische Wochen-/MWB-Marker,
  nicht am Dateinamen). Bei MWB → `MwbImportDialog`, sonst →
  `GenericImportDialog`. Beide Dialoge erhalten die Option
  „Als eine gesamte Notiz hinzufügen“ (MWB: alle ausgewählten Wochen in
  *einer* Notiz statt einer Notiz pro Woche; generisch: alle ausgewählten
  Dokumente in *einer* Notiz).
- **#22:** `ImportArea` (Status „Noch nicht importiert“) und
  `BibleArea`/`ReadingSurface` bei leerer Bibel zeigen die Links
  `https://www.jw.org/de/bibliothek/bibel/` und
  `https://www.jw.org/de/bibliothek/jw-arbeitsheft/` plus den Hinweis,
  die EPUB-Datei herunterzuladen und zu importieren; Öffnen über
  `plugin-opener` im Systembrowser.

## 4. Editor, Lesefläche, Mobil (#14, #19, #20, #21, #24)

- **#24:** In `RichTextEditor.svelte` `keymap` um `Mod-z`, `Mod-Shift-z`,
  `Mod-y` ergänzen (ProseMirror `undo`/`redo` über `withoutAutoScroll`),
  nur bei `platformKind === "desktop"`.
- **#19:** In `BibleArea.svelte` wird „In Notiz einfügen“ zu
  „Neue Notiz erstellen“; der vorhandene `insertQuote`-Pfad von
  `ReadingSurface` wird erweitert: neue Notiz mit Bibelstellen-Referenz
  und dem markierten Vers-Text als Zitat-Block, direkt in den Editor
  springen (bestehende `noteEditor`-Brücke).
- **#14:** `ReadingSurface` Popup-Modus erhält einen Drag-Griff an der
  Unterkante (oder Ecke) zur Größenänderung, nur auf Desktop
  (`platformKind === "desktop"`), mit Min/Max-Clamping und Persistenz;
  Mobile bleibt unverändert.
- **#21:** Beim Öffnen des Bibelstellen-Popups / `ReferencePicker` auf
  Mobile (`compact` / `platformKind !== "desktop"`) `document.activeElement`
  blurren; Android-IME über bestehende Brücke schließen, falls nötig.
- **#20:** Mobile-first-Prüfung gegen `docs/mockups/phone-*.html`:
  Navigation, Liste, Editor, Bibel-Picker, Lesefläche, Einstellungen;
  Touch-Ziele ≥ 44 px, Insets aus der laufenden Android-Arbeit
  (`add-android-build` Task 7) und Back-Kette `androidBack.svelte.ts`
  berücksichtigen.

## 5. App-weite Schriftgröße (#25)

Der vorhandene Slider „Schriftgröße“ (14–28 px, `appearance.fontSize`)
steuert künftig die gesamte App-Oberfläche, nicht nur Notiz- und
Bibeltext:

- `applyTheme()` schreibt zusätzlich zum `--content-font-size`-Token den
  Root-Token `--font-size: ${fontSize}px` auf `documentElement`;
  `app.css` setzt `:root { font-size: var(--font-size) }`.
- Alle `font-size: Npx`-Deklarationen der Komponenten-Styles werden
  mechanisch auf `rem` umgestellt (`N/16`), sodass die gesamte
  Oberfläche proportional mit der Root-Größe skaliert. Werte, die
  bereits `var()`/`calc()`/`max()` nutzen (u. a. `--content-font-size`
  in `editor.css`, `BibleArea`, `ReadingSurface`), bleiben unverändert;
  Inline-Schriftgrößen der Redaktions-Markierungen (JS) bleiben px,
  weil sie content-bezogen sind.
- **Mobile-Buttons:** Festen Höhen texttragender Steuerelemente
  (`height: Npx` bei Buttons, Segmenten, Chips, Tabs, Selects,
  Navigations-Einträgen) werden auf `min-height: Npx` umgestellt, damit
  sie bei großer Schriftgröße (28 px → 1,75-fache Textgröße) mitwachsen
  statt Text abzuschneiden; Touch-Ziele bleiben dadurch ≥ 44 px auf
  Mobile und verkleinern sich niemals.
- Beschreibungen („Gilt für Notizen und Bibeltext.“) in
  `AppearanceSection` und `settingsCatalog` auf „gesamte App“ anpassen.
- Verify: Vitest prüft, dass `setFontSize` Root- und Content-Token
  aktualisiert und `html`/`:root` die Größe übernimmt; bestehende
  Appearance-Tests bleiben grün; manuelle Prüfung der Extremwerte
  14 px und 28 px auf Phone-Breite.

## 6. Prüfstrategie

Jeder Block endet mit automatischen Prüfungen: `npx vitest run`,
`cargo test`, `npm run check`, `npm run check:content`,
`npm run check:version`. Gerätespezifische Punkte (#14, #20, #21,
Android-URI-Brücke) erhalten zusätzlich manuelle Abnahme auf Pixel 4a /
Tablet und Desktop.
