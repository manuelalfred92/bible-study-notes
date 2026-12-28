# Spec Delta

## Purpose

Macht das Bibelstellen-Lese-Overlay (Popup/Seitenleiste) verschiebbar und blendet
es nur im Notizen-Bereich ein.

## ADDED Requirements

### Requirement: Draggable reading overlay
The Bible-reference reading surface (phone popup / bottom sheet and desktop or
tablet sidebar) SHALL be movable by the user via a drag handle or drag on its
header, and SHALL keep a sensible position within the viewport.

#### Scenario: Drag the popup
- **WHEN** the user drags the reading popup header to a new position
- **THEN** the popup moves with the pointer and stays fully inside the viewport

### Requirement: Reading overlay only in notes
The Bible-reference reading overlay SHALL appear only while the user is in the
`Notizen` area (editing or viewing a note). It SHALL not appear in the `Bibel`
area, where reading happens in the dedicated Bible view.

#### Scenario: No overlay in Bible area
- **WHEN** the user opens a reference from the `Bibel` area
- **THEN** the reading overlay does not appear (the chapter renders in the Bible view instead)

#### Scenario: Overlay in notes
- **WHEN** the user taps a recognized reference inside a note
- **THEN** the reading overlay appears