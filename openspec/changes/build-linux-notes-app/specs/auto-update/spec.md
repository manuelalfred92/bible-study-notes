# Spec Delta

## Purpose

Publish Linux AppImage builds on GitHub Releases and keep installed copies up to date automatically from signed release artifacts.

## ADDED Requirements

### Requirement: Publish Linux AppImage releases from CI
A version tag push SHALL trigger a pipeline that runs the test suite, builds the Linux x64 AppImage and signed updater metadata, verifies that no publication content is included, and publishes them to a GitHub Release for that tag. The release SHALL include the non-affiliation notice.

#### Scenario: Tagged release
- **WHEN** a maintainer pushes a tag such as `v0.1.0`
- **THEN** a GitHub Release is published containing the Linux AppImage, its update signature, and the updater manifest

#### Scenario: Failing tests block release
- **WHEN** the test suite fails for a tagged commit
- **THEN** no GitHub Release is published for that tag

### Requirement: Detect updates automatically
The app SHALL check the configured GitHub Releases update endpoint on startup and when the user chooses "Nach Updates suchen". It SHALL compare semantic versions, ignore older or equal versions, and display the current version. Offline or failed checks SHALL NOT block app usage or show intrusive errors.

#### Scenario: Newer version available
- **WHEN** the installed app is `0.1.0`, the device is online, and the latest release is `0.2.0`
- **THEN** the app reports that `0.2.0` is available with its release notes

#### Scenario: Already up to date
- **WHEN** the installed version equals or is newer than the latest release
- **THEN** the app reports that no update is needed

#### Scenario: Offline startup
- **WHEN** the app starts without network access
- **THEN** the app opens normally and the startup update check fails silently

### Requirement: Install only signed updates after confirmation
The app SHALL download the available update and verify its cryptographic signature against the embedded update public key. Installation and restart SHALL require explicit user confirmation and SHALL preserve all local notes, categories, and imported data. Unsigned, corrupt, or mismatched updates SHALL be rejected without modifying the installed app.

#### Scenario: Valid signed update
- **WHEN** a newer signed update is available and the user confirms installation and restart
- **THEN** the new AppImage replaces the installed version, the app restarts, and notes and imports remain intact

#### Scenario: Invalid signature
- **WHEN** the downloaded update fails signature verification
- **THEN** the app reports the failure and continues running the installed version

#### Scenario: Installation location not writable
- **WHEN** the app cannot replace its AppImage because the install directory is not writable
- **THEN** the app reports the problem and offers a link to the GitHub Release for manual download

### Requirement: Update checks contact only the release endpoint
Update checks and downloads SHALL contact only the configured GitHub Releases endpoints and SHALL NOT include user notes, imported contents, or authentication tokens in requests or in the packaged app.

#### Scenario: Update request contents
- **WHEN** the app checks for an update
- **THEN** the request targets the release manifest on GitHub and contains no user data and no embedded GitHub token
