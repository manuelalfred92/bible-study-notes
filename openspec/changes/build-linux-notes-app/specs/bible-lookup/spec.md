# Spec Delta

## Purpose

Recognize German Bible references in note text and show the matching New World Translation (NWT) verse text locally without network access.

## ADDED Requirements

### Requirement: Recognize German book names and abbreviations
The app SHALL recognize German Bible book names and common abbreviations regardless of letter case, optional periods, and common spelling variants such as `Johannes`/`Joh` and `1. Mose`/`1Mo`. Numbered books SHALL be recognized with or without whitespace between number and name.

#### Scenario: Full book name
- **WHEN** a note contains `Johannes 3:16`
- **THEN** the app recognizes it as John chapter 3 verse 16

#### Scenario: Abbreviation and numbered book
- **WHEN** a note contains `1Mo 1,1` and `Ps 23`
- **THEN** the app recognizes Genesis chapter 1 verse 1 and Psalm chapter 23

#### Scenario: Case-insensitive matching
- **WHEN** a note contains `RÖMER 8:28` or `römer 8:28`
- **THEN** the app recognizes Romans chapter 8 verse 28

### Requirement: Support German reference formats
The app SHALL recognize references with colon or comma between chapter and verse, verse ranges with hyphen or en dash, verse lists with comma or period, chapter-only references, and multiple references separated by semicolon or line breaks.

#### Scenario: Verse with comma
- **WHEN** a note contains `Joh 3,16`
- **THEN** the app resolves John chapter 3 verse 16

#### Scenario: Range and list
- **WHEN** a note contains `Römer 8:28-30` or `Joh 3:16.17`
- **THEN** the app resolves every verse in the range or list in ascending order

#### Scenario: Multiple references
- **WHEN** a note contains `Psalm 23; Johannes 3:16`
- **THEN** the app recognizes both references and keeps them in the order they appear

#### Scenario: Chapter only
- **WHEN** a note contains `Psalm 23` without a verse number
- **THEN** the app recognizes the whole chapter and displays its first verse with a chapter indication

### Requirement: Avoid false positives
The app SHALL NOT treat ordinary prose or out-of-range chapter and verse numbers as Bible references.

#### Scenario: Common word without chapter
- **WHEN** a note contains `Der Richter kam heute`
- **THEN** the app does not show a Bible reading for `Richter`

#### Scenario: Out-of-range verse
- **WHEN** a note contains `Johannes 99:1`
- **THEN** the app does not display a Bible reading for that reference

### Requirement: Show reading card in note view
While editing a note, the app SHALL show a reading card at the top of the note view whenever at least one valid reference is present. The card SHALL show the reference, the NWT verse text, and allow cycling through multiple recognized references.

#### Scenario: Reading card while typing
- **WHEN** the user types `Joh 3:16` into a note
- **THEN** the reading card appears at the top of the note view with the reference and the NWT text of John 3:16

#### Scenario: Reading card updates after edit
- **WHEN** the reference in the note changes from `Joh 3:16` to `Ps 23:1`
- **THEN** the reading card updates to show Psalm 23:1 instead of the previous verse

### Requirement: Display text only from locally imported NWT
The app SHALL resolve verse text solely from the NWT database previously imported by the user and SHALL NOT fetch Bible text from the network. If the NWT has not been imported, the app SHALL show a prompt to import the NWT EPUB instead of verse text.

#### Scenario: Bible not yet imported
- **WHEN** a note contains `Joh 3:16` and no NWT EPUB has been imported
- **THEN** the reading card shows a prompt to import the NWT EPUB and no verse text

#### Scenario: Offline lookup
- **WHEN** the device has no network connection and the NWT EPUB was imported
- **THEN** the reading card still displays the NWT verse text
