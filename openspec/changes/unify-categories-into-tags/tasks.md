# Tasks

> Hinweis: Diese Änderung wird erst nach dem Archivieren von
> `build-linux-notes-app` und `address-user-feedback` angewendet
> (Archivierungsreihenfolge, siehe Proposal). UI-Bezeichnung durchgehend
> „Kategorien", technische Namen (`tags`/`note_tags`, `tag`-Identifikatoren,
> Test-IDs) bleiben unverändert.

## 1. Datenbank und Domäne (Rust)

- [x] 1.1 `db.rs`: `SCHEMA_VERSION` auf 4 anheben; Migration v4 in einer Transaktion: Seed-Kategorien `Allgemein`/`Arbeitsheft`/`Kongress` per Get-or-Create über `name_fold` anlegen, `note_tags` aus `notes.category` backfillen (`INSERT OR IGNORE`), Index `idx_notes_category` löschen, `category`-Spalte droppen; frische Installationen erhalten die Seed-Kategorien bei der Initialisierung; verify: `cargo test` — v3-Altbestand migriert (Kategorien als Tags vorhanden, Spalte entfernt), erneutes Öffnen idempotent, frische DB mit Seed-Kategorien
- [x] 1.2 `model.rs` + `notes.rs`: `Category`-Enum und alle `category`-Felder entfernen; `list_notes(tag: Option<String>, query)`; `notes_category_counts` entfernen; bestehende Tests an `tags` anpassen; verify: `cargo test`
- [x] 1.3 `lib.rs`: `notes_category_counts` aus der Command-Registrierung entfernen; verify: `cargo test`

## 2. Import, Backup, Export (Rust)

- [x] 2.1 `epub.rs` + `tags.rs`: MWB-Import weist die erzeugten Notizen die Kategorie `Arbeitsheft` zu (Get-or-Create über `name_fold` als Helper in `tags.rs`); hartcodiertes `Category::Arbeitsheft` entfernen; verify: `cargo test` — Zuordnung wird gesetzt, auch wenn das Tag zuvor gelöscht wurde
- [x] 2.2 `backup.rs`: Export schreibt Kategorie-Liste je Notiz + Top-Liste `tags`, kein `category`-Feld, Manifest `schemaVersion: 4`; Import akzeptiert `schemaVersion <= SCHEMA_VERSION` und lehnt neuere ab; Legacy-Notizen mit `category`-Feld werden beim Restore per Get-or-Create zugeordnet; verify: `cargo test` — Round-Trip, Legacy-Import, neuere Version abgelehnt
- [x] 2.3 `backup.rs` Markdown-Export: Frontmatter `tags: [...]` (immer vorhanden, leere Liste ohne Kategorien) statt `category: ...`; verify: `cargo test`

## 3. Frontend-API und State

- [x] 3.1 `src/lib/api.ts`: `Category`-Typ, `category`-Felder, `notesCategoryCounts`/`categoryCounts` aus dem `Backend`-Interface entfernen; `NotesListParams` = `{ query, tag }`; Tauri- und In-Memory-Backend anpassen; verify: `npx svelte-check`
- [x] 3.2 `src/lib/state.svelte.ts`: `activeCategory`, `categoryCounts`, `setActiveCategory` entfernen; `createNote` ohne Kategorie; Tag-Filter zum einzigen Hauptfilter machen; Tests anpassen; verify: `npx vitest run`

## 4. UI: ein Filter, Editor, Verwaltung (Bezeichnung „Kategorien")

- [x] 4.1 `NoteListPane.svelte`: `.cat-filter`/`cat-chips`/`indexOfCategory` entfernen; `.tag-filter` an dessen Platz (Testid `tag-filter` bleibt); Trigger „Alle Kategorien", `aria-label` „Nach Kategorie filtern", Listbox-Beschriftung „Kategorien", Eintrag „Kategorien verwalten …", Icon-Button „Kategorien verwalten"; Leerzustand-Texte anpassen; verify: UI-Test (filtert, Zähler, Tastaturnavigation)
- [x] 4.2 `NoteEditorPane.svelte`: Kategorie-Pill im Brotkrümel und `editor-category`-Auswahl entfernen; Tag-Zeile bleibt (`editor-tags`), Hinweis „Noch keine Kategorien", `aria-label` „Kategorien verwalten"; Karten-Chips zeigen den Kategorienamen ohne `#`-Präfix; verify: UI-Test
- [x] 4.3 `TagManagerDialog.svelte`: Titel „Kategorien verwalten"; alle Meldungen umstellen (Anlegen/Umbenennen/Löschen/Fehler, Löschbestätigung „Kategorie „X" löschen? … verlieren diese Kategorie."); verify: UI-Test
- [x] 4.4 `DataSettings.svelte`: „Notizen mit Kategorie löschen" — Titel, Beschreibung, „Kategorie wählen …", Leerzustand („Keine Kategorien vorhanden — lege zuerst eine Kategorie an."), Ergebnis- und Fehlermeldungen, `aria-label`s; verify: UI-Test
- [x] 4.5 Text-Sweep: alle übrigen sichtbaren „Tag(s)"/„Tags"-Texte (Empty-States, Tooltips, Platzhalter, Import-Meldungen) auf „Kategorie(n)" umstellen; `ReadingSurface.svelte` `rs-tags` (Bibel-Referenzen) bleiben; technische Namen und Test-IDs unverändert; verify: grep nach sichtbaren „Tag"-Texten, `npx vitest run`

## 5. Einstellungen, Einfügen, Editor-Fluss

- [x] 5.1 `defaultCategory` entfernen: `settingsCatalog.ts`, `settings.svelte.ts` (Sanitize ignoriert den alten Schlüssel), `EditorSettings.svelte` (Zeile `default-category`); verify: `npx vitest run`
- [x] 5.2 `PasteNoteDialog.svelte`: Kategorie-Auswahl entfernen; `importFlow.svelte.ts` und `noteEditor.svelte.ts`: neue Notizen ohne Kategorie anlegen; verify: UI-Test
- [x] 5.3 Restliche `Category`/`category`-Referenzen in `src/` entfernen (grep-Kontrolle); verify: `npx svelte-check`, `npx vitest run`

## 6. Abschluss

- [x] 6.1 Gesamte Suite: `npx vitest run`, `cargo test`, `npx svelte-check`, `npm run check:content`; Homoglyph-Scan der geänderten sichtbaren Texte; Test-Baselines ändern sich durch die Umstellung (aktuell 385 Frontend / 125 Rust)
- [ ] 6.2 Manuell mit `Examples/mwb_X_202701.epub`: Bestandsdaten prüfen (bisherige Kategorien jetzt als Tags im Einzel-Filter), MWB-Import setzt `Arbeitsheft`, Backup-Export/-Import-Round-Trip, Markdown-Export mit `tags:`-Frontmatter
- [ ] 6.3 Tasks abhaken, Commit mit deutscher Message (`git commit -F`), Push