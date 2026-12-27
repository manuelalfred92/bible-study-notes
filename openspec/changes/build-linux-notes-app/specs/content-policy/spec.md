# Spec Delta

## Purpose

Keep the app free of third-party publication content and respect the personal, non-commercial use boundary of jw.org materials while the software itself is publicly distributed and remains a local-first, privacy-respecting tool.

## ADDED Requirements

### Requirement: Ship no publication content
The repository, application package, and release artifacts SHALL NOT contain JW publication texts, EPUB/RTF/JWPUB files, publication images, a prebuilt Bible database, or copies of the local `Examples/` directory. Test fixtures SHALL be synthetic and self-authored, README examples and mockups SHALL use placeholder text only, and `Examples/` SHALL be ignored by Git.

#### Scenario: Clean repository and release artifact
- **WHEN** the project is built and packaged
- **THEN** the package contains no `Examples/` files, no NWT EPUB or converted Bible database, and no publication text or images

#### Scenario: Content guard blocks forbidden files
- **WHEN** a tracked file or staged bundle contains `Examples/`, `.epub`, `.rtf`, `.jwpub`, or a generated Bible database
- **THEN** the release/content check fails before a release can be published

#### Scenario: Synthetic fixtures only
- **WHEN** the test suite exercises EPUB parsers
- **THEN** it uses generated archives containing self-authored placeholder text and no real publication extracts

### Requirement: Do not access jw.org automatically
The app SHALL NOT download, crawl, scrape, prefetch, embed, or otherwise access content from jw.org. The app SHALL NOT include an embedded browser/webview for jw.org content. All publication content SHALL enter the app only because the user explicitly selects a local file or pastes text. The only optional external search behavior is the plain system-browser link-out defined by the external-search specification, initiated only by an explicit user action after the user enables it.

#### Scenario: Network activity on startup
- **WHEN** the user starts the app with automatic update checks off and performs no explicit external search or update action
- **THEN** the app makes no network request to jw.org, Google, or any other service

#### Scenario: Background content fetching
- **WHEN** the app runs, imports files, opens lookups, or browses the Bible area
- **THEN** it performs no network fetch of jw.org or publication content and uses only local data

#### Scenario: External search is link-out only
- **WHEN** the user confirms an external search on marked text
- **THEN** the app only hands a Google search URL to the system browser and does not fetch, parse, cache, or embed Google or jw.org response content

### Requirement: Store personal data locally and collect no telemetry
Notes, categories, imported workbook notes, settings, reading state, and the local Bible database SHALL be stored only in the app's local data directory. The app SHALL NOT include telemetry, analytics, crash reporting that uploads content, or cloud upload of user content. The only automatic network request SHALL be the optional GitHub Releases update check.

#### Scenario: Offline use
- **WHEN** the device has no network connection
- **THEN** notes, imports, lookups, Bible reading, local exports, and settings remain fully functional

#### Scenario: No telemetry
- **WHEN** a packet capture is taken during normal editing, importing, and backup export without an update check or external search
- **THEN** no user content or analytics request leaves the device

#### Scenario: External search disclosure
- **WHEN** the user enables and uses external search
- **THEN** only the marked query text is handed to the system browser for Google, as disclosed in Settings and the confirmation, and the app stores no search history

### Requirement: Exclude raw source files and Bible data from portable exports
Exports SHALL contain user notes, categories, and app settings, but SHALL NOT contain original imported EPUB files or the local Bible database. Restoring a backup on a new installation SHALL therefore require re-importing the NWT EPUB for Bible lookup. Original EPUB files SHALL NOT be redistributed by the app.

#### Scenario: Backup file inspection
- **WHEN** the user exports a `.bnotes` backup
- **THEN** the backup contains notes, categories, and settings but no NWT database, no source EPUB file, and no extracted original publication file

#### Scenario: Restore on new device
- **WHEN** the user imports a backup on an empty installation
- **THEN** all notes are restored and Bible lookups prompt for the user to import the NWT EPUB again

### Requirement: Neutral branding and non-affiliation notice
The app name, icon, README, Settings `Über` section, and release description SHALL NOT use JW trademarks or official logos as identity. They SHALL state that the project is unofficial and not affiliated with or endorsed by Watch Tower / Jehovas Zeugen. Descriptive terms such as `NWT`, `Arbeitsheft`, and `Kongress` SHALL describe user content only, and external search SHALL be labeled as an external Google search on www.jw.org.

#### Scenario: Release metadata and app identity
- **WHEN** a release is published or the user opens `Über`
- **THEN** the name, description, icon, and assets use neutral branding and include the non-affiliation notice

### Requirement: Personal, non-commercial use disclosures
README and in-app privacy/data information SHALL explain that users obtain publications themselves, that the app processes imports locally for personal study and does not publish or redistribute JW content, that exports are personal, that the app is free and non-commercial, and that jw.org terms may change.

#### Scenario: User-facing compliance information
- **WHEN** a user reads the README or the `Daten & Datenschutz` / `Über` information
- **THEN** the personal-use boundary (no redistribution of imported content), local-only processing, no-affiliation statement, free non-commercial status, external search disclosure, changing jw.org terms, and no-bundled-content policy are explained in plain German

#### Scenario: No commercial use of jw.org content
- **WHEN** release assets or the application package are inspected
- **THEN** they contain no paid content, no bundled jw.org publication material, and no feature that sells or redistributes jw.org content
