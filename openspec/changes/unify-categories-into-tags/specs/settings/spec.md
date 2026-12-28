# Spec Delta

## Purpose

Entfernt die Standardkategorie-Einstellung, da neue Notizen ohne
Kategorie-Zuordnung starten; ein alter Einstellungswert wird beim Lesen
ignoriert.

## MODIFIED Requirements

### Requirement: Notizen & Editor settings
The `Notizen & Editor` group SHALL provide `Auswahl-Werkzeugleiste` (default
on), `Auf jw.org suchen (Google)` (default off), `Immer direkt öffnen`
(default off), a read-only `Suchbegriff` display of `site:jw.org + markierter
Text`, `Automatisch speichern` (default on), and `Vorschau vor jedem Import`
(default on). The group SHALL NOT provide a default-category setting for new
notes; new notes start without categories. A stored `defaultCategory` value
from an older version SHALL be ignored without crashing.

#### Scenario: Selection toolbar disabled
- **WHEN** the user switches `Auswahl-Werkzeugleiste` off and marks text
- **THEN** the app's custom selection toolbar does not appear and the external search action is unavailable

#### Scenario: Stale default category is ignored
- **WHEN** settings from an older version contain a `defaultCategory` value and the app starts
- **THEN** the app loads without errors, no default-category control is shown, and new notes start without categories