# Design

## Kontext

Aktueller Stand (Schema v3):

- `notes.category TEXT NOT NULL CHECK (category IN ('Allgemein','Arbeitsheft','Kongress'))`
  plus Index `idx_notes_category` (Schema v1).
- Tags existieren seit v3: `tags(id,name,name_fold,created_at)` + `note_tags`
  mit FK-Kaskade; CRUD, Zuweisung, Filter, Zähler und „Notizen mit Tag löschen"
  sind fertig (`address-user-feedback`, Blöcke 1–3).
- frontend: zwei Filter in `NoteListPane.svelte` (`.cat-filter` mit
  `cat-chips`-Testid, `.tag-filter`), `state.svelte.ts` mit
  `activeCategory`/`categoryCounts`/`activeTagId`, `NoteEditorPane.svelte` mit
  Kategorie-Pill + kompakter Kategorie-Auswahl **und** Tag-Zeile
  (`editor-tags`), `EditorSettings.svelte` mit `defaultCategory`-Auswahl,
  `PasteNoteDialog.svelte` mit Kategorie-Dropdown.
- Backup (`backup.rs`) exportiert bereits Tags (`tags`-Feld je Notiz +
  Top-Liste `tags`), zusätzlich aber auch `category`; Manifest-Version muss exakt
  `SCHEMA_VERSION` sein (`<` wird abgelehnt).
- `epub.rs` hartcodiert `category: Category::Arbeitsheft` beim MWB-Import;
  `model.rs` definitioniert das `Category`-Enum.

## Leitentscheidung: UI nennt es „Kategorien", Technik bleibt „Tags"

Der Nutzer hat nach der Vereinigung entschieden, dass das System in der App
„**Kategorien**" heißen soll, nicht „Tags". Gewählter Umfang: **nur die
Oberfläche**. Konsequenzen:

- Alle sichtbaren Texte — Beschriftungen, Tooltips, Platzhalter, Leerzustände,
  Bestätigungen, Fehlermeldungen — verwenden „Kategorie"/„Kategorien" (z. B.
  Filter-Trigger „Alle Kategorien", Dialog „Kategorien verwalten",
  „Notizen mit Kategorie löschen").
- Technische Namen bleiben unverändert: Datenbank-Tabellen `tags`/`note_tags`,
  Rust-/TypeScript-Identifikatoren (`createTag`, `activeTagId`, `tags`-Felder),
  Tauri-Command-Namen (`notes_set_tags`, `notes_tag_counts`) und Test-IDs
  (`tag-filter`, `editor-tags`, `tag-manager-*`).
- Bewusste Aufteilung: kein DB-Migrationsschritt für Tabellennamen, kein API-
  Umbenennen — nur ein Frontend-Text-Sweep (Task 4.5).
- Noch offene Arbeiten aus `address-user-feedback` (Blöcke 4–9) verwenden bei
  der Implementierung ebenfalls „Kategorien" (z. B. die Auswahl beim allgemeinen
  EPUB-Import, Tasks 6.2/6.3).

## Entscheidungen

### 1. Kategorien werden normale Tags (keine „geschützten" Seed-Tags)

Der Nutzer hat „Alles zu Tags vereinen" gewählt — die Kategorien sollen
**normale** Tags sein. Konsequenzen:

- Seed-Tags sind nicht vor Umbenennen/Löschen geschützt (kein Sonderfall in
  `tags.rs`, keine zusätzlichen Fehlerpfade/Tests).
- Damit der MWB-Import robust bleibt, legt er das Tag `Arbeitsheft` per
  **Get-or-Create** (Suche über `name_fold = "arbeitsheft"`, sonst anlegen) an
  und weist es den erzeugten Notizen zu. Selbstheilung, falls der Nutzer das Tag
  gelöscht hat.
- Migration/backfill legt die drei Seed-Tags ohnehin einmalig an (siehe 2.),
  dadurch sind sie auch auf frischen Installationen sofort im Filter sichtbar.

Verworfene Alternative: Seed-Tags sperren (kein Umbenennen/Löschen). Abgelehnt,
weil (a) „normale Tags" dem Nutzer-Wunsch widerspricht, (b) Sonderfälle in jeder
Rename-/Delete-Pfad wandern und (c) der MWB-Import bei Get-or-Create trotzdem
einen Fallback bräuchte.

### 2. Migration v4 (additiv bis auf den Spalten-Drop)

Reihenfolge in einer Transaktion, gesteuert über `SCHEMA_VERSION = 4`:

1. Seed-Tags `Allgemein`, `Arbeitsheft`, `Kongress` anlegen
   (`name_fold` = `fold_text(name)` → `allgemein`/`arbeitsheft`/`kongress`;
   IDs als UUID, `created_at` = jetzt). Nur anlegen, wenn `name_fold` frei
   (Sollbrüche z. B. durch ein früheres manuelles Demo-Tag sind möglich).
2. Backfill: `INSERT INTO note_tags (note_id, tag_id) SELECT n.id, t.id FROM
   notes n JOIN tags t ON t.name_fold = fold_text(n.category)` — deckt alle
   drei Kategorien ab; `INSERT OR IGNORE` gegen Doppelte.
3. `DROP INDEX IF EXISTS idx_notes_category` (SQLite verweigert
   Spalten-Drops mit Index-Abhängigkeit).
4. `ALTER TABLE notes DROP COLUMN category` (rusqlite bündelt SQLite ≥ 3.35;
   CHECK-Constraint verschwindet mit der Spalte).

Auf frischen Installationen legt die Schema-Initialisierung (Version 4) die
drei Seed-Kategorien ebenfalls an, damit sie sofort im Filter sichtbar sind.

