# Spec Delta

## Purpose

Passt die Zustandserhalt-, Tastatur- und Leerzustand-Anforderungen an den
einzigen Kategorie-Filter an; die App nennt das vereinte System „Kategorien".

## MODIFIED Requirements

### Requirement: Preserve work across layout and area changes
Changing viewport class through resize or orientation change, or switching
between main areas, SHALL preserve the selected note, current draft text,
active category filter, open reading reference, and scroll position where
applicable. The app SHALL NOT discard unsaved edits because of a layout change.

#### Scenario: Rotate tablet while editing
- **WHEN** the user edits a note on a tablet and rotates the device from landscape to portrait
- **THEN** the same note remains open with the edited text intact

#### Scenario: Return from Bible area to note
- **WHEN** the user switches from a note to the Bible area and back
- **THEN** the previously open note, its selection state, and its unsaved draft are still present

### Requirement: Soft keyboard and mobile editor navigation
On compact layouts, focusing the editor SHALL keep the active text area
visible above the on-screen keyboard, and the user SHALL be able to return from
the editor to the note list and reach the category filter without losing note
content.

#### Scenario: Open note on phone
- **WHEN** the user taps a note in the compact note list
- **THEN** the editor opens with a visible back control to return to the list

#### Scenario: Keyboard opens while typing
- **WHEN** the user focuses the note body on a phone and the on-screen keyboard appears
- **THEN** the editor resizes or scrolls so the caret remains visible

#### Scenario: Filter categories on phone
- **WHEN** the user opens the category filter in the compact layout
- **THEN** all existing categories, including user-created ones, are reachable without horizontal scrolling

### Requirement: Empty and selected states adapt to every layout
The app SHALL show a clear empty state when no note is selected or no notes
exist. The selected note, the active category filter selection, and the active
navigation item SHALL remain visually distinguishable in all layout classes,
using pointer hover cues on desktop and selected states on touch layouts.

#### Scenario: No notes exist
- **WHEN** the user starts with an empty data directory at any viewport width
- **THEN** the note list area shows an empty-state message with a way to create or paste a note

#### Scenario: Selected note on desktop
- **WHEN** the user selects a note in the desktop note list
- **THEN** the selected row is clearly highlighted and the editor shows that note