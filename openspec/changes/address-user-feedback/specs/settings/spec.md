# Spec Delta

## Purpose

Präzisiert das Zurücksetzen aller Daten (Rückfrage zur Bibel) und korrigiert die
Navigation über das Einstellungen-Icon.

## ADDED Requirements

### Requirement: Ask about Bible when deleting all data
When the user triggers `Alle Daten löschen`, the confirmation SHALL first ask
whether the local Bible database should be deleted as well, and SHALL only remove
the Bible when the user confirms that option; notes and settings are removed
either way per the existing flow.

#### Scenario: Keep the Bible
- **WHEN** the user deletes all data and answers `Nein` to deleting the Bible
- **THEN** notes and settings are cleared but the imported Bible remains usable

### Requirement: Settings icon navigation
The settings icon in the app header SHALL navigate to the `Einstellungen` area,
and from there the user SHALL be able to return to `Notizen`; the icon SHALL not
leave the user on an unrelated screen.

#### Scenario: Open and leave settings
- **WHEN** the user taps the settings icon and then `Zurück zu den Notizen`
- **THEN** the settings area opens and the user lands back on the note list