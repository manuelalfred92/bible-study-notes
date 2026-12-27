# Tasks

## 1. Project scaffold and content guards

- [ ] 1.1 Install Tauri Linux build prerequisites (WebKitGTK 4.1 dev, build tools) and verify `pkg-config --modversion webkit2gtk-4.1` succeeds
- [ ] 1.2 Scaffold a Tauri 2 project with Svelte 5 + TypeScript + Vite, app identifier `de.trstnjmn.biblestudynotes`, neutral app name/icon, and `appimage` bundle target; verify `npm run build` and `cargo check` pass
- [ ] 1.3 Add `.gitignore` entries for `/Examples/`, build outputs, local SQLite data, and generated updater keys; verify `git check-ignore Examples/nwt_X.epub` reports it ignored and `git status` shows no publication files
- [ ] 1.4 Add a content-cleanliness check script that scans tracked files and bundled app resources for `Examples/`, `.epub`, `.rtf`, `.jwpub`, and generated Bible SQLite files; verify it passes on the clean repo and fails on a temporary fake `.epub`
- [ ] 1.5 Write README sections for non-affiliation notice, personal-use/privacy boundary, Linux prerequisites, and development commands; verify every documented command runs as written

## 2. Local storage and note management

- [ ] 2.1 Implement SQLite initialization in the app data directory with migrations for `notes`, `settings`, `bible_meta`, and `bible_verses`; verify Rust tests create a fresh database and reopen it
- [ ] 2.2 Implement Rust note commands for create, list, update, delete, and category validation (`Allgemein`, `Arbeitsheft`, `Kongress`); verify unit/integration tests cover round-trip, deletion, and invalid category rejection
- [ ] 2.3 Build the note list and editor UI with title/body editing, category selector, autosave, create/delete confirmation, and category filtering; verify UI tests cover creating, editing, deleting, and filtering notes
- [ ] 2.4 Verify German text (`äöüß`, typographic quotes/dashes) survives save and restart with an automated persistence test

## 3. Responsive desktop, tablet, and phone UI

- [ ] 3.1 Implement CSS breakpoints for compact (<600px), medium (600–1023px), and expanded (>=1024px) layouts with shared note/draft state; verify component tests assert the correct panes at 390px, 768px, and 1280px widths
- [ ] 3.2 Implement compact single-pane navigation (list ↔ editor with back control), medium two-pane master-detail with category drawer/tabs, and expanded three-pane sidebar/list/editor; verify responsive browser checks cover navigation and category access in all three layouts
- [ ] 3.3 Apply touch and typography rules: >=44×44 CSS px targets on compact/medium, >=16px editor/body text on compact, wrapping for long words, desktop readable line length, visible focus rings, and `aria-label` on icon buttons; verify automated style/e2e assertions and a manual keyboard/touch check
- [ ] 3.4 Implement the reading-card container and collapsible compact mode, empty states, and selected-note highlighting; verify tests cover reading-card toggle on compact and selection/empty states on all widths
- [ ] 3.5 Ensure editor resizes/scrolls with the soft keyboard and preserves draft/selection across resize or orientation changes; verify a browser test resizes across breakpoints while editing and asserts the draft text and active note remain intact
- [ ] 3.6 Document responsive breakpoints, touch targets, and layout behavior in the project docs/design notes; verify the documented values match CSS and tests

## 4. German Bible reference detection and lookup

- [ ] 4.1 Implement the static German book catalog (66 books, full names, abbreviations, aliases, numbered books); verify tests resolve all canonical books and representative abbreviations including `1Mo`, `Ps`, `Joh`, `Röm`
- [ ] 4.2 Implement the deterministic reference parser for colon/comma, ranges (hyphen/en dash), verse lists (comma/period), chapter-only, semicolon/newline-separated references, case/umlaut normalization; verify unit tests cover each format and ordering
- [ ] 4.3 Add false-positive and bounds handling (`Der Richter kam`, `Johannes 99:1`, unknown books) with tests proving no reading is returned
- [ ] 4.4 Expose a Tauri command returning parsed references and resolved NWT verse ranges with validation against imported Bible data; verify Rust integration tests use a synthetic in-memory/temp Bible database
- [ ] 4.5 Wire debounced detection in the note editor and render the reading card (reference, verse text, multiple-reference cycling, import prompt when NWT missing); verify frontend tests cover typing, editing to a new reference, multiple references, and missing Bible state

## 5. NWT EPUB import

