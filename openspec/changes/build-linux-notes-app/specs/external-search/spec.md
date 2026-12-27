# Spec Delta

## Purpose

Let users optionally look up words they marked in a note through a Google search restricted to `jw.org`, opened only in the system's default browser after an explicit user action, while keeping the app itself offline, private, and free of any embedded or scraped web content.

## ADDED Requirements

### Requirement: External search is opt-in in Settings
The app SHALL provide a Settings toggle `Auf jw.org suchen (Google)`. It SHALL be off by default. While the option is off, the selection toolbar and any other surface SHALL NOT offer an external jw.org search action and no request to Google or jw.org SHALL be made. Enabling or disabling the option SHALL take effect immediately and persist across restarts.

#### Scenario: Default state
- **WHEN** the app starts with a fresh data directory
- **THEN** `Auf jw.org suchen (Google)` is off and marking text in a note shows only the local copy action, not `Auf jw.org suchen`

#### Scenario: Enable the option
- **WHEN** the user turns `Auf jw.org suchen (Google)` on in Settings and marks text in a note
- **THEN** the selection toolbar offers `Auf jw.org suchen` alongside `Kopieren`

#### Scenario: Disable the option
- **WHEN** the user turns `Auf jw.org suchen (Google)` off again
- **THEN** the action disappears from the selection toolbar immediately and remains hidden after restart

### Requirement: Selection action works only on marked text
When the option is enabled, selecting non-empty text in a note editor SHALL show `Auf jw.org suchen` in the selection toolbar together with the copy action. The action SHALL operate only on the currently marked text, SHALL trim surrounding whitespace, SHALL collapse line breaks and repeated spaces to single spaces, and SHALL be unavailable when the selection is empty. Selecting text SHALL NOT itself trigger a search or dialog.

#### Scenario: Mark a word
- **WHEN** the user marks `eine Hoffnung` in a note
- **THEN** the selection toolbar appears with `Kopieren` and `Auf jw.org suchen`, and no search has started yet

#### Scenario: Mark a multi-line passage
- **WHEN** the user marks text spanning two paragraphs with leading and trailing spaces
- **THEN** the search query uses the trimmed text with line breaks replaced by single spaces

#### Scenario: Empty selection
- **WHEN** the user collapses the text selection
- **THEN** the selection toolbar disappears and no external search can be started without a selection

#### Scenario: Selection toolbar hidden
- **WHEN** the selection toolbar is disabled in Settings
- **THEN** marking text shows no external search action, regardless of the external search toggle

### Requirement: Confirmation before handing off to the browser
By default, activating `Auf jw.org suchen` SHALL open a confirmation before any browser handoff. It SHALL show the query `site:jw.org <markierter Text>`, a notice that the marked text is sent to Google and the default browser opens, and that jw.org content is neither stored nor fetched automatically. It SHALL offer `Abbrechen` and `Im Browser öffnen`, plus an `Immer direkt im Browser öffnen` option.

#### Scenario: First search shows confirmation
- **WHEN** the user activates `Auf jw.org suchen` for `eine Hoffnung` and `Immer direkt öffnen` is off
- **THEN** the confirmation shows the heading `Im Browser suchen?`, the subtitle `Externe Google-Suche auf www.jw.org`, the query `site:jw.org eine Hoffnung`, and `Abbrechen`, `Im Browser öffnen`, and `Immer direkt im Browser öffnen`, and no browser is opened yet

#### Scenario: Cancel confirmation
- **WHEN** the user chooses `Abbrechen` in the confirmation
- **THEN** no browser opens, no network request is made, and the marked text remains selected in the note

#### Scenario: Confirm without always-open option
- **WHEN** the user leaves `Immer direkt im Browser öffnen` unchecked and chooses `Im Browser öffnen`
- **THEN** the browser opens with the search query and the next activation shows the confirmation again

