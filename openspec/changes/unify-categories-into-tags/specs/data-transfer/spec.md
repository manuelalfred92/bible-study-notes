# Spec Delta

## Purpose

Bringt Backup, Restore und Markdown-Export auf das vereinte Kategorie-System:
Notizen führen eine Kategorie-Liste, alte Backups mit `category`-Feld bleiben
importierbar (die Kategorie wird beim Restore zugeordnet), und der
Markdown-Export schreibt eine Kategorie-Liste ins Frontmatter.

## MODIFIED Requirements

### Requirement: Export versioned .bnotes backup
The app SHALL export all user notes, categories, and settings into a
user-chosen `.bnotes` file. The file SHALL be a UTF-8 ZIP archive containing
`manifest.json` (`format: "bnotes"`, `schemaVersion`, `appVersion`,
`exportedAt`) and `data.json` (notes array, category list, and settings map)
with ISO-8601 UTC timestamps. Each note SHALL carry its title, structured
rich-text body, its list of categories, source kind, UUID, and timestamps. The
backup SHALL exclude the local Bible database and original EPUB files.

#### Scenario: Create a backup
- **WHEN** the user selects `Backup exportieren` and chooses a destination
- **THEN** a `.bnotes` ZIP file is written containing a manifest with format/version timestamp and every note with its title, rich-text body, categories, and stable identifier

#### Scenario: Formatting survives backup
- **WHEN** a note contains bold/italic text, lists, headings, inline Bible references, and a structured quote block and is exported and re-imported
- **THEN** the restored note preserves that formatting and quote association

#### Scenario: Backup excludes imported sources
- **WHEN** the user inspects the exported `.bnotes` file after importing the NWT EPUB and workbook EPUB
- **THEN** the archive contains no Bible database, no EPUB file, and no original publication source file

#### Scenario: Backup includes settings
- **WHEN** the user exports a backup after changing appearance, Bible, and external search settings
- **THEN** `data.json` includes the settings map with those values

### Requirement: Validate .bnotes import before changing data
The app SHALL validate a selected `.bnotes` file before changing any data:
archive structure, manifest format, schema version, note shape, required
fields, categories, and identifiers. Backups with a schema version older than
the app's current version SHALL be accepted as legacy and migrated during
restore; backups declaring a newer schema version SHALL be rejected. Corrupt,
malformed, or non-backup files SHALL be rejected while leaving existing data
unchanged. After validation, the app SHALL show a summary (note count and new
versus existing count) before the user chooses merge or replace.

#### Scenario: Reject invalid backup
- **WHEN** the user selects a truncated or non-backup file for import
- **THEN** the app shows an error and the existing notes remain unchanged

#### Scenario: Reject newer format version
- **WHEN** the selected backup declares a newer schema version than the app supports
- **THEN** the app refuses the import and explains that the app must be updated first

#### Scenario: Accept older backup as legacy
- **WHEN** the selected backup declares an older schema version and is otherwise valid
- **THEN** the app accepts it and restores the notes, mapping legacy category data as described in `Restore legacy backups with categories`

#### Scenario: Validation summary before choice
- **WHEN** the selected backup is valid and contains 12 notes, 4 of which already exist locally
- **THEN** the app shows the validation summary with counts before asking whether to merge or replace

### Requirement: Backup round-trip preserves notes
Importing a `.bnotes` backup created by the same app version into an empty
installation SHALL reproduce all exported notes with identical titles,
rich-text bodies, category assignments, identifiers, and timestamps.

#### Scenario: Round-trip restore
- **WHEN** a user exports a backup, clears app data, and imports the backup into the empty app
- **THEN** every note exists with the same title, formatted body, categories, and identifiers as before the export

### Requirement: Export Markdown
The app SHALL export a single selected note or all notes as UTF-8 Markdown
files into a chosen directory. Each file SHALL contain YAML frontmatter (title,
the note's categories as a list under the `tags` key — an empty list when the
note has none — and updated) and the note body converted from rich text to
Markdown, preserving headings, lists, emphasis, references, and quote blocks
with captions. File names SHALL derive from titles with unsafe characters
replaced and collisions suffixed (`-2`, `-3`) without overwriting.

#### Scenario: Export all notes as Markdown
- **WHEN** the user selects `Als Markdown exportieren` for all notes and chooses a directory
- **THEN** one `.md` file per note is written, each containing frontmatter with the note title, its category list, and update timestamp plus the converted body

#### Scenario: Export a single note
- **WHEN** the user chooses Markdown export for the selected note
- **THEN** only that note's Markdown file is written

#### Scenario: Note without categories
- **WHEN** a note without any category is exported as Markdown
- **THEN** its frontmatter contains `tags: []` rather than omitting the key

#### Scenario: Duplicate titles
- **WHEN** two notes have the same title and are exported into the same directory
- **THEN** both files are written with collision suffixes and neither overwrites the other

#### Scenario: Unsafe title characters
- **WHEN** a note title contains slashes, colons, or other unsafe file-name characters
- **THEN** the exported filename replaces those characters safely and remains inside the chosen directory

## ADDED Requirements

### Requirement: Restore legacy backups with categories
If a backup note carries a legacy single `category` field instead of (or in
addition to) a category list, the app SHALL create or reuse a category with
that name and assign it to the restored note. Legacy category names SHALL be
matched case- and accent-insensitively against existing categories. This
mapping SHALL apply to both merge and replace restores.

#### Scenario: Legacy backup restores categories
- **WHEN** the user restores a backup whose notes carry `category: Kongress` and no category list
- **THEN** each restored note carries the category `Kongress`

#### Scenario: Legacy category name matches an existing category
- **WHEN** a legacy backup note has `category: kongress` and a category `Kongress` already exists
- **THEN** the note is assigned to the existing `Kongress` category and no duplicate is created