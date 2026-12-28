# Spec Delta

## Purpose

Erweitert den Import um eine „alle an/abwählen"-Steuerung im MWB-Dialog und um
allgemeine EPUB-Importe mit erhaltener Formatierung und Tag-Auswahl.

## ADDED Requirements

### Requirement: Select all weeks in MWB import
The meeting-workbook import dialog SHALL provide controls to select all weeks or
deselect all weeks, in addition to the per-week checkboxes, and SHALL keep the
`X von Y Wochen ausgewählt` count in sync.

#### Scenario: Deselect all then pick one
- **WHEN** the user presses `Alle abwählen` and then checks a single week
- **THEN** the count reads `1 von Y Wochen ausgewählt` and only that week imports

### Requirement: General EPUB import with formatting and tag
The app SHALL let users import any user-provided EPUB file (not only the meeting
workbook), converting it to note(s) that preserve the EPUB's rich formatting
(headings, bold/italic/underline, lists, quotes, paragraphs). During import the
user SHALL be able to choose a tag that is applied to the created notes.

#### Scenario: Import a general EPUB with a tag
- **WHEN** the user imports a general EPUB, chooses the tag `Bibliothek`, and confirms
- **THEN** the created notes keep the EPUB formatting and carry the tag `Bibliothek`

#### Scenario: Formatting preserved
- **WHEN** an imported EPUB contains a bold heading and a bulleted list
- **THEN** the resulting note shows a bold heading and a bulleted list, not plain text