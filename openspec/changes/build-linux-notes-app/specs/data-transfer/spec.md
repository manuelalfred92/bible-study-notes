# Spec Delta

## Purpose

Let users back up, restore, and export their own notes and categories in portable formats without losing data.

## ADDED Requirements

### Requirement: Export versioned .bnotes backup
The app SHALL export all user notes, categories, and relevant settings into a single `.bnotes` file chosen by the user. The file SHALL carry a machine-readable format version and timestamp and SHALL exclude the local Bible database and original imported EPUB files.

#### Scenario: Create a backup
- **WHEN** the user selects "Backup exportieren" and chooses a destination
- **THEN** a `.bnotes` file is written containing every note with its title, body, category, and stable identifier

#### Scenario: Backup excludes imported sources
- **WHEN** the user inspects the exported `.bnotes` file after importing the NWT EPUB
- **THEN** the file contains no Bible database and no original EPUB file

### Requirement: Import .bnotes backup
The app SHALL import a `.bnotes` file selected by the user. Before changing any data it SHALL validate the file format and version. Corrupt, malformed, or newer unsupported files SHALL be rejected with an error while leaving existing data unchanged.

#### Scenario: Reject invalid backup
- **WHEN** the user selects a truncated or non-backup file for import
- **THEN** the app shows an error and the existing notes remain unchanged

#### Scenario: Reject newer format version
- **WHEN** the selected backup declares a newer format version than the app supports
- **THEN** the app refuses the import and explains that the app must be updated first

### Requirement: Restore with merge or replace
After validating a backup, the app SHALL let the user choose between merging into existing data and replacing all existing notes. Merge SHALL keep existing notes that are absent from the backup and SHALL update notes with the same identifier when the backup copy is newer. Replace SHALL require explicit confirmation before removing existing notes.

#### Scenario: Merge backup
- **WHEN** the backup contains one existing note with a newer edit and one new note, and the user chooses merge
- **THEN** the existing note is updated, the new note is added, and unrelated local notes remain

#### Scenario: Replace backup
- **WHEN** the user chooses replace and confirms
- **THEN** the current notes are replaced by the notes in the backup

#### Scenario: Import failure leaves data untouched
- **WHEN** an error occurs midway through importing an otherwise valid backup
- **THEN** the app reports the failure and the previous notes remain available

### Requirement: Export Markdown
The app SHALL export either a single selected note or all notes as UTF-8 Markdown files into a user-selected directory. Each file SHALL include the note title and category, and file names SHALL be derived from note titles with unsafe characters replaced and collisions disambiguated.

#### Scenario: Export all notes as Markdown
- **WHEN** the user selects "Als Markdown exportieren" for all notes and chooses a directory
- **THEN** one `.md` file per note is written, each containing the note title, category, and body

#### Scenario: Duplicate titles
- **WHEN** two notes have the same title and are exported into the same directory
- **THEN** both files are written without overwriting each other

### Requirement: Backup round-trip preserves notes
Importing a `.bnotes` backup created by the same app version into an empty installation SHALL reproduce all exported notes with identical titles, bodies, categories, and identifiers.

#### Scenario: Round-trip restore
- **WHEN** a user exports a backup, clears app data, and imports the backup into the empty app
- **THEN** every note exists with the same title, body, and category as before the export
