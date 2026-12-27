# Spec Delta

## Purpose

Provide a dedicated local Bible area for reading and navigating the imported New World Translation (NWT), searching its text, and inserting selected verses into notes without leaving the app or accessing the network.

## ADDED Requirements

### Requirement: Dedicated Bible area in primary navigation
The app SHALL expose a `Bibel` area through the primary navigation on every layout class. Opening it SHALL show the Bible overview for the locally imported NWT and SHALL preserve the selected note, draft text, and editor state for when the user returns to `Notizen`.

#### Scenario: Open Bible area on phone
- **WHEN** the user taps `Bibel` in the phone bottom navigation
- **THEN** the Bible overview opens and the `Bibel` navigation item is marked active

#### Scenario: Return to notes
- **WHEN** the user switches from an edited note to `Bibel` and back to `Notizen`
- **THEN** the previously open note and its draft text are still present

### Requirement: Bible overview with continue reading and book grid
The Bible overview SHALL show a search field for references or keywords, a `Weiterlesen` card for the last reading position when one exists, and a grid of all 66 books grouped under `Altes Testament` (39 books) and `Neues Testament` (27 books). Each book entry SHALL show the German book name and its chapter count. When the NWT has not been imported, the overview SHALL show an import prompt instead of book data.

#### Scenario: Continue reading card
- **WHEN** the user has previously read Psalm chapter 37 and opens the Bible area
- **THEN** the `Weiterlesen` card shows `Psalm 37` and a control that opens Psalm chapter 37

#### Scenario: Book grid lists both testaments
- **WHEN** the NWT is imported and the user opens the Bible overview
- **THEN** the grid lists all 66 German book names grouped into `Altes Testament · 39` and `Neues Testament · 27`, each with its chapter count

#### Scenario: No Bible imported
- **WHEN** the user opens the Bible area before importing the NWT EPUB
- **THEN** the app shows an empty state prompting the user to import the NWT EPUB and offers an action to start that import

### Requirement: Book and chapter navigation
Selecting a book SHALL show a chapter grid containing every chapter of that book. Selecting a chapter SHALL open the chapter reader. The chapter reader SHALL provide previous-chapter and next-chapter navigation and a way to jump to another chapter, disabled at the first and last chapter of the book.

#### Scenario: Open a chapter
- **WHEN** the user selects `Johannes` and then chapter `3`
- **THEN** the chapter reader opens with Johannes chapter 3 and its verses in order

#### Scenario: Chapter grid size
- **WHEN** the user selects `Psalm` on a 390 CSS pixel wide phone layout
- **THEN** the chapter grid shows chapters 1 to 150, is navigable by touch/scroll without horizontal overflow, and selecting chapter 119 opens it

#### Scenario: Previous and next chapter boundaries
- **WHEN** the user is in Johannes chapter 1 and presses the previous-chapter control, or in chapter 21 and presses the next-chapter control
- **THEN** the respective boundary control is disabled and no invalid chapter is requested

#### Scenario: Jump to another chapter
- **WHEN** the user opens the chapter selector while reading Johannes chapter 3 and chooses chapter 5
- **THEN** the reader opens Johannes chapter 5

### Requirement: Chapter reader displays local NWT text
The chapter reader SHALL display all verses of the selected chapter in canonical order with their verse numbers, using text only from the locally imported NWT. It SHALL follow the typography settings for Bible text, support long chapters without horizontal overflow, and work fully offline.

#### Scenario: Long chapter remains readable
- **WHEN** the user opens Psalm chapter 119 on a 390 CSS pixel wide layout
- **THEN** all 176 verses are reachable by vertical scrolling with verse numbers visible and no horizontal scrolling

#### Scenario: Offline reading
- **WHEN** the device has no network connection and the NWT was imported
- **THEN** the chapter reader displays the chapter normally

#### Scenario: Typography follows appearance settings
- **WHEN** the user changes the Bible font size or line spacing in Settings and returns to the chapter reader
- **THEN** the Bible text reflects the updated typography settings

### Requirement: Verse selection in the chapter reader
In the chapter reader, tapping a verse number or text SHALL select that verse, and dragging across verse numbers SHALL select a contiguous range in either direction. A selection action bar SHALL show the formatted reference summary (for example `Ps 37:10–12 · 3 Verse`) and an `In Notiz einfügen` action.

#### Scenario: Select a single verse
- **WHEN** the user taps verse 10 in Psalm chapter 37
- **THEN** the selection action bar shows `Psalm 37:10 · 1 Vers` and `In Notiz einfügen`

#### Scenario: Select a range by dragging
- **WHEN** the user drags from verse 10 to verse 12 in Psalm chapter 37
- **THEN** the selection action bar shows `Psalm 37:10–12 · 3 Verse` and `In Notiz einfügen`

### Requirement: Insert selected verses into notes
`In Notiz einfügen` SHALL insert the reference into the open note at its last caret position (or at the end when the note is not focused), following the insertion and quote rules from bible-lookup. If no note is selected, the app SHALL create a new note in the default category containing the inserted content.

#### Scenario: Insert a single verse into the open note
- **WHEN** the user selects verse 10 in Psalm chapter 37 and chooses `In Notiz einfügen` with `Nur Bibelstelle`
- **THEN** the formatted reference is inserted into the open note at its last caret position

#### Scenario: Insert a range with quote
- **WHEN** the user selects verses 10 to 12 in Psalm chapter 37 and chooses `In Notiz einfügen` with `Stelle + Zitat`
- **THEN** the reference and a structured quote block with the NWT text of verses 10 to 12 are inserted into the open note

#### Scenario: Insert with no note open
- **WHEN** the user inserts a verse from the Bible reader while no note is selected
- **THEN** the app creates a new note in the configured default category containing the inserted reference and, if applicable, the quote block

### Requirement: Search the local Bible by reference or keyword
The Bible area's search field SHALL accept both Bible references and keywords. Entering a valid reference SHALL open the matching chapter and highlight or scroll to the referenced verse. Entering a keyword or phrase SHALL search the text of the locally imported NWT and list matching verses in canonical order with the book, chapter, verse, and a text snippet containing the match. Search SHALL be case-insensitive, local-only, and SHALL show an empty state when nothing matches.

#### Scenario: Reference in Bible search
- **WHEN** the user enters `Joh 3:16` in the Bible search field
- **THEN** the reader opens Johannes chapter 3 and brings verse 16 into view

#### Scenario: Keyword search
- **WHEN** the user enters a word that occurs in multiple imported verses
- **THEN** the app lists those verses in canonical order with their references and snippets highlighting the matched word

#### Scenario: No search results
- **WHEN** the entered keyword matches no verse in the imported NWT
- **THEN** the app shows an empty-state message without contacting any network service

#### Scenario: Search without imported NWT
- **WHEN** the user enters a keyword before importing the NWT
- **THEN** the app shows the import prompt instead of search results

### Requirement: Persist the last reading position
The app SHALL store the last opened book, chapter, and selected verse locally and restore it on restart so the `Weiterlesen` card can continue there. The position SHALL NOT be uploaded or included in network requests. If the NWT is replaced and the stored position is no longer valid, the app SHALL fall back gracefully without errors.

#### Scenario: Restore reading position after restart
- **WHEN** the user reads Psalm chapter 37, closes the app, and reopens it
- **THEN** the Bible overview offers `Weiterlesen` for Psalm 37

#### Scenario: Stored position out of range
- **WHEN** a stored reading position cannot be resolved in the currently imported NWT
- **THEN** the app opens the Bible overview normally and omits or resets the invalid continue-reading card
