# Spec Delta

## Purpose

Give users one organized, searchable place to configure appearance, Bible reference behavior, editor and selection behavior, imports, updates, data and privacy, and app information, with changes applied immediately and persisted locally.

## ADDED Requirements

### Requirement: Grouped settings area
The app SHALL provide a Settings area with the groups `Darstellung`, `Bibelstellen`, `Notizen & Editor`, `Import`, `Updates`, `Daten & Datenschutz`, and `Über`. On compact layouts the groups SHALL be reachable as a scrollable list of sections with the content below or as navigable subpages; on expanded layouts they SHALL appear in a Settings navigation sidebar beside the active group. A `Zurück zu den Notizen` control SHALL return to the note area while preserving the open note and draft.

#### Scenario: Open a settings group on desktop
- **WHEN** the user selects `Einstellungen` and then `Bibelstellen` in the desktop sidebar
- **THEN** the Bibelstellen settings are shown and the group is marked active

#### Scenario: Reach all groups on phone
- **WHEN** the user opens `Einstellungen` on a 390 CSS pixel wide layout
- **THEN** all seven groups are reachable by touch and no setting row overflows horizontally

#### Scenario: Return without losing work
- **WHEN** the user opens Settings from an edited note and chooses `Zurück zu den Notizen`
- **THEN** the note and its draft are unchanged

### Requirement: Search settings
The Settings area SHALL provide a search field `Einstellung suchen`. Typing SHALL filter across setting titles and descriptions while preserving group context. Selecting a result SHALL open the corresponding group and bring the matching setting into view. When nothing matches, the app SHALL show an empty state without hiding the search field.

#### Scenario: Find a setting
- **WHEN** the user types `Tippfehler` into `Einstellung suchen`
- **THEN** the matching `Tippfehler-Vorschläge` row is listed and selecting it opens the `Bibelstellen` group at that row

#### Scenario: No matching setting
- **WHEN** the user types `xyz` into `Einstellung suchen`
- **THEN** an empty-state message appears and the search field remains editable

### Requirement: Settings apply immediately and persist
Every setting change SHALL apply to the running app immediately without restart, SHALL be saved locally, and SHALL survive app restarts. Settings SHALL be validated; invalid or corrupted stored values SHALL fall back to documented defaults or be rejected without crashing, and settings from older schema versions SHALL be migrated safely.

#### Scenario: Immediate and persistent change
- **WHEN** the user changes a setting and restarts the app
- **THEN** the changed value is still active after restart

#### Scenario: Corrupted stored value
- **WHEN** a stored setting contains an invalid value such as an unsupported trigger length or an out-of-range sidebar width
- **THEN** the app uses the valid default or nearest allowed value and remains usable

### Requirement: Bibelstellen reading and insertion preferences
The `Bibelstellen` group SHALL offer `Öffnen in` (`Automatisch` default, `Seitenleiste`, `Popup`), `Position der Seitenleiste` (`Rechts` default, `Links`), a bounded `Breite der Seitenleiste` slider (default 312 px), `Standard beim Einfügen` (`Nur Bibelstelle`, `Stelle + Zitat` default, `Jedes Mal fragen`), `Zitat-Stil` (`Zitatblock` default, `Kursiv`, `Eigener Absatz`), and `Referenz-Format` (`Kurz` default, `Lang`) which applies only to new insertions.

#### Scenario: Configure sidebar position and width
- **WHEN** the user selects `Links` and sets the sidebar width to a value within the allowed range
- **THEN** the next reference opened in the sidebar appears on the left with that width and the editor keeps a minimum usable width

#### Scenario: Sidebar width is bounded
- **WHEN** the user drags the width slider to an extreme value
- **THEN** the stored width stays within the allowed minimum and maximum and the displayed pixel value matches the applied width

#### Scenario: Insertion preference
- **WHEN** the user selects `Nur Bibelstelle` as `Standard beim Einfügen` and inserts a reference
- **THEN** only the reference is inserted and the quote checkbox is unchecked by default

#### Scenario: Reference format changes only new insertions
- **WHEN** the user switches `Referenz-Format` from `Kurz` to `Lang`
- **THEN** references already present in notes keep their wording and the next inserted reference uses the full book name

### Requirement: Bibelstellen detection and highlight preferences
The `Bibelstellen` group SHALL offer `Bibelstellen im Text markieren` (default on), `Bei eindeutigem Treffer direkt weiter` (default on), `Tippfehler-Vorschläge` (default on), `Vorschläge ab` (`3` default, `4`, `5` letters before the picker opens), and `Nur ganze Wörter erkennen` (default on). Each control SHALL explain its effect in one short description. Changes SHALL apply to subsequent detection without rewriting existing note text.

#### Scenario: Unique match setting
- **WHEN** `Bei eindeutigem Treffer direkt weiter` is off and the user types a unique book prefix
- **THEN** the picker waits at the single-book step before showing chapters

#### Scenario: Trigger length setting
- **WHEN** `Vorschläge ab` is set to `4` and the user types a three-letter book prefix
- **THEN** the picker does not open until four matching letters have been typed

#### Scenario: Whole-word recognition toggle
- **WHEN** the user switches `Nur ganze Wörter erkennen` off or on
- **THEN** subsequent reference detection in edited notes follows the new setting without modifying the note text

#### Scenario: Highlight inline references toggle
- **WHEN** the user switches `Bibelstellen im Text markieren` off
- **THEN** recognized references in notes appear as plain text and do not open a reading surface when activated

