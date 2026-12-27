# Spec Delta

## Purpose

Provide a well-structured, touch-friendly interface that adapts cleanly to phone, tablet, and desktop viewports and remains comfortable for long German text editing.

## ADDED Requirements

### Requirement: Layout classes for phone, tablet, and desktop
The app SHALL select a layout from the available viewport width: compact below 600 CSS pixels, medium from 600 to 1023 CSS pixels, and expanded from 1024 CSS pixels upward. The layout SHALL update live when the window is resized or the device orientation changes.

#### Scenario: Desktop expanded layout
- **WHEN** the app runs at a viewport width of 1280 CSS pixels
- **THEN** it shows three panes: category sidebar, note list, and the editor with reading card

#### Scenario: Tablet medium layout
- **WHEN** the app runs at a viewport width of 768 CSS pixels
- **THEN** it shows the note list and editor side by side and keeps categories reachable through a drawer or tab control

#### Scenario: Phone compact layout
- **WHEN** the app runs at a viewport width of 390 CSS pixels
- **THEN** it shows one pane at a time with clear navigation between the note list and the editor

### Requirement: Preserve work across layout changes
Changing viewport class through resize or orientation change SHALL preserve the selected note, the current draft text, and the active category. The app SHALL NOT discard unsaved edits because of a layout change.

#### Scenario: Rotate tablet while editing
- **WHEN** the user edits a note on a tablet and rotates the device from landscape to portrait
- **THEN** the same note remains open with the edited text intact

### Requirement: Touch-friendly controls and readable text
Interactive controls SHALL have a touch target of at least 44 by 44 CSS pixels on compact and medium layouts. Body and editor text SHALL be at least 16 CSS pixels on compact layouts to avoid unwanted input zoom. Icon-only buttons SHALL have accessible labels.

#### Scenario: Tap targets on phone
- **WHEN** the compact layout is rendered
- **THEN** every tappable button, tab, and list row meets the 44 by 44 CSS pixel minimum

#### Scenario: Screen reader labels
- **WHEN** an icon-only control such as the back button receives accessibility focus
- **THEN** it exposes a descriptive German label

### Requirement: Adaptive editor and reading card
The note editor SHALL use the available space without horizontal overflow: long words SHALL wrap, paragraphs SHALL remain readable with comfortable line length on desktop, and the reading card SHALL remain at the top of the note view on all layout classes. On compact layouts the reading card SHALL be collapsible but SHALL still expose the recognized reference and verse text when expanded.

#### Scenario: Long German word on phone
- **WHEN** a note contains a long unbroken word at 390 CSS pixels width
- **THEN** the word wraps inside the editor and the page does not scroll horizontally

#### Scenario: Compact reading card
- **WHEN** a note with a valid reference is opened on a phone
- **THEN** the reading card appears at the top, allows toggling its text area, and shows the reference and NWT verse text when expanded

#### Scenario: Desktop line length
- **WHEN** a note is edited at 1440 CSS pixels width
- **THEN** the editor constrains the text column to a readable maximum width rather than stretching lines across the entire window

### Requirement: Soft keyboard and mobile navigation
On compact layouts, focusing the editor SHALL keep the active text area visible above the on-screen keyboard, and the user SHALL be able to return from the editor to the note list and reach category filtering without losing note content.

#### Scenario: Open note on phone
- **WHEN** the user taps a note in the compact note list
- **THEN** the editor opens with a visible back control to return to the list

#### Scenario: Keyboard opens while typing
- **WHEN** the user focuses the note body on a phone and the on-screen keyboard appears
- **THEN** the editor resizes or scrolls so the caret remains visible

#### Scenario: Filter categories on phone
- **WHEN** the user opens the category filter in the compact layout
- **THEN** all three categories are reachable without horizontal scrolling

### Requirement: Empty and selected states adapt to every layout
The app SHALL show a clear empty state when no note is selected or no notes exist. The selected note and active category SHALL remain visually distinguishable in all layout classes, using pointer hover cues on desktop and pressed/selected states on touch layouts.

#### Scenario: No notes exist
- **WHEN** the user starts with an empty data directory at any viewport width
- **THEN** the note list area shows an empty-state message with a way to create or paste a note

#### Scenario: Selected note on desktop
- **WHEN** the user selects a note in the desktop note list
- **THEN** the selected row is clearly highlighted and the editor shows that note
