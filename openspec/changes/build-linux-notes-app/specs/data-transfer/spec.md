# Spec Delta

## Purpose

Let users back up, restore, and export their own notes, categories, and settings in portable formats without losing rich-text formatting or leaking local Bible data and imported source files.

## ADDED Requirements

### Requirement: Export versioned .bnotes backup
The app SHALL export all user notes, categories, and settings into a user-chosen `.bnotes` file. The file SHALL be a UTF-8 ZIP archive containing `manifest.json` (`format: "bnotes"`, `schemaVersion`, `appVersion`, `exportedAt`) and `data.json` (notes array and settings map) with ISO-8601 UTC timestamps. Each note SHALL carry its title, structured rich-text body, category, source kind, UUID, and timestamps. The backup SHALL exclude the local Bible database and original EPUB files.

#### Scenario: Create a backup
- **WHEN** the user selects `Backup exportieren` and chooses a destination
- **THEN** a `.bnotes` ZIP file is written containing a manifest with format/version timestamp and every note with its title, rich-text body, category, and stable identifier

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
The app SHALL validate a selected `.bnotes` file before changing any data: archive structure, manifest format, schema version, note shape, required fields, categories, and identifiers. Corrupt, malformed, non-backup, or newer unsupported files SHALL be rejected while leaving existing data unchanged. After validation, the app SHALL show a summary (note count and new versus existing count) before the user chooses merge or replace.

#### Scenario: Reject invalid backup
- **WHEN** the user selects a truncated or non-backup file for import
- **THEN** the app shows an error and the existing notes remain unchanged

#### Scenario: Reject newer format version
- **WHEN** the selected backup declares a newer schema version than the app supports
- **THEN** the app refuses the import and explains that the app must be updated first

#### Scenario: Validation summary before choice
- **WHEN** the selected backup is valid and contains 12 notes, 4 of which already exist locally
- **THEN** the app shows the validation summary with counts before asking whether to merge or replace

### Requirement: Restore with merge or replace
After validation, the app SHALL let the user merge the backup into existing notes or replace all existing notes. Merge SHALL keep local-only notes, add new notes, and update notes with the same UUID only when the backup has a newer `updatedAt`. Replace SHALL require explicit confirmation and restore backup notes and settings; replacement SHALL keep the local Bible database. Both operations SHALL run in a single transaction with rollback on failure.

#### Scenario: Merge backup
- **WHEN** the backup contains one existing note with a newer edit, one existing note with an older copy, and one new note, and the user chooses merge
- **THEN** the newer existing note is updated, the older existing note is kept as it is locally, the new note is added, and unrelated local notes remain

#### Scenario: Replace backup
- **WHEN** the user chooses replace and confirms
- **THEN** the current notes are replaced by the notes in the backup and settings are restored, while the local Bible database remains available

#### Scenario: Cancel replace
- **WHEN** the user cancels the replace confirmation
- **THEN** no notes or settings are changed

#### Scenario: Import failure leaves data untouched
- **WHEN** an error occurs midway through importing an otherwise valid backup
- **THEN** the transaction rolls back, the app reports the failure, and the previous notes remain available

### Requirement: Backup round-trip preserves notes
Importing a `.bnotes` backup created by the same app version into an empty installation SHALL reproduce all exported notes with identical titles, rich-text bodies, categories, identifiers, and timestamps.

#### Scenario: Round-trip restore
- **WHEN** a user exports a backup, clears app data, and imports the backup into the empty app
- **THEN** every note exists with the same title, formatted body, and category as before the export

### Requirement: Export Markdown
The app SHALL export a single selected note or all notes as UTF-8 Markdown files into a chosen directory. Each file SHALL contain YAML frontmatter (title, category, updated) and the note body converted from rich text to Markdown, preserving headings, lists, emphasis, references, and quote blocks with captions. File names SHALL derive from titles with unsafe characters replaced and collisions suffixed (`-2`, `-3`) without overwriting.

#### Scenario: Export all notes as Markdown
- **WHEN** the user selects `Als Markdown exportieren` for all notes and chooses a directory
- **THEN** one `.md` file per note is written, each containing frontmatter with the note title, category, and update timestamp plus the converted body

#### Scenario: Export a single note
- **WHEN** the user chooses Markdown export for the selected note
- **THEN** only that note's Markdown file is written

#### Scenario: Duplicate titles
- **WHEN** two notes have the same title and are exported into the same directory
- **THEN** both files are written with collision suffixes and neither overwrites the other

#### Scenario: Unsafe title characters
- **WHEN** a note title contains slashes, colons, or other unsafe file-name characters
- **THEN** the exported filename replaces those characters safely and remains inside the chosen directory

### Requirement: Export and import are explicit and local
Export and import SHALL run only after explicit user action in the app, SHALL read and write only user-selected paths, and SHALL work fully offline without uploading user data. Exported files SHALL be clearly identified as personal backups/notes, with documentation noting that backups may contain personal excerpts the user should not redistribute.

#### Scenario: Offline backup
- **WHEN** the device has no network connection and the user exports and re-imports a backup
- **THEN** both operations complete successfully without network access

#### Scenario: No automatic export or upload
- **WHEN** the user edits notes without starting an export
- **THEN** no backup or Markdown file is written and no data leaves the device
