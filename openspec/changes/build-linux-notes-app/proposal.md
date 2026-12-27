# Proposal

## Why

German-speaking Bible students need a private, offline notes app that supports rich-text notes, recognizes Bible references while typing, and shows the German New World Translation (NWT) text immediately. Study material such as the meeting workbook and convention program must be importable into notes without shipping or redistributing any JW content. A dedicated Bible reading area lets users read and navigate the locally imported NWT without opening a note. The first deliverable is a testable Linux desktop AppImage; the app is distributed as free software on GitHub and keeps itself up to date.

## What Changes

- Bootstrap a cross-platform-ready desktop codebase with **Tauri 2 (Rust core) and Svelte 5 + TypeScript UI**, targeting a Linux x64 **AppImage** first.
- Store rich-text notes, categories, settings, reading state, and the local Bible in SQLite: `Allgemein`, `Arbeitsheft`, `Kongress`.
- Require the user to import the German NWT (`nwt_X.epub`) manually on first run; validate and preview it before converting it on-device into a local Bible database.
- Provide WYSIWYG rich-text notes (bold, italic, underline, lists, inline Bible references, quote blocks) and text selection actions including copy and an optional external Google search on jw.org.
- Recognize German Bible references in note text (e.g. `Joh 3,16`, `Johannes 3:16`, `1. Mose 1:1`, `Psalm 23`, ranges and lists), offer inline tip suggestions for small book-name typos without auto-correcting, and provide a guided picker: type three or more letters, choose a book when ambiguous (or continue directly on a unique match), choose a chapter from a number grid, then tap or drag-select verses to insert the reference and optionally the verse text as a quote.
- Make recognized references in notes clickable/tappable to open the matching NWT text in a phone popup/bottom sheet or a tablet-landscape/desktop reading sidebar, configurable in Settings.
- Provide a dedicated **Bibel** area with book/chapter navigation, continue-reading, local search, chapter reading, and verse selection with “In Notiz einfügen”.
- Support light, dark, and system themes plus six classic color schemes and a custom accent color picker, applied across all layouts and components.
- Support manual EPUB import for the meeting workbook (`MWB`) with a preview and selectable weekly sections, creating editable `Arbeitsheft` notes; plain-text paste remains the fallback for publications without EPUB.
- Add a Settings area covering Darstellung, Bibelstellen, Notizen & Editor, Import, Updates, Daten & Datenschutz, and Über, including opt-in external search settings.
- Export and import user data via a versioned `.bnotes` backup and Markdown; raw imported EPUB source files and the local Bible database are excluded from exports.
- Ship no JW content in the repository, build artifacts, tests, mockups, or releases; ignore `Examples/` locally and use only synthetic test fixtures.
- Design an adaptive, touch-friendly UI for **desktop, tablet, and phone** viewport classes, even though the first packaged target is Linux desktop.
- Publish Linux builds through GitHub Releases and add signed auto-updates via the Tauri updater (automatic update check, user-confirmed install and restart).

## Capabilities

### New Capabilities

- `notes`: Create, edit, delete, search, and locally persist rich-text notes with categories, inline references, quote blocks, and selection actions.
- `bible-lookup`: Recognize German Bible references and typo suggestions, guide reference selection, insert references/quotes, and display matching NWT text in configured popup/sidebar reading surfaces.
- `bible-reader`: Read and navigate the locally imported NWT in a dedicated Bible area with continue-reading, search, chapter view, and verse actions.
- `appearance`: Light/dark/system themes, classic color schemes, custom accent colors, and typography settings applied consistently across the app.
- `external-search`: Optional selected-text Google search on `jw.org` opened only in the system browser after explicit user action, with settings and privacy disclosures.
- `settings`: A grouped, persistent, searchable settings area for appearance, Bible behavior, editor, import, data, and updates.
- `content-import`: Manually import NWT and MWB EPUB files with previews and paste plain text into notes without leaving the device.
- `content-policy`: Keep JW content out of the repository and release artifacts; restrict content intake to explicit user actions, store data locally, keep exports free of imported JW source texts, and keep external search link-out only.
- `data-transfer`: Export and import user data via `.bnotes` backups and Markdown, with versioning and merge/replace behavior.
- `adaptive-layout`: Responsive, touch-friendly layouts for phone, tablet, and desktop viewports, including navigation, reading surface placement, touch targets, keyboard behavior, and editor behavior.
- `auto-update`: Build Linux AppImage releases on GitHub and update installed apps from signed GitHub Releases.

### Modified Capabilities

None; this is a greenfield project.

## Impact

- New repository layout: Tauri/Rust backend, Svelte/TypeScript frontend, Rust reference/parser library, rich-text editor, and GitHub Actions workflow.
- New dependencies: Tauri 2 and opener/updater/dialog/fs/process plugins, SQLite, ZIP/XML parsing, regex/Unicode normalization, a ProseMirror-based rich-text editor for Svelte, and test tooling.
- Requires GitHub repository releases and signing secrets for the updater; no JW media or texts are committed or published.
- External search is an opt-in link-out only: the app does not fetch, parse, cache, or embed Google/jw.org results or pages.
- Out of scope for this change: Windows, macOS, Android, and iOS packaging; mobile store deployment; JWPUB and RTF parsers; automatic downloads from jw.org; embedded browser/webview; runtime LLM features; cloud sync.
