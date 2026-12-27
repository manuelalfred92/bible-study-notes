# Spec Delta

## Purpose

Let users capture, organize, format, search, and locally persist rich-text study notes across app restarts.

## ADDED Requirements

### Requirement: Create, edit, and delete notes
The app SHALL let users create notes, edit their title and body, and delete notes after confirmation. Edits SHALL be saved automatically and survive restarting the app.

#### Scenario: Create a note
- **WHEN** the user creates a new note, enters a title and body, and closes the app
- **THEN** the note appears in the note list and its title and body are intact after restarting the app

#### Scenario: Delete a note
- **WHEN** the user deletes a note and confirms the deletion
- **THEN** the note is removed from the list and does not reappear after restarting the app

#### Scenario: Preserve German characters
- **WHEN** the user enters text containing umlauts, ß, and typographic punctuation
- **THEN** the text is stored and displayed unchanged after restarting the app

### Requirement: Rich-text WYSIWYG editor
The note body SHALL be edited in a WYSIWYG rich-text surface with a formatting toolbar for bold, italic, underline, bulleted and numbered lists, quotes, and headings. Formatting SHALL be stored with the note and displayed as formatted content without showing raw markup characters.

#### Scenario: Apply formatting
- **WHEN** the user selects a phrase in the editor and applies bold formatting
- **THEN** the phrase immediately renders bold and remains bold after saving and reopening the note

#### Scenario: Toolbar reflects active formatting
- **WHEN** the caret is placed inside bold text
- **THEN** the bold toolbar control is shown as active

#### Scenario: Lists and headings render inline
- **WHEN** the user creates a bulleted list and a heading in the editor
- **THEN** the content renders as a list and heading while editing, without displaying Markdown or HTML markup

### Requirement: Organize notes by category
The app SHALL provide the categories `Allgemein`, `Arbeitsheft`, and `Kongress`. Every note SHALL belong to one category; new notes SHALL default to the user's configured default category or `Allgemein`. The note list SHALL be filterable by category.

#### Scenario: Assign a category
- **WHEN** the user assigns a note to `Arbeitsheft`
- **THEN** the note appears when filtering for `Arbeitsheft` and not when filtering for `Kongress`

#### Scenario: Default category
- **WHEN** the user creates a note without choosing a category and the configured default is `Allgemein`
- **THEN** the note is assigned to `Allgemein`

#### Scenario: Category counts
- **WHEN** notes exist in multiple categories
- **THEN** the category sidebar or filter shows the number of notes per category and updates after creating, deleting, or recategorizing a note

### Requirement: Search and filter notes
The note list SHALL provide a search field that filters notes by title and body text alongside the active category filter. The result list SHALL update while typing and show an empty state when no note matches.

#### Scenario: Search finds body text
- **WHEN** the user types a word that appears in a note body into the note search field
- **THEN** that note appears in the filtered list with matching context

#### Scenario: No search results
- **WHEN** the search term matches no note in the active category
- **THEN** the list shows an empty-state message and keeps the search field editable

### Requirement: Inline Bible references are interactive
Recognized Bible references in note text SHALL be rendered as distinct, clickable/tappable inline links. Activating one SHALL open the reading surface configured in Settings for that reference, and the active reference SHALL be visually highlighted while its reading surface is open.

#### Scenario: Open a reference from the note
- **WHEN** the user taps the inline reference `Psalm 37:10` in a note
- **THEN** the reading surface opens for `Psalm 37:10` and the inline reference is visibly highlighted

#### Scenario: Multiple references remain individually clickable
- **WHEN** a note contains `Psalm 37:10` and `Johannes 3:16`
- **THEN** both references are individually styled as links and activating either opens only that reference

### Requirement: Structured quote blocks
Verse text inserted into a note SHALL be stored as structured quote content associated with its Bible reference and translation, not as an indistinguishable plain paragraph. The user SHALL be able to edit or remove the quote content while the surrounding note remains intact.

#### Scenario: Inserted verse text renders as a quote
- **WHEN** verse text is inserted with the blockquote style
- **THEN** the note shows a visually distinct quote block with the reference caption and the inserted NWT text

#### Scenario: Edit and remove quote content
- **WHEN** the user edits the text inside an inserted quote or deletes the quote block
- **THEN** the note saves the change without affecting the rest of the note

### Requirement: Text selection toolbar
Selecting text in the note editor SHALL show a contextual selection toolbar with a copy action. When the external jw.org search option is enabled in Settings, the toolbar SHALL also show the `Auf jw.org suchen` action. The toolbar SHALL adapt to mouse, touch selection handles, and keyboard selection.

#### Scenario: Select a word on phone
- **WHEN** the user marks a word in the editor
- **THEN** a selection toolbar appears above the selection with `Kopieren` and, if enabled, `Auf jw.org suchen`

#### Scenario: Collapse selection
- **WHEN** the user clears the text selection or taps outside the editor
- **THEN** the selection toolbar disappears without changing the note text

### Requirement: Edit imported and pasted text as note content
A note created from an import or a text paste SHALL be an ordinary editable rich-text note. The user SHALL be able to add, change, format, and remove any of its content while retaining the category assignment.

#### Scenario: Annotate imported text
- **WHEN** the user opens a note created by a text paste and appends formatted thoughts
- **THEN** the note contains both the pasted text and the appended formatted text after saving
