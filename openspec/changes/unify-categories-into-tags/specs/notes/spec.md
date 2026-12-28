# Spec Delta

## Purpose

Vereinigt Kategorien und Tags zu einem Ordnungssystem: Die festen Kategorien
werden zu normalen Kategorien (intern bleiben sie Tags), es bleibt genau ein
Filter, und die App nennt das System überall „Kategorien".

## REMOVED Requirements

### Requirement: Organize notes by category
**Reason**: Die drei festen Kategorien, die eindeutige Kategorie-Zuordnung je
Notiz und die Standardkategorie-Einstellung werden durch das vereinte
Kategorie-System ersetzt: eine Notiz kann mehrere Kategorien tragen, es gibt
genau einen Filter, und die App nennt das System „Kategorien". Siehe die
geänderte Anforderung „User-defined tags" und die neue Migrations-Anforderung.
**Migration**: Migration v4 legt die drei Kategorien `Allgemein`,
`Arbeitsheft`, `Kongress` als Seed-Kategorien an und weist jeder bestehenden
Notiz ihre bisherige Kategorie als Kategorie zu; es gehen keine Daten verloren.

## MODIFIED Requirements

### Requirement: User-defined tags
The app SHALL present one unified organization system, labeled `Kategorien`
everywhere in the German user interface (filter trigger and option list,
management dialog, editor row, note cards, confirmations); the underlying
storage remains the existing tag implementation. Users SHALL be able to create,
rename, and delete categories, and every note SHALL carry any number of
categories. The note list SHALL provide exactly one organization filter — the
category filter — listing every existing category with its note count plus an
`Alle Kategorien` option; it SHALL combine with the search field. Categories
SHALL persist across app restarts. New notes SHALL start without any category.

#### Scenario: Create and assign a category
- **WHEN** the user creates a category `Studie` and assigns it to a note
- **THEN** the note shows the category and appears when filtering for `Studie`

#### Scenario: Delete a category
- **WHEN** the user deletes a category that is assigned to notes
- **THEN** the category is removed from those notes and no longer offered in the filter

#### Scenario: One filter only
- **WHEN** the note list is shown
- **THEN** exactly one category filter is visible, its trigger reads `Alle Kategorien` while no filter is active, and no second category or tag filter remains

#### Scenario: New note starts without categories
- **WHEN** the user creates a new note
- **THEN** the note has no category until one is assigned in the editor

### Requirement: Delete notes by tag
The app SHALL let users delete only the notes that carry a chosen category,
after an explicit confirmation that names the category and the number of
affected notes. The control that starts this flow SHALL be labeled `Notizen mit
Kategorie löschen`.

#### Scenario: Delete by category
- **WHEN** the user chooses `Notizen mit Kategorie löschen`, selects `Studie`, and confirms
- **THEN** only notes carrying `Studie` are removed and other notes remain

## ADDED Requirements

### Requirement: Migrate legacy categories into the unified system
The app SHALL migrate legacy fixed categories into the unified system exactly
once and idempotently across restarts, without altering note titles or bodies:
it creates the seed categories `Allgemein`, `Arbeitsheft`, and `Kongress`
(reusing an existing category with the same normalized name instead of
duplicating it), assigns every existing note the category matching its former
fixed category, and removes the fixed category storage.

#### Scenario: Existing note keeps its category
- **WHEN** a database from an older version contains a note with category `Kongress` and the app migrates it
- **THEN** the note carries the category `Kongress` afterwards and the fixed category storage is gone

#### Scenario: Migration does not run twice
- **WHEN** the app is restarted after a successful migration
- **THEN** no duplicate categories are created and no migration errors occur

#### Scenario: Existing same-name category is reused
- **WHEN** a user already created a category whose name normalizes to `kongress` and the migration runs
- **THEN** the existing category receives the former `Kongress` notes and no second category is created

#### Scenario: Fresh installation has seed categories
- **WHEN** the app starts with an empty data directory
- **THEN** the categories `Allgemein`, `Arbeitsheft`, and `Kongress` exist and are offered in the filter