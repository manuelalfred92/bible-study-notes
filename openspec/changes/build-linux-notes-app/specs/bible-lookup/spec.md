# Spec Delta

## Purpose

Recognize German Bible references in note text, help users insert references and optional verse text through a guided picker, suggest corrections for misspelled book names without changing text automatically, and show matching New World Translation (NWT) verse text from the locally imported Bible without network access.

## ADDED Requirements

### Requirement: Recognize German book names and abbreviations
The app SHALL recognize all 66 German Bible book names, standard abbreviations, and common aliases regardless of letter case, optional periods, and numbered-book spacing such as `1. Mose`, `1Mo`, and `1 Mo`. By default, book names SHALL match only as whole words so that letters inside ordinary words are not treated as references.

#### Scenario: Full book name
- **WHEN** a note contains `Johannes 3:16`
- **THEN** the app recognizes it as Johannes chapter 3 verse 16

#### Scenario: Abbreviation and numbered book
- **WHEN** a note contains `1Mo 1,1`, `1. Mose 1:1`, and `Ps 23`
- **THEN** the app recognizes 1. Mose chapter 1 verse 1 and Psalm chapter 23 and displays the recognized references with their formatted book names

#### Scenario: Case-insensitive matching
- **WHEN** a note contains `RÖMER 8:28` or `römer 8:28`
- **THEN** the app recognizes Römer chapter 8 verse 28

#### Scenario: Whole-word matching avoids word fragments
- **WHEN** a note contains `Johannisbeere 3` and whole-word recognition is enabled
- **THEN** the app does not treat the letters `Joh` inside `Johannisbeere` as a book reference

### Requirement: Support German reference formats
The app SHALL recognize references with colon or comma between chapter and verse, verse ranges separated by hyphen or en dash, verse lists separated by comma or period, chapter-only references, and multiple references separated by semicolon or line breaks. It SHALL resolve ranges and lists into every included verse in reading order.

#### Scenario: Verse with comma
- **WHEN** a note contains `Joh 3,16`
- **THEN** the app resolves Johannes chapter 3 verse 16

#### Scenario: Range
- **WHEN** a note contains `Römer 8:28-30` or `Römer 8:28–30`
- **THEN** the app resolves Römer chapter 8 verses 28, 29, and 30

#### Scenario: Verse list
- **WHEN** a note contains `Joh 3:16.17`
- **THEN** the app resolves Johannes chapter 3 verses 16 and 17

#### Scenario: Multiple references
- **WHEN** a note contains `Psalm 23; Johannes 3:16`
- **THEN** the app recognizes both references and keeps them in the order they appear

#### Scenario: Chapter only
- **WHEN** a note contains `Psalm 23` without a verse number
- **THEN** the app recognizes the whole chapter and shows its verses in the reading surface

### Requirement: Reject false positives and out-of-range references
The app SHALL NOT treat ordinary prose, book names without a chapter number, unknown book names, or chapter and verse numbers outside the imported Bible as recognized Bible references.

#### Scenario: Common word without chapter
- **WHEN** a note contains `Der Richter kam heute`
- **THEN** the app does not show a Bible reading for `Richter`

#### Scenario: Out-of-range verse
- **WHEN** a note contains `Johannes 99:1`
- **THEN** the app does not recognize it as a valid reference and does not open a reading surface

#### Scenario: Partially invalid range
- **WHEN** a note contains a range whose end verse does not exist in the chapter
- **THEN** the app does not recognize the range as a valid reference

### Requirement: Typo suggestions for book names are suggestion-only
When typo suggestions are enabled, the app SHALL recognize a small spelling deviation in a book name followed by a chapter/verse pattern and offer the nearest valid book name as a textual suggestion. The app SHALL NEVER automatically correct, replace, or rewrite the user's text without an explicit action. Accepting a suggestion SHALL replace only the misspelled reference span with the formatted reference; ignoring or dismissing it SHALL leave the text unchanged.

#### Scenario: Offer a suggestion
- **WHEN** a note contains `Johaness 3,16`
- **THEN** the app shows a non-intrusive suggestion such as `Meintest du Johannes 3:16?` with `Übernehmen` and `Ignorieren` actions

