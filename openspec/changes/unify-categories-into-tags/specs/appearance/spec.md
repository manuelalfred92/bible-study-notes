# Spec Delta

## Purpose

Der gestaltete Dropdown-Listenkasten wird als einziger Kategorie-Filter
verwendet: Er listet alle bestehenden Kategorien (inklusive nutzererstellter)
mit Zählern; Verhalten und token-basierte Gestaltung bleiben unverändert.

## MODIFIED Requirements

### Requirement: In-app styled dropdown menus
Where a dropdown's open option list is visible, the app SHALL render it as an
in-app themed listbox instead of an OS-drawn native `<select>` popup. Trigger
and options SHALL use the shared control design and theme tokens (`--panel`,
`--line-strong`, `--shadow`, `--accent-soft`, `--accent-dark`) and support
pointer, keyboard, and accessible `combobox`/`listbox`/`option` semantics with
selection state. The single category filter below the note search SHALL use
this dropdown and SHALL list every existing category with its note count plus
the `Alle Kategorien` option.

#### Scenario: Category filter dropdown in dark design
- **WHEN** the user opens the category dropdown below the note search in dark design
- **THEN** the menu surface, option rows, hover cue, and selected state use dark theme tokens and no OS-drawn light popup appears

#### Scenario: Category dropdown lists all categories with counts
- **WHEN** the user opens the category dropdown and user-created categories exist
- **THEN** every existing category is listed with its note count, alongside the `Alle Kategorien` option

#### Scenario: Category dropdown matches the search field
- **WHEN** the category dropdown below the note search is rendered
- **THEN** its closed trigger has the same width and height as the search field, and its option rows share that height

#### Scenario: Keyboard and dismissal in dropdown
- **WHEN** the dropdown menu is open and the user presses arrow keys, Enter, Escape, or clicks outside
- **THEN** the active option moves, the chosen category is applied, or the menu closes and returns focus to the trigger