Kein Downgrade-Pfad (vorwärts wie bisher v1→v3). Tests: v3-Altbestand
(Schemamanipulation wie bei v3-Migration), frische DB (Seed-Tags vorhanden),
Wiederöffnen idempotent (Versions-Gate), Backfill behält Mehrfach-Zuordnungen.

### 3. API ohne `Category`

- `model.rs`: `Category`-Enum entfällt. `notes.rs`: `NoteSummary`/`Note`/
  `NoteCreateInput`/`NoteUpdateInput` ohne `category`; `list_notes(tag:
  Option<String>, query)`; `category_counts` entfällt (`tag_counts` existiert
  bereits als `notes_tag_counts`); `lib.rs`-Command-Registrierung für
  `notes_category_counts` entfernen.
- Frontend `api.ts`: `Category`-Typ, `category`-Felder, `notesCategoryCounts`,
  `categoryCounts` aus dem `Backend`-Interface entfernen; `NotesListParams`
  wird `{ query, tag }`. `state.svelte.ts`: `activeCategory`,
  `categoryCounts`, `setActiveCategory` entfernen; `createNote` ohne Kategorie;
  Fallback-Kette (`draft.category ?? ui.activeCategory ?? settings.defaultCategory`)
  entfällt.

### 4. Neue Notizen starten ohne Tags

Die Einstellung `defaultCategory` (settings-Tabelle, Frontend-Sanitize) entfällt
aus `EditorSettings.svelte`, `settings.svelte.ts`, `settingsCatalog.ts` und
`PasteNoteDialog.svelte`. Ein Settings-Migration ist nicht nötig: die
Sanitize-Funktion verwirft unbekannte/leere Werte, der alte Schlüssel bleibt
als tote Zeile in der settings-Tabelle stehen und wird igniniert. Begründung:
„einfacher" war das Ziel — eine Default-Tag-Einstellung würde die Komplexität
teilweise zurückbringen; die Tag-Zeile im Editor ist bereits vorhanden.

### 5. Backup-Kompatibilität

- **Akzeptanz:** `manifest.schema_version > SCHEMA_VERSION` bleibt Ablehnung
  (neuere Formate); `schema_version < SCHEMA_VERSION` wird **nicht mehr**
  abgelehnt, sondern als legacy akzeptiert (Nutzer haben v0.1.0-Backups mit
  Schema v1/v2 und Test-Backups mit v3). Export schreibt
  `schemaVersion: SCHEMA_VERSION` (= 4).
- **Restore-Mapping:** Hat eine Backup-Notiz ein `category`-Feld und nach
  Verarbeitung des `tags`-Felds keine Zuordnung, wird das Tag zum
  Kategorie-Namen per Get-or-Create zugeordnet (analog MWB). Neue Exporte
  schreiben `category` nicht mehr (Feld wird optional mit
  `#[serde(default)]` gelesen, damit beide Richtungen funktionieren).
- **Markdown-Export:** Frontmatter `category: X` → `tags: [a, b]`
  (YAML-Liste; bei leerer Notiz `tags: []`, damit externe Parser einen
  stabilen Schlüssel sehen). Der technische Frontmatter-Schlüssel bleibt
  `tags` (Aufteilung Oberfläche/Technik); gemeint sind damit die Kategorien.

### 6. UI: ein Filter

- `NoteListPane.svelte`: `.cat-filter`-Block (inkl. `cat-chips`-Testid,
  `indexOfCategory`-Tastaturnavigation) entfällt; `.tag-filter` übernimmt die
  Hauptposition unter der Suche und behält die Testid `tag-filter`. Zähler und
  Leerzustand (`notes_tag_counts`) bleiben.
- `NoteEditorPane.svelte`: Kategorie-Pill im Brotkrümel und die kompakte
  Kategorie-Auswahl (`editor-category`) entfallen; die Tag-Zeile (`editor-tags`,
  `toggleTag`, `editor-tag-manage`) bleibt als einzige Zuweisungs-UI.
- `NoteListPane`-Karten zeigen weiterhin die zugeordneten Kategorien (die Chips
  zeigen den Namen ohne `#`-Präfix, das nach Tags aussähe).
- **Text-Sweep (Task 4.5):** alle sichtbaren „Tag"-Texte werden
  „Kategorie"-Texte: Filter-Trigger („Alle Kategorien"), `aria-label`s
  („Nach Kategorie filtern", „Kategorien verwalten"), Listbox-Beschriftung,
  `TagManagerDialog` („Kategorien verwalten" + Fehler-/Löschmeldungen),
  `DataSettings` („Notizen mit Kategorie löschen", „Kategorie wählen …",
  Ergebnis-/Fehlermeldungen), Editor-Hinweis („Noch keine Kategorien"). Die
  reader-eigenen `rs-tags` in `ReadingSurface.svelte` (Bibel-Referenzen) sind
  nichts damit zu tun und bleiben unverändert.

## Risiken

- **Destruktiver Schritt:** Der Spalten-Drop ist nicht umkehrbar. Das ist wie
  bei v1→v3 üblich; die Kategorie-Information geht als Tag nicht verloren,
  Notizinhalte (`body_json`) bleiben unangetastet. Wer trotzdem sichern will,
  kann vorher `Backup exportieren` nutzen ( alter Backup ist wieder
  importierbar).
- **Tag-Namenskonflikte:** Ein vom Nutzer bereits angelegtes Tag mit gleichem
  `name_fold` (z. B. „kongress") verhindert das Anlegen des Seed-Tags (Schritt 1
  prüft Freiheit). Backfill ordnet dann die Notizen dem vorhandenen Tag zu —
  korrektes Verhalten, kein Datenverlust.
- **Downgrade:** Eine Alt-App-Version kann ein v4-DB nicht mehr lesen
  (fehlende Spalte). Nur vorwärts; wie bisher dokumentiert.