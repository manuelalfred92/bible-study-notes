## ADDED Requirements

### Requirement: Installable Android app
The app SHALL build as a signed Android APK for `aarch64-linux-android`
and SHALL install and start on the target device (Pixel 4a, Android 13).
Dev and release builds SHALL use the same personal signing key so that a
new build installs over an existing one without data loss. The build
SHALL run from the committed Gradle project `src-tauri/gen/android`
without secrets in the repository.

#### Scenario: Fresh install and start
- **WHEN** the release APK is installed on the Pixel 4a for the first time
- **THEN** the app starts, creates its database in the app-private data directory, and shows the notes list

#### Scenario: Update installs over the existing app
- **WHEN** a newer APK signed with the same key is installed over an existing installation
- **THEN** the system accepts the update and the existing notes and settings remain usable

### Requirement: Picked files are readable on Android
On Android the system file picker returns `content://` URIs that the
standard file APIs cannot read. The app SHALL copy a picked file into the
app-private cache through the Android content resolver before parsing it,
SHALL leave the original file untouched, and SHALL remove import copies
again once they are no longer needed. Import SHALL then behave exactly as
on desktop (same validation, preview, and commit).

#### Scenario: Import NWT EPUB picked from storage
- **WHEN** the user picks a valid NWT EPUB through the Android file picker
- **THEN** the app copies it into its cache, validates it, and shows the import preview as on desktop

#### Scenario: Unreadable source is rejected cleanly
- **WHEN** the picked source cannot be read (for example a cloud provider URI without local access)
- **THEN** the app shows a German error message, imports nothing, and keeps existing data unchanged

#### Scenario: Cancelling the picker
- **WHEN** the user cancels the Android file picker
- **THEN** the dialog closes without an error and no data changes

### Requirement: Backup export writes through the save dialog
On Android the backup export SHALL write its file through the
`content://` URI returned by the save dialog (via the same bridge), and
the backup import SHALL read the picked backup through the same read
bridge. The exported backup content SHALL be identical to the desktop
format.

#### Scenario: Export to a user-chosen location
- **WHEN** the user exports a backup and picks a location through the Android save dialog
- **THEN** the backup file is written to that location in the desktop backup format and a success message names the note count

### Requirement: Desktop-only plugins are excluded on Android
The app SHALL NOT register `tauri-plugin-updater` or `tauri-plugin-process`
on Android. The update check SHALL NOT run on Android, and the update
section SHALL be hidden there. All other features SHALL remain available:
notes CRUD, rich-text editor, tags/categories, search, Bible reading with
NWT import and reference engine, MWB import, settings, and backup.

#### Scenario: Settings on Android
- **WHEN** the user opens the settings on Android
- **THEN** no update section or update status is shown

#### Scenario: Core features on Android
- **WHEN** the user creates, edits, tags, and deletes a note on Android and restarts the app
- **THEN** the note persists in the app-private database and all core features work offline

### Requirement: Mobile layout is active on Android
The app SHALL use its compact layout on Android (bottom navigation,
44-px touch targets) and SHALL remain usable in portrait orientation. The soft keyboard SHALL not make the editor
unusable.

#### Scenario: Portrait use on the target device
- **WHEN** the app runs on the Pixel 4a in portrait orientation
- **THEN** the compact layout with bottom navigation is shown and navigation targets are at least 44×44 px

#### Scenario: Writing with the soft keyboard
- **WHEN** the user writes a note while the soft keyboard is open
- **THEN** the editor stays reachable and the current text position remains visible

### Requirement: Back navigation stays in the app
On Android the back button/gesture SHALL navigate within the app: it
closes the topmost open layer (inline confirmations, dialogs, reading
surface, compact editor) or returns to the notes area, and SHALL exit
the app only when no layer remains to go back to.

#### Scenario: Back closes an open dialog
- **WHEN** a dialog (for example the save guard) is open and the user presses back
- **THEN** the dialog closes with "cancel" semantics and the app stays open

#### Scenario: Back exits only when nothing is open
- **WHEN** no dialog, reading surface, or compact editor is open, the notes area is active, and the user presses back
- **THEN** the app exits

### Requirement: System bars stay out of the way on Android
On Android the app SHALL hide the status bar and the navigation bar by
default (immersive mode), re-showing them only transiently while the
user swipes from a screen edge. The app content SHALL use the full
screen in every orientation.

#### Scenario: Bars hidden in normal use
- **WHEN** the app runs on the Pixel 4a
- **THEN** neither the status bar nor the navigation bar is drawn over the app content

#### Scenario: Editor controls are reachable
- **WHEN** the compact note editor is open on the Pixel 4a
- **THEN** its "back to list" control is fully visible, with no system bar over it

#### Scenario: Bars reappear on swipe
- **WHEN** the user swipes from a screen edge
- **THEN** the system bars reappear over the content transiently and hide again on their own

#### Scenario: Landscape tablet
- **WHEN** the app runs in landscape on the tablet
- **THEN** content uses the full screen including the left and right edges