#### Scenario: Suggestion is never applied automatically
- **WHEN** the user continues typing, saves the note, closes it, and reopens it without choosing `Übernehmen`
- **THEN** the note still contains `Johaness 3,16` unchanged and no automatic replacement has occurred

#### Scenario: Accept a suggestion
- **WHEN** the user chooses `Übernehmen` for the suggestion `Johannes 3:16`
- **THEN** only `Johaness 3,16` is replaced by `Johannes 3:16` and the surrounding text is unchanged

#### Scenario: Ignore a suggestion
- **WHEN** the user chooses `Ignorieren`
- **THEN** the suggestion closes and the text remains unchanged

#### Scenario: Suggestions disabled
- **WHEN** `Tippfehler-Vorschläge` is switched off and a note contains `Johaness 3,16`
- **THEN** the app shows no typo suggestion

### Requirement: Guided reference picker while typing
When the user types a book-name prefix at the caret, the app SHALL open a reference picker at the configured trigger length (3 default, 4, or 5). The picker SHALL match book names and aliases by prefix, case-insensitively. Several matches SHALL show a book list; a unique match SHALL continue directly to chapters when `Bei eindeutigem Treffer direkt weiter` is on, otherwise show the single book to confirm.

#### Scenario: Ambiguous prefix on phone
- **WHEN** the user types `Joh` at the caret
- **THEN** the picker opens with a book list containing Johannes, 1. Johannes, 2. Johannes, and 3. Johannes with chapter counts, and does not insert anything yet

#### Scenario: Unique prefix with direct continuation
- **WHEN** the user types `Psa`, exactly Psalm matches, and `Bei eindeutigem Treffer direkt weiter` is enabled
- **THEN** the picker opens the chapter grid for Psalm with chapters 1 to 150 without an intermediate book confirmation

#### Scenario: Unique prefix without direct continuation
- **WHEN** the user types `Psa`, exactly Psalm matches, and `Bei eindeutigem Treffer direkt weiter` is disabled
- **THEN** the picker shows Psalm as the single match and waits for the user to continue to the chapter grid

#### Scenario: Trigger length blocks early popup
- **WHEN** the trigger length is set to 5 and the user has typed only `Joh`
- **THEN** the picker does not open until the fifth matching letter is typed

### Requirement: Select chapters and verses in the picker
The picker SHALL show every chapter of the chosen book, then every verse of the chosen chapter. Tapping a verse SHALL select one verse; dragging across verse numbers SHALL select a contiguous range in either direction. It SHALL show a live summary (`Psalm 37:10–12 · 3 Verse`), allow going back, dismiss without inserting, and on confirm replace only the typed trigger fragment with the formatted reference.

#### Scenario: Select a single verse
- **WHEN** the user chooses Psalm chapter 37 and taps verse 10
- **THEN** the summary shows `Psalm 37:10 · 1 Vers` and the primary action inserts that reference

#### Scenario: Select a range by dragging
- **WHEN** the user chooses Psalm chapter 37 and drags from verse 10 to verse 12 (or from 12 to 10)
- **THEN** verses 10, 11, and 12 are selected, the summary shows `Psalm 37:10–12 · 3 Verse`, and the primary action is labeled with that reference

#### Scenario: Change the chapter before inserting
- **WHEN** the user opens the chapter grid from the verse grid and chooses another chapter
- **THEN** the verse grid shows the verses of the new chapter and the previous verse selection is cleared

#### Scenario: Dismiss the picker
- **WHEN** the user dismisses the picker while `Psa` is typed
- **THEN** the picker closes, `Psa` remains in the note, and no reference is inserted

#### Scenario: Confirm replaces trigger only
- **WHEN** the note reads `Beim Lesen von Psa fällt mir auf` and the user inserts `Psalm 37:10–12`
- **THEN** the note reads `Beim Lesen von Psalm 37:10–12 fällt mir auf` and no duplicated fragment remains

