# Spec Delta

## Purpose

Lässt Einstellungen-Zeilen auf schmalen Screens (Phone) sauber stapeln:
passt ein Steuerelement nicht neben Titel und Beschreibung, rutscht es in
einer zweiten Zeile in voller Breite unter den Text — statt wie bisher
auseinandergequetscht und zeichenweise umgebrochen.

## ADDED Requirements

### Requirement: Setting rows stack on narrow screens
On narrow screens (phone breakpoint), a settings row whose control does not
fit beside the title and description SHALL stack the control below the text
at full width. Rows with a short control (e.g. a toggle) SHALL stay on a
single line. Short values and segment labels SHALL NOT break character by
character.

#### Scenario: Custom color row stacks
- **WHEN** the "Eigene Farbe" row is rendered on a phone
- **THEN** the title and description occupy the first line and the color control sits below at full width, with the description text unwrapped

#### Scenario: Slider row stacks with its value
- **WHEN** the "Breite der Seitenleiste" row is rendered on a phone
- **THEN** the slider and its pixel value form one full-width line below the title, and the value stays on one piece (e.g. "31 px", never "3/1/p/x")

#### Scenario: Segmented control stays legible
- **WHEN** the "Vorschläge ab" row with segment labels is rendered on a phone
- **THEN** the segments lay out legibly and no label breaks inside a word

#### Scenario: Toggle rows stay single-line
- **WHEN** a row with only a title, description, and toggle is rendered on a phone
- **THEN** the row remains a single line with the toggle at the end

#### Scenario: Desktop layout unchanged
- **WHEN** the same rows are rendered on a desktop window
- **THEN** they keep the existing single-line arrangement