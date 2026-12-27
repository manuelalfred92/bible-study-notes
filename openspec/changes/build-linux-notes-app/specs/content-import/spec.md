# Spec Delta

## Purpose

Let users bring their own Bible and study publications into the app manually through EPUB import or plain-text paste, entirely on their device.

## ADDED Requirements

### Requirement: Import NWT EPUB as local Bible
The app SHALL let the user select a German NWT EPUB file through a file picker and convert it into a local Bible database. Successful import SHALL report readiness for Bible lookups. Re-importing SHALL replace the previously imported NWT data only after the new file has been validated successfully.

#### Scenario: Import valid NWT EPUB
- **WHEN** the user selects `nwt_X.epub` and the file contains the expected German NWT structure
- **THEN** the app stores the Bible locally and Bible references resolve to NWT verse text afterward

#### Scenario: Invalid Bible file is rejected
- **WHEN** the user selects a corrupted or unrelated EPUB as the NWT
- **THEN** the app shows an error and keeps any previously imported NWT unchanged

### Requirement: Import MWB EPUB as Arbeitsheft notes
The app SHALL import a meeting workbook EPUB selected by the user as editable notes assigned to the `Arbeitsheft` category. It SHALL create one note per weekly section found in the workbook, titled with that week's heading and containing the week's main text.

#### Scenario: Import meeting workbook
- **WHEN** the user selects `mwb_X_202701.epub`
- **THEN** the app creates editable `Arbeitsheft` notes for each weekly section, each containing that week's heading and main text

#### Scenario: Invalid workbook file is rejected
- **WHEN** the user selects a non-EPUB or unreadable file in the MWB import flow
- **THEN** the app shows an error and creates no notes

### Requirement: Paste plain text as a note
The app SHALL offer a plain-text paste action that creates an editable note from the clipboard or pasted text in a user-selected category. Paragraph breaks from the pasted text SHALL be preserved.

#### Scenario: Paste convention program text
- **WHEN** the user pastes program text and chooses the `Kongress` category
- **THEN** a `Kongress` note is created containing the pasted text with its paragraph breaks

#### Scenario: Paste with Bible references
- **WHEN** the pasted text contains `Psalm 37:4`
- **THEN** the note's reading card recognizes the reference and shows the verse when the NWT is available

### Requirement: Manual, local-only intake
Imports and pastes SHALL be initiated only by explicit user action. The app SHALL read only the file the user selects, keep the imported content on the local device, and perform no automatic folder scanning or download of publications.

#### Scenario: App starts without imported files
- **WHEN** the app starts with only an empty data directory and no user action
- **THEN** no files are imported, no publication content exists, and Bible lookups prompt for the NWT EPUB import

#### Scenario: No network required for import
- **WHEN** the device is offline and the user imports a local EPUB file
- **THEN** the import completes successfully without network access