### Requirement: Insertion always includes the reference
Inserting a reference SHALL always place a formatted Bible reference into the note. The preference `Standard beim Einfügen` SHALL offer `Nur Bibelstelle`, `Stelle + Zitat` (default), and `Jedes Mal fragen`. Verse text SHALL be inserted only when selected by the preference or a manual override and only from the locally imported NWT. `Referenz-Format` (`Kurz` default, e.g. `Ps 37:10`, or `Lang`, e.g. `Psalm 37:10`) SHALL apply only to newly inserted references.

#### Scenario: Insert reference only
- **WHEN** `Standard beim Einfügen` is `Nur Bibelstelle` and the user inserts `Psalm 37:10–12`
- **THEN** the note receives only the formatted reference and no verse text

#### Scenario: Ask on every insertion
- **WHEN** `Standard beim Einfügen` is `Jedes Mal fragen`
- **THEN** the app asks before insertion whether verse text should be added as a quote

#### Scenario: Manual override of the quote option
- **WHEN** the default is `Nur Bibelstelle` and the user enables `Vers-Text als Zitat einfügen` in the picker before confirming
- **THEN** the reference and the verse quote are both inserted

#### Scenario: Reference format applies to new insertions
- **WHEN** `Referenz-Format` is `Kurz` and the user inserts Psalm 37:10–12
- **THEN** the inserted reference reads `Ps 37:10–12`; existing references already in the note keep their previous spelling

#### Scenario: Missing NWT during insertion
- **WHEN** the NWT has not been imported and the user inserts a reference with quote enabled
- **THEN** the app shows a prompt to import the NWT EPUB, inserts no invented verse text, and still inserts the reference

### Requirement: Insert verse text as a structured quote
When verse text is inserted with the quote option, the app SHALL store it as structured quote content associated with its reference and translation (`NWT`), using the configured `Zitat-Stil` (`Zitatblock` default, `Kursiv`, or `Eigener Absatz`). The user SHALL be able to edit or remove the quote while the surrounding note remains intact.

#### Scenario: Insert reference with quote
- **WHEN** `Standard beim Einfügen` is `Stelle + Zitat`, `Zitat-Stil` is `Zitatblock`, the NWT is imported, and the user inserts `Psalm 37:10–12`
- **THEN** the note receives the formatted reference followed by a visually distinct quote block containing the NWT text of Psalm 37:10–12 with the reference caption and translation label

#### Scenario: Quote style setting
- **WHEN** the user selects the quote style `Kursiv` or `Eigener Absatz` instead of `Zitatblock`
- **THEN** newly inserted verse text is rendered in that style while still remaining associated with its reference and translation

#### Scenario: Edit and remove quote content
- **WHEN** the user edits the text inside an inserted quote or deletes the quote block
- **THEN** the note saves the change without affecting the rest of the note or turning the quote caption into raw markup

### Requirement: Recognized references open in the configured reading surface
Recognized references in note text SHALL be rendered with distinct inline styling and SHALL be clickable/tappable when `Bibelstellen im Text markieren` is on. Activating one SHALL open the matching NWT text in the surface chosen by `Öffnen in`. The active reference SHALL be highlighted while its surface is open, and opening another SHALL update the surface without closing the note.

#### Scenario: Open a reference from a note on phone
- **WHEN** the user taps the inline reference `Psalm 37:10` on a 390 CSS pixel wide layout in automatic mode
- **THEN** a bottom sheet opens with the reference, the local NWT text, and a close control, and the inline reference is visually highlighted

#### Scenario: Open a reference from a note on desktop
- **WHEN** the user clicks the inline reference `Johannes 3:16` on a 1440 CSS pixel wide layout in automatic mode
- **THEN** a reading sidebar opens next to the editor with the NWT text while the note stays editable

#### Scenario: Forced popup mode on desktop
- **WHEN** `Öffnen in` is `Popup` and the user activates a reference on desktop
- **THEN** the verse text opens in a popup instead of the sidebar

#### Scenario: Multiple references in one note
- **WHEN** a note contains `Psalm 37:10` and `Johannes 3:16` and the reading surface is open for one of them
- **THEN** both references remain individually styled and clickable, the active one is highlighted, and the surface indicates the position among the note's references (for example `1 von 2 Bibelstellen`)

