# Spec Delta

## Purpose

Let users bring their own Bible and study publications into the app manually through EPUB import or plain-text paste, preview what will be committed before writing anything, and keep all processing on their device.

## ADDED Requirements

### Requirement: Import NWT EPUB with validation
The app SHALL let the user select a German NWT EPUB through a file picker and convert it into a local Bible database. Before changing data, the importer SHALL validate the extracted structure, requiring exactly 66 books and 1,189 chapters and deriving the verse count from the file with a plausibility check. Only a fully validated file SHALL be committed transactionally, replacing existing NWT data; invalid or incomplete files SHALL be rejected while keeping previous data unchanged.

#### Scenario: Validate valid NWT EPUB
- **WHEN** the user selects `nwt_X.epub` and the file contains the expected German NWT structure
- **THEN** the importer extracts 66 books and 1,189 chapters, derives the verse count from the file, and reports the file as valid with its detected scope in the import preview

#### Scenario: Invalid Bible file is rejected
- **WHEN** the user selects a corrupted or unrelated EPUB as the NWT
- **THEN** the app shows an error, imports no Bible data, and keeps any previously imported NWT unchanged

#### Scenario: Incomplete structure is rejected
- **WHEN** an EPUB parses but yields fewer than 66 books or fewer than 1,189 chapters, or a detected chapter contains no verses
- **THEN** the app rejects the import with a message naming the mismatch and does not modify existing Bible data

#### Scenario: Failed commit rolls back
- **WHEN** writing the validated Bible data to the local database fails partway through
- **THEN** the transaction is rolled back and the previously imported NWT remains usable

### Requirement: NWT import preview before committing
Before importing an NWT EPUB, the app SHALL show a preview with the detected metadata (title, language, and edition/year when present), the detected scope (books, chapters, verses), and the validation result. Nothing SHALL be written until the user confirms `Importieren`. Cancelling SHALL leave previous data unchanged; a re-import SHALL warn that existing NWT data will be replaced.

#### Scenario: Preview shows metadata and scope
- **WHEN** the user selects a valid NWT EPUB
- **THEN** the preview shows the detected title, language, edition/year when available, and the detected scope (for example `66 Bücher · 1.189 Kapitel · 31.078 Verse`), with options to confirm or cancel

#### Scenario: Cancel NWT import
- **WHEN** the user chooses `Abbrechen` in the NWT preview
- **THEN** no Bible data is written and any previously imported NWT remains unchanged

#### Scenario: Confirm NWT import
- **WHEN** the user confirms the valid preview
- **THEN** the app shows import progress, commits the Bible database transactionally, reports that Bible lookups are ready, and enables Bible text in lookups and the Bible area

#### Scenario: Re-import replaces existing NWT
- **WHEN** an NWT is already imported and the user confirms a new valid NWT import
- **THEN** the new data replaces the old data only after full validation and commit

#### Scenario: Missing metadata
- **WHEN** the EPUB metadata lacks an optional field such as publication year
- **THEN** the preview shows the available fields, marks the missing one as unknown, and still validates the Bible structure before import

### Requirement: Import MWB EPUB with selectable weekly sections
The app SHALL import a selected meeting workbook EPUB as editable `Arbeitsheft` notes. It SHALL detect weekly sections, ignore images, CSS, and `-extracted.xhtml` pages, and extract each week's heading and main text. Before creating notes, a preview SHALL list each week with a checkbox (all selected by default), allow deselecting weeks and editing note titles, and on confirmation create one note per selected week transactionally.

#### Scenario: Preview weekly sections
- **WHEN** the user selects a workbook EPUB containing multiple weekly sections
- **THEN** the preview lists each detected week heading with a checkbox, and all are selected by default

#### Scenario: Import all previewed weeks
- **WHEN** the user confirms the preview with all sections selected
- **THEN** the app creates one editable `Arbeitsheft` note per weekly section, each titled with that week's heading and containing that week's main text

