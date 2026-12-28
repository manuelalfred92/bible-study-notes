# Spec Delta

## Purpose

Die „Weiterlesen"-Karte im Bibel-Bereich nutzt die aktuelle Akzentfarbe statt einer
festen grünen Fläche.

## ADDED Requirements

### Requirement: Continue-reading card uses accent color
The continue-reading ("Weiterlesen") card in the Bible area SHALL be rendered with
the currently selected accent color (from the chosen color scheme or custom
accent), in both light and dark mode, instead of a fixed green surface. Contrast
protection SHALL keep the card text readable.

#### Scenario: Accent color applied
- **WHEN** the user selects the `Blau` color scheme and opens the Bible area
- **THEN** the continue-reading card uses a blue surface derived from the accent color

#### Scenario: Dark mode readable
- **WHEN** the app is in dark mode with any scheme
- **THEN** the continue-reading card text keeps sufficient contrast against its surface