#### Scenario: Opening another reference updates the surface
- **WHEN** the reading surface is open for the first reference in a note and the user activates another inline reference
- **THEN** the same surface updates to the new reference and stays open

#### Scenario: Close the reading surface
- **WHEN** the user closes the popup/sidebar, taps outside the bottom sheet, or presses `Escape`
- **THEN** the reading surface closes, the active highlight is removed, and focus returns to the note editor

### Requirement: Reading surface placement follows settings
In `Automatisch`, compact layouts SHALL use a popup/bottom sheet and tablet landscape and expanded layouts SHALL use a reading sidebar. `Popup` SHALL use a popup in every layout; `Seitenleiste` SHALL use a sidebar on tablet landscape and expanded layouts and a side sheet overlay from the configured side on compact layouts. Sidebar position (`Links`/`Rechts`) and width SHALL follow Settings, and the editor SHALL keep a usable minimum width.

#### Scenario: Tablet landscape automatic mode
- **WHEN** the user activates a reference on a tablet in landscape orientation in automatic mode
- **THEN** the verse text opens in a reading sidebar next to the editor

#### Scenario: Sidebar on the left
- **WHEN** `Position der Seitenleiste` is `Links` and the user opens a reference in the sidebar
- **THEN** the reading sidebar appears on the left of the editor at the configured width

#### Scenario: Forced sidebar on phone
- **WHEN** `Öffnen in` is `Seitenleiste` and the user activates a reference on a 390 CSS pixel wide layout
- **THEN** the verse text opens as a side sheet overlay from the configured side without replacing the note

#### Scenario: Sidebar width follows settings
- **WHEN** the user changes the sidebar width setting while a reading sidebar is open
- **THEN** the sidebar updates its width and the editor keeps a usable minimum width

### Requirement: Reading surface offers chapter navigation and quote insertion
The reading surface SHALL show the reference, the resolved NWT verse text, and the book/chapter context. It SHALL let the user move to the previous or next chapter and insert the verse text as a quote into the active note. Inserting from the reading surface SHALL NOT duplicate the already present inline reference.

#### Scenario: Insert quote from the reading surface
- **WHEN** the reading surface is open for the inline reference `Psalm 37:10` and the user chooses `Vers-Text als Zitat einfügen`
- **THEN** a structured quote block with the NWT text is inserted into the active note while the inline reference remains in place

#### Scenario: Move to the next chapter
- **WHEN** the reading surface shows Psalm chapter 37 and the user chooses the next-chapter control
- **THEN** the surface shows Psalm chapter 38 and indicates the chapter change

#### Scenario: Insert from reading surface without NWT
- **WHEN** the NWT has not been imported and a reference is activated
- **THEN** the reading surface shows a prompt with an action to open the NWT import instead of verse text, and offers no quote insertion

### Requirement: Inline reference rendering can be disabled
When `Bibelstellen im Text markieren` is switched off, recognized references SHALL be displayed as ordinary text without highlighting and SHALL NOT open a reading surface when tapped or clicked. The guided picker and manual insertion SHALL remain available. Switching the option back on SHALL restore inline highlighting and activation.

#### Scenario: Toggle highlighting off and on
- **WHEN** the user switches `Bibelstellen im Text markieren` off
- **THEN** references in the note appear as plain text, tapping `Psalm 37:10` opens no reading surface, and switching the option on again makes the reference clickable and highlighted

### Requirement: Display text only from locally imported NWT
The app SHALL resolve verse text solely from the NWT database previously imported by the user and SHALL NOT fetch Bible text from the network. If the NWT has not been imported, the app SHALL show a prompt to import the NWT EPUB instead of verse text. All lookups SHALL work offline.

#### Scenario: Bible not yet imported
- **WHEN** a note contains `Joh 3:16` and no NWT EPUB has been imported
- **THEN** the reading surface and picker show a prompt to import the NWT EPUB and no verse text

#### Scenario: Offline lookup
- **WHEN** the device has no network connection and the NWT EPUB was imported
- **THEN** recognized references still resolve to the local NWT verse text