- [ ] 5.1 Implement the NWT EPUB importer in Rust (container/OPF/spine parsing, `chapterN_verseM` anchors, footnotes/navigation/page-number cleanup, multi-paragraph verse assembly); verify tests with generated synthetic EPUB pass
- [ ] 5.2 Validate extracted NWT structure (66 books, 1,189 chapters, 31,194 verses) and commit inside a transaction with rollback on failure; verify tests reject corrupt/wrong EPUBs while preserving the previous imported data
- [ ] 5.3 Add the NWT import UI (file picker, progress/status, success readiness, error messages) and first-run prompt; verify UI/flow tests cover successful import, invalid file, and missing-import state
- [ ] 5.4 Verify no NWT database or EPUB is written into the repository or bundle; inspect the generated build output and run the content-cleanliness check

## 6. MWB EPUB import and plain-text fallback

- [ ] 6.1 Implement the MWB EPUB importer that detects weekly sections, extracts heading and main text, ignores images/CSS/extracted citation pages, and creates editable `Arbeitsheft` notes in one transaction; verify tests with a generated synthetic workbook EPUB create one note per week
- [ ] 6.2 Add rejection/rollback handling for invalid or unreadable workbook EPUBs; verify tests confirm no notes are created and existing notes remain unchanged
- [ ] 6.3 Implement the paste action creating a note in a chosen category with preserved paragraph breaks; verify UI tests cover pasting convention text into `Kongress` and reference detection in pasted text
- [ ] 6.4 Add MWB/paste import UI flows and document the EPUB-only/manual-intake policy in user docs; verify the documented flow matches tests

## 7. Backup export/import and Markdown export

- [ ] 7.1 Implement `.bnotes` ZIP export with `manifest.json` (`format`, `schemaVersion: 1`, `appVersion`, `exportedAt`) and `data.json` (notes/settings), excluding Bible database and source EPUB files; verify tests inspect the archive and assert exclusions
- [ ] 7.2 Implement `.bnotes` import validation, merge (newer `updatedAt` wins for matching IDs, unrelated notes kept), and replace (after confirmation) inside a transaction; verify tests cover valid round-trip, corrupt file, newer schema rejection, merge conflicts, replace, and rollback on failure
- [ ] 7.3 Implement Markdown export for single note and all notes with frontmatter (title/category/updated), filename sanitization, and collision suffixes; verify tests cover sanitization, duplicate titles, and file contents
- [ ] 7.4 Add export/import UI dialogs with destination/directory pickers, confirmations, and error/success feedback; verify UI flow tests cover export, merge import, replace import, and invalid file

## 8. GitHub release pipeline and auto-update

- [ ] 8.1 Configure the Tauri updater plugin, `createUpdaterArtifacts`, public update key placeholder/documentation, endpoint `https://github.com/trstnjmn/bible-study-notes/releases/latest/download/latest.json`, and version-sync check across `package.json`, `Cargo.toml`, and `tauri.conf.json`; verify config validation and version-check script pass
- [ ] 8.2 Implement in-app update check (startup non-blocking + manual menu), version/status display, download, signature verification, confirmation prompt, install + relaunch flow, and error handling for offline/invalid signature/non-writable AppImage; verify unit/UI tests with mocked updater responses cover all states
- [ ] 8.3 Add GitHub Actions workflow triggered by `v*.*.*` tags that runs tests and content-cleanliness check, builds Linux x64 AppImage + updater artifacts with secrets, and publishes the GitHub Release with neutral non-affiliation notes; verify workflow YAML with a local lint/dry-run and ensure it fails the job on test failure
- [ ] 8.4 Document updater key generation/storage (private key and password only in GitHub secrets), release tagging procedure, and first manual AppImage install; verify the checklist commands match the workflow

## 9. Integration verification and Linux AppImage build

- [ ] 9.1 Run full Rust and frontend test suites and verify all pass with no publication files in the repository
- [ ] 9.2 Build the Linux x64 AppImage locally and verify it launches and contains no `Examples/`, EPUB/RTF/JWPUB, or Bible database files
- [ ] 9.3 Run an end-to-end smoke test with synthetic EPUB fixtures: import NWT, create note, detect/resolve German references, import MWB, paste text, export/import backup, export Markdown, resize through 390/768/1280 widths; record results
- [ ] 9.4 Review the diff/status for tracked `Examples/` or generated artifacts and finalize README/release notes before tagging the first version

## Workflow follow-up

- Archive this change after implementation and verification are complete, then sync the resulting main specs.