### Requirement: Darstellung settings
The `Darstellung` group SHALL provide design mode (`Hell`, `Dunkel`, `System`), the color scheme selector opening classic palettes and the custom color picker, font size, font family (`System`, sans-serif, serif), and line spacing (`Eng`, `Normal` default, `Weit`). It SHALL preview the chosen color scheme in light and dark, and font size SHALL not reduce compact-layout body or editor text below 16 CSS pixels.

#### Scenario: Change design and color scheme
- **WHEN** the user selects `Dunkel` and `Klassisch Gold`
- **THEN** the app immediately switches to the dark gold tokens across all surfaces and keeps the choice after restart

#### Scenario: Typography changes apply to notes and Bible
- **WHEN** the user changes font size, font family, and line spacing
- **THEN** note and Bible text update immediately while compact-layout text stays at least 16 CSS pixels

### Requirement: Notizen & Editor settings
The `Notizen & Editor` group SHALL provide `Auswahl-Werkzeugleiste` (default on), `Auf jw.org suchen (Google)` (default off), `Immer direkt öffnen` (default off), a read-only `Suchbegriff` display of `site:jw.org + markierter Text`, `Automatisch speichern` (default on), `Standardkategorie für neue Notizen` (`Allgemein` default, `Arbeitsheft`, `Kongress`), and `Vorschau vor jedem Import` (default on).

#### Scenario: Selection toolbar disabled
- **WHEN** the user switches `Auswahl-Werkzeugleiste` off and marks text
- **THEN** the app's custom selection toolbar does not appear and the external search action is unavailable

#### Scenario: Default category for new notes
- **WHEN** the user sets `Standardkategorie für neue Notizen` to `Kongress` and creates a note without choosing a category
- **THEN** the new note is assigned to `Kongress`

### Requirement: Explicit save when autosave is off
When `Automatisch speichern` is off, the editor SHALL show an unsaved indicator and save only via a visible save action or `Ctrl+S`/`Cmd+S`. Navigating away or closing a note with unsaved edits SHALL prompt to save, discard, or cancel. When autosave is on, edits SHALL be saved automatically.

#### Scenario: Autosave off requires explicit save
- **WHEN** the user turns `Automatisch speichern` off, edits a note, and closes the note without saving
- **THEN** the app warns about unsaved changes and offers to save, discard, or cancel

### Requirement: Import settings
The `Import` group SHALL show the local content status (whether the NWT is imported and when it was imported, and the date of the last workbook import) and provide actions `NWT importieren`, `Arbeitsheft importieren`, and `Text einfügen`. It SHALL include the `Vorschau vor jedem Import` setting. Disabling the preview SHALL NOT allow an import without explicit confirmation; the app then shows at least a compact confirmation summary of file type and detected scope before committing.

#### Scenario: Import status shown
- **WHEN** the user has imported the NWT and opens the `Import` group
- **THEN** the group reports that the NWT is ready and shows the import date

#### Scenario: Preview disabled still confirms
- **WHEN** `Vorschau vor jedem Import` is off and the user selects a workbook EPUB
- **THEN** the app shows a compact confirmation with detected file type and weekly-section count before any note is created

#### Scenario: Start import from Settings
- **WHEN** the user chooses `NWT importieren` in Settings
- **THEN** the NWT file picker and import flow open and return to Settings or to the import result afterward

### Requirement: Updates settings
The `Updates` group SHALL display the current app version, the `Automatisch nach Updates suchen` toggle (default on), and a manual `Nach Updates suchen` action with status feedback (checking, up to date, update available with version, or check failed). Update availability and installation SHALL follow the auto-update specification; failed checks SHALL not block the app.

#### Scenario: Manual update check
- **WHEN** the user chooses `Nach Updates suchen` while online
- **THEN** the app shows a checking state and then either reports the up-to-date version or presents the available update

#### Scenario: Automatic check disabled
- **WHEN** the user switches `Automatisch nach Updates suchen` off and restarts the app
- **THEN** the app does not perform a startup update check and manual checks remain available

### Requirement: Daten & Datenschutz settings
The `Daten & Datenschutz` group SHALL show local storage information (such as note count and whether a local Bible database exists) and actions to export a `.bnotes` backup, import a backup, export notes as Markdown, and delete all local app data. It SHALL summarize local-only storage, no telemetry, GitHub-only update checks, and opt-in external search.

#### Scenario: Backup action
- **WHEN** the user chooses backup export in `Daten & Datenschutz`
- **THEN** the `.bnotes` export flow opens and excludes the local Bible database and original EPUB files

#### Scenario: Privacy overview visible
- **WHEN** the user opens `Daten & Datenschutz`
- **THEN** the local-only storage, no-telemetry, update-only network access, and opt-in external search disclosures are visible

### Requirement: Delete all local data requires confirmation
Deleting all local data SHALL require explicit confirmation explaining that notes, settings, workbook notes, the local Bible database, and reading state are removed. Cancelling SHALL leave all data unchanged; confirming SHALL remove the data and return the app to a fresh state requiring NWT import.

#### Scenario: Delete all data with confirmation
- **WHEN** the user chooses to delete all local data and confirms
- **THEN** notes, settings, imported workbook notes, the local Bible database, and reading state are removed and the app returns to a fresh state requiring NWT import

#### Scenario: Cancel delete all data
- **WHEN** the user chooses to delete all local data and cancels the confirmation
- **THEN** no notes, settings, or imported data are deleted

### Requirement: Über section
The `Über` group SHALL show the app name `Bible Study Notes`, the version, license information, a link to the project repository, and a clear non-affiliation notice stating that the app is not affiliated with or endorsed by Watch Tower / Jehovas Zeugen. It SHALL NOT display official JW logos or trademarks as app identity.

#### Scenario: About shows non-affiliation notice
- **WHEN** the user opens `Über`
- **THEN** the version, license, repository link, and clear non-affiliation notice are visible
