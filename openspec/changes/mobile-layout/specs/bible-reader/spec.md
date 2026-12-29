# Spec Delta

## Purpose

Macht das Kapitel-Raster der Bibel kompakter und breitenadaptiv (Issue #27):
kleinere Kapitel-Buttons, mehr Spalten bei mehr Breite, auf Touch-Geräten
bleiben die Buttons gut antippbar.

## ADDED Requirements

### Requirement: Compact adaptive chapter grid
The chapter grid SHALL render chapter buttons in a compact size and SHALL
adapt the number of columns to the available width: more columns on wider
screens, fewer on narrow screens, so that long chapter lists (e.g. 116 or
176 chapters) stay compact instead of forming long rows of oversized
buttons. On touch devices the chapter buttons SHALL remain comfortably
tappable.

#### Scenario: Wide screen shows more columns
- **WHEN** the chapter view of a book with many chapters is shown on a wide desktop window
- **THEN** the grid uses more, compact columns than on a narrow window

#### Scenario: Narrow screen stacks fewer columns
- **WHEN** the same view is shown on a phone
- **THEN** the columns reduce so that each button stays large enough to tap

#### Scenario: Tap targets on touch devices
- **WHEN** the chapter grid is rendered on a touch device
- **THEN** every chapter button meets a comfortable minimum touch size