### Requirement: Direct open setting
When `Immer direkt öffnen` is enabled, either in Settings or via `Immer direkt im Browser öffnen` in the confirmation, activating `Auf jw.org suchen` SHALL open the browser immediately without showing the confirmation. The setting SHALL persist and can be turned off in Settings at any time.

#### Scenario: Confirm with always-open option
- **WHEN** the user checks `Immer direkt im Browser öffnen` and chooses `Im Browser öffnen`
- **THEN** the browser opens with the search query and subsequent uses of the action open the browser directly without the confirmation

#### Scenario: Direct open enabled in Settings
- **WHEN** `Immer direkt öffnen` is on and the user activates `Auf jw.org suchen`
- **THEN** the browser opens immediately without showing the confirmation

### Requirement: Open only the system browser with a Google query restricted to jw.org
Upon confirmed activation or direct open, the app SHALL pass the query `site:jw.org <bereinigter markierter Text>` to the operating system's default browser as a Google search URL using HTTPS (`https://www.google.com/search?q=...`, UTF-8, percent-encoded). The app SHALL NOT add tracking parameters or user identifiers. The app SHALL NOT open an embedded browser, webview, in-app page, or preview of the results, and SHALL NOT fetch, parse, cache, or store Google or jw.org content itself.

#### Scenario: Generated search URL
- **WHEN** the marked text is `eine Hoffnung`
- **THEN** the URL handed to the system browser targets `https://www.google.com/search?q=` with the query `site:jw.org eine Hoffnung` correctly percent-encoded

#### Scenario: Special characters in selected text
- **WHEN** the marked text contains German umlauts, `ß`, quotes, `&`, or `+`
- **THEN** the query is preserved through UTF-8 percent-encoding and the resulting search is not corrupted or split into extra parameters

#### Scenario: No embedded web content
- **WHEN** the external search is used
- **THEN** the app opens only the system browser and displays no Google or jw.org page inside the app window

### Requirement: App makes no automatic external requests for search
No selected text, query, or search result SHALL be sent anywhere except the single operating-system browser handoff triggered by an explicit user action. The app SHALL NOT perform background searches, preload search suggestions, or send marked text to any other service. If the browser cannot be opened, the app SHALL show an error message and leave the note and selection unchanged.

#### Scenario: Selection without activation
- **WHEN** the user marks and unmarks text several times without activating `Auf jw.org suchen`
- **THEN** the app makes no request to Google or jw.org and opens no browser

#### Scenario: Browser cannot be opened
- **WHEN** the system reports that no default browser is available or opening fails
- **THEN** the app shows a clear error message, keeps the note unchanged, and does not retry through another service

### Requirement: Privacy and settings disclosure
The Settings area SHALL explain what the toggle does, that marked text is sent to Google and the system browser opens only on explicit activation, that the app otherwise stays offline, and that queries are not stored as history. It SHALL show the query pattern `site:jw.org + markierter Text` read-only, the `Immer direkt öffnen` toggle, and label the feature as an external Google search, not a jw.org integration.

#### Scenario: Settings disclosure visible
- **WHEN** the user opens the external search settings
- **THEN** the screen shows the toggle, the direct-open toggle, the query pattern `site:jw.org + markierter Text`, and the privacy notice about sending marked text to Google

#### Scenario: No search history stored
- **WHEN** the user performs an external search and later reopens the app
- **THEN** the app has not stored the query or search results in notes, settings, or backups

### Requirement: Link-out only, no jw.org integration
The external search feature SHALL be a plain browser link-out only. It SHALL NOT embed, frame, proxy, mirror, download, or redistribute jw.org or Google content, SHALL NOT access jw.org programmatically, and SHALL NOT present the feature as an official jw.org service or imply affiliation with Watch Tower. Branding, labels, and disclosures SHALL use neutral wording.

#### Scenario: No integration assets or endpoints
- **WHEN** the application package and network calls are inspected
- **THEN** the package contains no jw.org content or embedded browser engine for search, and the only network-capable actions are the optional GitHub update check and the operating-system browser handoff
