# Proposal

## Why

German-speaking Bible students need a private, offline notes app that recognizes Bible references while typing and shows the German New World Translation (NWT) text immediately. Study material such as the meeting workbook and convention program must be importable into notes without shipping or redistributing any JW content. The first deliverable is a testable Linux desktop AppImage; the app is distributed as free software on GitHub and keeps itself up to date.

## What Changes

- Bootstrap a new cross-platform-ready desktop codebase with **Tauri 2 (Rust core) and Svelte + TypeScript UI**, targeting a Linux x64 **AppImage** first.
- Store notes and categories locally in SQLite: `Allgemein`, `Arbeitsheft`, `Kongress`.
- Require the user to import the German NWT (`nwt_X.epub`) manually on first run; convert it on-device into a local Bible database.
- Detect German Bible references in note text (e.g. `Joh 3,16`, `Johannes 3:16`, `1. Mose 1:1`, `Psalm 23`, ranges and lists) and show a reading card with the NWT verse text.
- Support manual EPUB import for the meeting workbook (`MWB`) as editable notes.
- Provide plain-text paste as the universal fallback for publications without EPUB (e.g. convention program `CA`); reference detection also works on pasted text.
- Export and import user data via a versioned `.bnotes` backup and Markdown export; raw imported EPUB source files and the local Bible database are excluded from exports.
- Ship no JW content in the repository, build artifacts, tests, or releases; ignore `Examples/` locally and use only synthetic test fixtures.
- Design an adaptive, touch-friendly UI from the start for **desktop, tablet, and mobile** viewport classes (three-pane desktop, two-pane tablet, single-pane phone navigation), even though the first packaged target is Linux desktop.
- Publish Linux builds through GitHub Releases and add signed auto-updates via the Tauri updater (automatic update check, user-confirmed install and restart).

## Capabilities

### New Capabilities

- `notes`: Create, edit, delete, and locally persist notes with categories.
- `bible-lookup`: Recognize German Bible references in notes and display the matching NWT text from the locally imported Bible.
- `content-import`: Manually import NWT and MWB EPUB files and paste plain text into notes without leaving the device.
- `content-policy`: Keep JW content out of the repository and release artifacts; restrict content intake to explicit user actions, store data locally, and keep exports free of imported JW source texts.
- `data-transfer`: Export and import user data via `.bnotes` backups and Markdown, with versioning and merge/replace behavior.
- `adaptive-layout`: Responsive, touch-friendly layouts for phone, tablet, and desktop viewports, including touch targets, orientation/resize behavior, and mobile editor behavior.
- `auto-update`: Build Linux AppImage releases on GitHub and update installed apps from signed GitHub Releases.

### Modified Capabilities

None; this is a greenfield project.

## Impact

- New repository layout: Tauri/Rust backend, Svelte/TypeScript frontend, Rust build-time/conversion CLI, OpenSpec specs, and GitHub Actions workflow.
- New dependencies: Tauri 2 and updater plugins, Rust crates for SQLite, ZIP/XML parsing, and regex/Unicode normalization, Svelte tooling, and Playwright/Vitest or equivalent as needed.
- Requires GitHub repository releases and signing secrets for the updater; no JW media or texts are committed or published.
- Out of scope for this change: Windows, macOS, Android, and iOS packaging; mobile store deployment; JWPUB and RTF parsers; automatic downloads from jw.org; runtime LLM features; cloud sync.
