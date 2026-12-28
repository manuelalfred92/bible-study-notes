# Spec Delta

## Purpose

Provide a well-structured, touch-friendly interface that adapts cleanly to phone, tablet, and desktop viewports and keeps navigation, reading surfaces, and long German text editing comfortable.

## ADDED Requirements

### Requirement: Layout classes for phone, tablet, and desktop
The app SHALL select a layout from the available viewport width: compact below 600 CSS pixels, medium from 600 to 1023 CSS pixels, and expanded from 1024 CSS pixels upward. The layout SHALL update live when the window is resized or the device orientation changes.

#### Scenario: Desktop expanded layout
- **WHEN** the app runs at a viewport width of 1280 CSS pixels
- **THEN** it shows the navigation sidebar, note list, and editor, plus the reading sidebar at the configured side when a reference is open

#### Scenario: Tablet medium layout
- **WHEN** the app runs at a viewport width of 768 CSS pixels
- **THEN** it shows the note list and editor side by side with categories and primary navigation reachable through a drawer or tab control

#### Scenario: Phone compact layout
- **WHEN** the app runs at a viewport width of 390 CSS pixels
- **THEN** it shows one pane at a time with a back control in the editor and a bottom navigation bar for the main areas

### Requirement: Primary navigation in every layout
The app SHALL expose the main areas `Notizen`, `Bibel`, `Import`, and `Einstellungen`. On compact layouts these SHALL be reachable through a bottom navigation bar; on medium layouts through a drawer or tab strip; on expanded layouts through the primary sidebar.

#### Scenario: Switch areas on phone
- **WHEN** the user taps `Bibel` in the phone bottom navigation
- **THEN** the Bible area opens and the `Bibel` tab is marked active

#### Scenario: Open settings on desktop
- **WHEN** the user selects `Einstellungen` in the desktop sidebar
- **THEN** the settings area opens and the selected note and editor draft remain preserved for returning

### Requirement: Collapsible primary sidebar on expanded layouts
On expanded layouts the primary sidebar SHALL be collapsible to a narrow icon rail (about 60 CSS pixels) through an accessible German toggle (`Navigation einklappen` / `Navigation ausklappen`). In collapsed state all main areas SHALL remain reachable by icon with descriptive `aria-label` and `title`, while text labels are only visually hidden. The freed width SHALL go to the note list and editor (and to an open reading sidebar), and the collapsed state SHALL persist across restarts.

#### Scenario: Collapse the desktop sidebar
- **WHEN** the user activates `Navigation einklappen` at 1440 CSS pixels width
- **THEN** the sidebar shrinks to the icon rail, navigation labels are hidden visually, the active area stays marked, and the list/editor widen accordingly

#### Scenario: Restore and persist the sidebar state
- **WHEN** the user activates `Navigation ausklappen`, or reopens the app after collapsing the sidebar
- **THEN** the sidebar is expanded again, or starts collapsed with the same icon rail and toggle

### Requirement: Preserve work across layout and area changes
Changing viewport class through resize or orientation change, or switching between main areas, SHALL preserve the selected note, current draft text, active category, open reading reference, and scroll position where applicable. The app SHALL NOT discard unsaved edits because of a layout change.

#### Scenario: Rotate tablet while editing
- **WHEN** the user edits a note on a tablet and rotates the device from landscape to portrait
- **THEN** the same note remains open with the edited text intact

#### Scenario: Return from Bible area to note
- **WHEN** the user switches from a note to the Bible area and back
- **THEN** the previously open note, its selection state, and its unsaved draft are still present

### Requirement: Touch-friendly controls and readable text
Interactive controls SHALL have a touch target of at least 44 by 44 CSS pixels on compact and medium layouts. Body and editor text SHALL be at least 16 CSS pixels on compact layouts to avoid unwanted input zoom. Icon-only buttons SHALL have accessible German labels, focus states SHALL be visible for keyboard use, and layouts SHALL avoid hover-only affordances.

#### Scenario: Tap targets on phone
- **WHEN** the compact layout is rendered
- **THEN** every tappable button, tab, list row, chapter cell, and verse cell meets the 44 by 44 CSS pixel minimum

#### Scenario: Screen reader labels
- **WHEN** an icon-only control such as the back button or selection toolbar action receives accessibility focus
- **THEN** it exposes a descriptive German label

### Requirement: Adaptive editor and readable line length
The note editor SHALL use the available space without horizontal overflow: long words SHALL wrap, paragraphs SHALL remain readable with a constrained maximum line length on expanded layouts, and the toolbar SHALL remain reachable on compact layouts without covering the caret.

#### Scenario: Long German word on phone
- **WHEN** a note contains a long unbroken word at 390 CSS pixels width
- **THEN** the word wraps inside the editor and the page does not scroll horizontally

#### Scenario: Desktop line length
- **WHEN** a note is edited at 1440 CSS pixels width
- **THEN** the editor constrains the text column to a readable maximum width rather than stretching lines across the entire window

### Requirement: Soft keyboard and mobile editor navigation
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

### Requirement: Popup and sidebar reading surfaces
Activating a Bible reference in a note SHALL open the verse text either in a compact popup/bottom sheet or in a reading sidebar according to the user's configured `Öffnen in` mode. In `Automatisch`, compact layouts SHALL use a popup, while tablet landscape and expanded layouts SHALL use a sidebar. Sidebar position (left/right) and width SHALL follow the user's settings.

#### Scenario: Reference opened on phone
- **WHEN** a note reference is activated on a 390 CSS pixel wide layout in automatic mode
- **THEN** the verse text appears in a bottom sheet above the editor with a close control and outside-tap dismissal

#### Scenario: Reference opened on desktop
- **WHEN** a note reference is activated on a 1440 CSS pixel wide layout in automatic mode
- **THEN** the verse text appears in a reading sidebar next to the editor while the note remains editable

#### Scenario: Forced popup mode on desktop
- **WHEN** the user configures `Öffnen in` as `Popup` and activates a reference on desktop
- **THEN** the verse text opens in a popup instead of a sidebar

#### Scenario: Sidebar placed on the left
- **WHEN** the user configures `Links` for the sidebar position and opens a reference on desktop
- **THEN** the reading sidebar appears on the left of the editor at the configured width

### Requirement: Reading sidebar resizing and dismissal
The reading sidebar SHALL support the configured width within a bounded range, and it SHALL be dismissible by its close control or `Escape`. Opening another reference SHALL update the sidebar without closing the note editor.

#### Scenario: Adjust sidebar width
- **WHEN** the user changes the sidebar width setting
- **THEN** the open reading sidebar updates its width and the editor keeps at least its minimum usable width

#### Scenario: Close reading sidebar
- **WHEN** the reading sidebar is open and the user presses `Escape`
- **THEN** the sidebar closes and focus returns to the note editor

### Requirement: Empty and selected states adapt to every layout
The app SHALL show a clear empty state when no note is selected or no notes exist. The selected note, active category, and active navigation item SHALL remain visually distinguishable in all layout classes, using pointer hover cues on desktop and selected states on touch layouts.

#### Scenario: No notes exist
- **WHEN** the user starts with an empty data directory at any viewport width
- **THEN** the note list area shows an empty-state message with a way to create or paste a note

#### Scenario: Selected note on desktop
- **WHEN** the user selects a note in the desktop note list
- **THEN** the selected row is clearly highlighted and the editor shows that note
