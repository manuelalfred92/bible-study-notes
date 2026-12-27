# Spec Delta

## Purpose

Publish Linux AppImage builds on GitHub Releases and keep installed copies up to date from signed release artifacts while keeping update checks optional, transparent, and free of user content.

## ADDED Requirements

### Requirement: Publish Linux AppImage releases from CI
A version tag push SHALL trigger a pipeline that runs the test suite, verifies content cleanliness, builds the Linux x64 AppImage and signed updater metadata, and publishes them to a GitHub Release for that tag. The release SHALL include the Linux AppImage, its updater signature, the updater manifest, and the neutral non-affiliation notice. Versions in project metadata SHALL stay in sync with the tag.

#### Scenario: Tagged release
- **WHEN** a maintainer pushes a tag such as `v0.1.0`
- **THEN** a GitHub Release is published containing the Linux AppImage, its update signature, and the updater manifest

#### Scenario: Failing tests block release
- **WHEN** the test suite or content-cleanliness check fails for a tagged commit
- **THEN** no GitHub Release is published for that tag

#### Scenario: Version mismatch blocks release
- **WHEN** the tag version does not match the version in `package.json`, `Cargo.toml`, and `tauri.conf.json`
- **THEN** the release pipeline fails before publishing

### Requirement: Detect updates automatically when enabled
The app SHALL check the configured GitHub Releases update endpoint on startup when `Automatisch nach Updates suchen` is enabled (default on) and when the user chooses `Nach Updates suchen` in Settings → Updates. It SHALL compare semantic versions and report the current version. Offline or failed checks SHALL NOT block app usage; when automatic checks are disabled, no startup check SHALL run.

#### Scenario: Newer version available
- **WHEN** the installed app is `0.1.0`, the device is online, and the latest release is `0.2.0`
- **THEN** the app reports that `0.2.0` is available with its release notes

#### Scenario: Already up to date
- **WHEN** the installed version equals or is newer than the latest release
- **THEN** the app reports that no update is needed

#### Scenario: Offline startup
- **WHEN** the app starts without network access
- **THEN** the app opens normally and the startup update check fails silently while manual checks show a non-blocking message

#### Scenario: Automatic checks disabled
- **WHEN** the user switches `Automatisch nach Updates suchen` off and restarts the app
- **THEN** the app makes no startup update request

### Requirement: Install only signed updates after confirmation
The app SHALL verify an available update's cryptographic signature against the embedded update public key before installation. Installation and restart SHALL require explicit user confirmation and SHALL preserve all local notes, categories, settings, and imported data. Unsigned, corrupt, or mismatched updates SHALL be rejected without modifying the installed app. If installation is cancelled, the current version keeps running unchanged.

#### Scenario: Valid signed update
- **WHEN** a newer signed update is available and the user confirms installation and restart
- **THEN** the new AppImage replaces the installed version, the app restarts, and notes and imports remain intact

#### Scenario: Invalid signature
- **WHEN** the downloaded update fails signature verification
- **THEN** the app reports the failure and continues running the installed version

#### Scenario: Cancel update installation
- **WHEN** the user declines the install/restart confirmation
- **THEN** the installed version continues running and local data is unchanged

#### Scenario: Installation location not writable
- **WHEN** the app cannot replace its AppImage because the install directory is not writable
- **THEN** the app reports the problem and offers a link to the GitHub Release for manual download

### Requirement: Update checks contact only the release endpoint
Update checks and downloads SHALL contact only the configured GitHub Releases endpoints over HTTPS and SHALL NOT include user notes, imported content, search queries, or authentication tokens in requests or in the packaged app. The update request endpoint SHALL be the configured release manifest URL (`https://github.com/trstnjmn/bible-study-notes/releases/latest/download/latest.json`). Update components SHALL keep the signing public key embedded and the private signing key only in CI secrets.

#### Scenario: Update request contents
- **WHEN** the app checks for an update
- **THEN** the request targets the GitHub release manifest and contains no user data and no embedded GitHub token

#### Scenario: Private signing key absent from package
- **WHEN** the packaged AppImage and repository files are inspected
- **THEN** they contain only the update public key and no private signing key or password
