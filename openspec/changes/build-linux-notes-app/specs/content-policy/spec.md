# Spec Delta

## Purpose

Keep the app free of third-party publication content and respect the personal, non-commercial use boundary of jw.org materials while the software itself is publicly distributed.

## ADDED Requirements

### Requirement: Ship no publication content
The repository, application package, and release artifacts SHALL NOT contain JW publication texts, EPUB/RTF/JWPUB files, publication images, a prebuilt Bible database, or copies of the local `Examples/` directory. Test fixtures SHALL be synthetic and self-authored.

#### Scenario: Clean repository and release artifact
- **WHEN** the project is built and packaged
- **THEN** the package contains no `Examples/` files, no NWT EPUB or converted Bible database, and no publication text or images

### Requirement: Do not access jw.org
The app SHALL NOT download, crawl, scrape, or otherwise access content from jw.org. All publication content SHALL enter the app only because the user explicitly selects a local file or pastes text.

#### Scenario: Network traffic on startup
- **WHEN** the user starts the app and performs no update check
- **THEN** the app makes no request to jw.org and no publication is downloaded

### Requirement: Store personal data locally
Notes, categories, imported publications, and the local Bible database SHALL be stored only in the app's local data directory. The app SHALL NOT include telemetry, analytics, or cloud upload of user content.

#### Scenario: Offline use
- **WHEN** the device has no network connection
- **THEN** notes, imports, lookups, and local exports remain fully functional

### Requirement: Exclude raw source files and Bible data from portable exports
Exports SHALL contain user notes, categories, and app settings, but SHALL NOT contain the original imported EPUB files or the local Bible database. Restoring a backup on a new installation SHALL therefore require re-importing the NWT EPUB for Bible lookup.

#### Scenario: Backup file inspection
- **WHEN** the user exports a `.bnotes` backup
- **THEN** the backup contains notes and categories but no NWT database and no original imported EPUB source file

### Requirement: Neutral branding
The app name, icon, README, and release description SHALL NOT use JW trademarks or official logos and SHALL state that the project is unofficial and not affiliated with Watch Tower.

#### Scenario: Release metadata
- **WHEN** a release is published
- **THEN** its name, description, and assets use neutral branding and include the non-affiliation notice
