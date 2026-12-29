# Spec Delta

## Purpose

Angepasst an das vereinte Kategorie-System: `In Notiz einfügen` legt ohne
offene Notiz eine Notiz ohne Kategorie-Zuordnung an, weil es keine
Standardkategorie mehr gibt.

## MODIFIED Requirements

### Requirement: Insert selected verses into notes
`In Notiz einfügen` SHALL insert the reference into the open note at its last
caret position (or at the end when the note is not focused), following the
insertion and quote rules from bible-lookup. If no note is selected, the app
SHALL create a new note without any category containing the inserted content.

#### Scenario: Insert a single verse into the open note
- **WHEN** the user selects verse 10 in Psalm chapter 37 and chooses `In Notiz einfügen` with `Nur Bibelstelle`
- **THEN** the formatted reference is inserted into the open note at its last caret position

#### Scenario: Insert a range with quote
- **WHEN** the user selects verses 10 to 12 in Psalm chapter 37 and chooses `In Notiz einfügen` with `Stelle + Zitat`
- **THEN** the reference and a structured quote block with the NWT text of verses 10 to 12 are inserted into the open note

#### Scenario: Insert with no note open
- **WHEN** the user inserts a verse from the Bible reader while no note is selected
- **THEN** the app creates a new note without categories containing the inserted reference and, if applicable, the quote block