#### Scenario: Import only selected weeks
- **WHEN** the user unchecks one weekly section in the preview and confirms
- **THEN** notes are created only for the checked sections and the unchecked week is not imported

#### Scenario: Edit title in preview
- **WHEN** the user changes a section's title in the preview and confirms
- **THEN** the created `Arbeitsheft` note uses the edited title and the original week heading remains in the note content where extracted

#### Scenario: Cancel workbook import
- **WHEN** the user cancels the workbook preview
- **THEN** no notes are created and existing notes remain unchanged

#### Scenario: Invalid workbook file is rejected
- **WHEN** the user selects a non-EPUB file, an unreadable file, or an EPUB with no detectable weekly sections
- **THEN** the app shows an error and creates no notes

#### Scenario: Commit failure rolls back
- **WHEN** creating the selected notes fails partway through
- **THEN** the transaction is rolled back and no partial set of workbook notes remains

#### Scenario: Extracted citation pages are excluded
- **WHEN** the workbook EPUB contains `-extracted.xhtml` documents alongside weekly sections
- **THEN** those documents do not produce separate notes in the initial import

### Requirement: Compact confirmation when preview setting is disabled
When `Vorschau vor jedem Import` is switched off in Settings, the app SHALL still show a compact confirmation summary before committing, naming the file type and detected scope (for example NWT metadata and counts, or the number of workbook weeks), with confirm and cancel actions. No import SHALL commit without an explicit confirmation, and all validation and transactional rules SHALL remain unchanged.

#### Scenario: Compact confirmation for workbook
- **WHEN** the preview setting is off and the user selects a workbook EPUB with four weekly sections
- **THEN** the app shows a compact confirmation stating file type and `4 Wochen` before creating any note

#### Scenario: Cancel compact confirmation
- **WHEN** the user cancels the compact confirmation
- **THEN** no data is written and existing notes or Bible data remain unchanged

### Requirement: Paste plain text as a note
The app SHALL offer a plain-text paste action that creates an editable rich-text note from the clipboard or pasted text in a user-selected category. Paragraph breaks from the pasted text SHALL be preserved. Pasting SHALL be the fallback for publications or copied content without an EPUB import. The pasted text SHALL become an ordinary note whose Bible references are recognized and clickable according to the current detection settings.

#### Scenario: Paste convention program text
- **WHEN** the user pastes program text and chooses the `Kongress` category
- **THEN** a `Kongress` note is created containing the pasted text with its paragraph breaks and is editable like any other note

#### Scenario: Paste with Bible references
- **WHEN** the pasted text contains `Psalm 37:4`
- **THEN** the note recognizes the reference and shows the local NWT text when activated while the NWT is imported

#### Scenario: Paste from clipboard with empty content
- **WHEN** the clipboard contains no text when the user starts the paste action
- **THEN** the app shows the empty paste field and creates no note until the user enters and confirms text

#### Scenario: Imported or pasted text stays editable
- **WHEN** the user opens a note created by EPUB import or paste and adds formatting and additional text
- **THEN** the note contains both the original content and the additions after saving

### Requirement: Manual, local-only intake and no source retention requirement
Imports and pastes SHALL be initiated only by explicit user action. The app SHALL read only the file the user selects, keep derived content on the local device, and perform no automatic folder scanning, file watching, or download of publications. Original EPUB files SHALL NOT be copied into the app bundle, exports, or backups and SHALL NOT be retained as publication sources for redistribution.

#### Scenario: App starts without imported files
- **WHEN** the app starts with only an empty data directory and no user action
- **THEN** no files are imported, no publication content exists, and Bible lookups prompt for the NWT EPUB import

#### Scenario: No network required for import
- **WHEN** the device is offline and the user imports a local EPUB file or pastes text
- **THEN** the import or paste completes successfully without network access

#### Scenario: Original EPUBs excluded from app data and exports
- **WHEN** the user imports an EPUB and later exports a `.bnotes` backup or Markdown
- **THEN** neither export contains the original EPUB file, and the app does not bundle the original file
