# Spec Delta

## Purpose

Let users capture, organize, and persist personal study notes locally across app restarts.

## ADDED Requirements

### Requirement: Create and edit notes
The app SHALL let users create new notes, edit their title and body, and delete notes after confirmation. Edits SHALL be saved automatically and survive restarting the app.

#### Scenario: Create a note
- **WHEN** the user creates a new note, enters a title and body, and closes the app
- **THEN** the note appears in the note list and its title and body are intact after restarting the app

#### Scenario: Delete a note
- **WHEN** the user deletes a note and confirms the deletion
- **THEN** the note is removed from the list and does not reappear after restarting the app

#### Scenario: Preserve German characters
- **WHEN** the user enters text containing umlauts, ß, and typographic punctuation
- **THEN** the text is stored and displayed unchanged after restarting the app

### Requirement: Organize notes by category
The app SHALL provide the categories `Allgemein`, `Arbeitsheft`, and `Kongress`. Every note SHALL belong to one category, and the note list SHALL be filterable by category.

#### Scenario: Assign a category
- **WHEN** the user assigns a note to `Arbeitsheft`
- **THEN** the note appears when filtering for `Arbeitsheft` and not when filtering for `Kongress`

#### Scenario: Default category
- **WHEN** the user creates a note without choosing a category
- **THEN** the note is assigned to `Allgemein`

### Requirement: Edit imported and pasted text as note content
A note created from an import or a text paste SHALL be an ordinary editable note. The user SHALL be able to add, change, and remove any of its text.

#### Scenario: Annotate imported text
- **WHEN** the user opens a note created by a text paste and appends their own thoughts
- **THEN** the note contains both the pasted text and the appended text after saving
