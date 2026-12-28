# Spec Delta

## Purpose

Erweitert Notizen um eigene Tags, tag-basiertes Löschen, zusätzliche
Editor-Werkzeuge, ein Plus-Icon für das Einfügen von Bibelstellen und einen
Hover-Zustand der Notiz-Karten.

## ADDED Requirements

### Requirement: User-defined tags
The app SHALL let users create, rename, and delete their own tags and assign any
number of tags to a note. The note list SHALL be filterable by tag alongside the
existing category filter. Tags SHALL persist across app restarts.

#### Scenario: Create and assign a tag
- **WHEN** the user creates a tag `Studie` and assigns it to a note
- **THEN** the note shows the tag and appears when filtering for `Studie`

#### Scenario: Delete a tag
- **WHEN** the user deletes a tag that is assigned to notes
- **THEN** the tag is removed from those notes and no longer offered as a filter

### Requirement: Delete notes by tag
The app SHALL let users delete only the notes that carry a chosen tag, after an
explicit confirmation that names the tag and the number of affected notes.

#### Scenario: Delete by tag
- **WHEN** the user chooses `Notizen mit Tag löschen`, selects `Studie`, and confirms
- **THEN** only notes tagged `Studie` are removed and other notes remain

### Requirement: Extended editor toolbar
The editor toolbar SHALL provide, in addition to bold, italic, underline,
headings, bulleted/numbered lists, and quotes: undo, redo, decrease/increase
indent, insert/remove link, text color, text background color, text size, and
text alignment. Formatting SHALL be stored in the note and rendered without raw
markup.

#### Scenario: Undo and redo
- **WHEN** the user types text and presses undo then redo
- **THEN** the text is removed and restored respectively

#### Scenario: Apply text color and alignment
- **WHEN** the user selects a phrase, sets its color and right alignment
- **THEN** the phrase renders in that color, right-aligned, and keeps both after reopening

### Requirement: Plus icon for insert reference
The control that opens the Bible-reference picker SHALL use a simple plus (+)
icon instead of a book glyph, with the German accessible label `Bibelstelle einfügen`.

#### Scenario: Icon renders as plus
- **WHEN** the editor toolbar is shown
- **THEN** the insert control displays a plus glyph and keeps its German label

### Requirement: Note card hover state
Each note card in the note list SHALL show a visible hover state (e.g. background
or border change consistent with the button hover style) when the pointer is over
it, on devices that support hover.

#### Scenario: Hover highlights card
- **WHEN** the pointer hovers over a note card
- **THEN** the card's style changes visibly and returns to normal when the pointer leaves