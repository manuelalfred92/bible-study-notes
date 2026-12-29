# Spec Delta

## Purpose

Bringt die Mobile-Layout-Regeln (Issues #27/#28-Kontext) in Einklang: im
Querformat verhält sich die App auf Mobilgeräten wie im Hochformat —
Notizspalte verbirgt sich bei ausgewählter Notiz, die Bibel nutzt die volle
Breite, die Navigation sitzt immer unten. Desktop bekommt zusätzlich einen
Toggle für die Notizspalte.

## ADDED Requirements

### Requirement: Notes column hides in mobile landscape
On mobile devices in landscape orientation the notes column SHALL behave as
it does in portrait: when a note is selected, the notes column is hidden and
the editor or reading surface uses the full width; when no note is selected,
the notes list is shown at full width. The behavior SHALL NOT depend on the
viewport width crossing the desktop breakpoints.

#### Scenario: Selected note in landscape
- **WHEN** a user on a mobile device in landscape selects a note
- **THEN** the notes column is hidden and the note editor uses the full width

#### Scenario: No selection in landscape
- **WHEN** a user on a mobile device in landscape deselects the note (back)
- **THEN** the notes list is shown at full width

#### Scenario: Desktop window is unaffected
- **WHEN** a desktop window is narrow enough to hit a compact breakpoint but runs on a desktop platform
- **THEN** the desktop layout rules apply, not the mobile-landscape rules

### Requirement: Bottom navigation on mobile in both orientations
On mobile devices the primary navigation bar SHALL be anchored at the bottom
in both portrait and landscape orientation. The portrait behavior SHALL NOT
change.

#### Scenario: Landscape keeps the nav at the bottom
- **WHEN** a mobile device rotates to landscape
- **THEN** the primary navigation remains a bottom bar (not a side strip or top strip)

#### Scenario: Portrait unchanged
- **WHEN** a mobile device is in portrait
- **THEN** the primary navigation is the same bottom bar as before

### Requirement: Bible uses full width on mobile
In the Bible area on mobile devices, in both orientations, the Bible content
SHALL use the full available width without a notes column or sidebar
reserving space.

#### Scenario: Chapter grid spans the screen in landscape
- **WHEN** a user on a mobile device opens a book in the Bible area in landscape
- **THEN** the chapter grid spans the full width of the device

### Requirement: Desktop toggle for the notes column
On desktop (expanded layout) the user SHALL be able to collapse and re-open
the notes column with a toggle control, independently of the existing primary
sidebar collapse. The toggle state SHALL persist across app restarts.

#### Scenario: Collapse the notes column
- **WHEN** a desktop user activates the notes-column toggle
- **THEN** the notes column collapses and the editor/reading surface uses the freed width

#### Scenario: Re-open the notes column
- **WHEN** the user activates the toggle again
- **THEN** the notes column re-appears with its previous width constraints

#### Scenario: State persists
- **WHEN** the user restarts the app after collapsing
- **THEN** the notes column starts collapsed