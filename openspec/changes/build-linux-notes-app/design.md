# Design

## Context

See `proposal.md` for motivation and `specs/` for required behavior. The repository is greenfield: it currently contains only the local `Examples/` folder (not to be committed) and the initialized OpenSpec directory. The first release targets Linux x64 as an AppImage; Tauri 2 keeps the same Rust core portable to Windows, macOS, Android, and iOS later. JW publication files are user-supplied at runtime only and must never enter Git, test fixtures, build artifacts, or releases.

## Goals / Non-Goals

**Goals:**

- A local-first Linux AppImage with notes, German Bible reference detection, manual EPUB import, text paste fallback, backup/Markdown transfer, and signed GitHub auto-updates.
- A clean boundary between software and publication content: zero bundled JW data, no access to jw.org, no telemetry.
- Deterministic, testable parsers in Rust; synthetic self-generated test fixtures only.
- A responsive, touch-friendly UI that works well on desktop, tablet, and phone widths from day one.
- A structure that can later add other desktop and mobile targets without rewriting the core.

**Non-Goals:**

- Windows/macOS/Android/iOS packaging in this change.
- JWPUB or RTF parsing.
- Automatic download/scraping of publications.
- Runtime LLM features, cloud sync, multi-user accounts.
- Including MWB "extracted text" pages in the initial import.

## Decisions

### 1. Stack: Tauri 2, Rust core, Svelte + TypeScript UI

- **Decision:** Tauri 2 application with a Rust backend and Svelte 5 + TypeScript + Vite frontend. Package target for this change is `appimage` only.
- **Why:** One codebase reaches Linux now and desktop/mobile later; Rust handles file parsing, SQLite, and update logic; web UI provides reliable text editing and IME/soft-keyboard support later.
- **Alternatives:** Flutter (Dart, not Rust, more ecosystem weight); pure Rust GUI (egui/iced/Slint) has weaker text-editing/mobile maturity; Electron has large bundles and no clean mobile path.
- **Prerequisites:** The system currently lacks WebKitGTK development packages (`webkit2gtk-4.1` was not found by `pkg-config`). Implementation installs Tauri Linux prerequisites before the first build.

### 2. Storage: SQLite in app data directory, no content in assets

- **Decision:** One SQLite database in the Tauri app data directory (e.g. `~/.local/share/de.trstnjmn.biblestudynotes/`), using `rusqlite` with bundled SQLite.
- **Schema (initial):**
  - `notes(id TEXT PK, title TEXT NOT NULL, body TEXT NOT NULL, category TEXT NOT NULL, source_kind TEXT, created_at TEXT, updated_at TEXT)`
  - `settings(key TEXT PK, value TEXT)`
  - `bible_meta(key TEXT PK, value TEXT)` for import status/version
  - `bible_verses(book INTEGER, chapter INTEGER, verse INTEGER, text TEXT, PRIMARY KEY(book, chapter, verse))`
- **Categories:** Fixed set `Allgemein`, `Arbeitsheft`, `Kongress`; stored as strings, validated in Rust. Unknown categories from future/foreign backups are rejected by schema checks or mapped only where explicitly allowed.
- **No packaged data:** No `.sqlite`/`.db`, EPUB, or text asset is bundled. The NWT database is created only when the user imports an EPUB; the app checks `bible_meta` to know whether a Bible is available.
- **Why:** Local-first, fast, transactional backups/imports, offline by default.

### 3. EPUB parsing in Rust with separate importers

- **Decision:** Use `zip` for container access and XML/XHTML parsing (`quick-xml`/`roxmltree`) to read EPUB metadata and spine documents. Parsers live in Rust modules invoked by Tauri commands.
- **NWT importer:**
  - Locate the OPF via `META-INF/container.xml`; read manifest/spine and chapter XHTML files.
  - Extract boundaries from semantic verse anchors (`chapterN_verseM`) and remove footnote/noteref markers, navigation, and page-number artifacts.
  - Assemble verse text when a verse spans multiple paragraphs; collapse whitespace but preserve meaningful sentence spacing.
  - Validate extracted structure before committing: 66 books, 1,189 chapters, 31,194 verses; any mismatch or parse error rejects the import and leaves the previous database intact. Import runs in a single SQLite transaction.
- **MWB importer:**
  - Detect weekly section documents from document titles and body content in the EPUB spine; ignore images, CSS, and `-extracted.xhtml` citation pages.
  - Convert each weekly XHTML document into plain text/paragraph structure (headings, paragraphs, lists) with the week heading as title.
  - Create one editable `Arbeitsheft` note per week inside a transaction; if no weekly sections are found, reject with a clear error.
- **Text fallback:** Paste action reads clipboard/pasted text in the frontend and creates a normal note in the chosen category.
- **Testing:** Tests generate minimal synthetic EPUB archives in temporary directories (using self-authored placeholder text) to exercise both parsers; no real publication file is stored in the repo.

### 4. German scripture reference engine

- **Decision:** Deterministic Rust library (no LLM) with a static catalog of 66 books: canonical number, full German name, standard abbreviations, and accepted aliases (e.g. `1. Mose`/`Genesis`/`1Mo`, `Psalm`/`Ps`, `Johannes`/`Joh`, `Römer`/`Röm`).
- **Pipeline:** Normalize Unicode (NFC, casefold/lowercase, normalize whitespace) → tokenize with regex around book names → parse chapter/verse/range/list grammar → validate against catalog and imported Bible bounds → return ordered `Reference` objects with source spans and resolved verse ranges.
- **Grammar:** Colon or comma between chapter and verse; hyphen/en dash range; comma or period verse lists; chapter-only; references separated by semicolon/newline. Requiring a chapter number after the book name prevents prose false positives ("Der Richter kam"). Roman numeral prefixes and additional free-form aliases can be added later behind tests.
- **UI behavior:** Debounce detection (~200 ms) on note edits; invoke a Tauri command with note text; render the reading card at the top with current reference and verse text; cycle recognized references. If NWT not imported, show import prompt.
- **Why:** Fast, offline, predictable, unit-testable; an LLM would be slower and non-deterministic for a lookup task.

### 5. Backup and Markdown transfer

- **`.bnotes` format:** ZIP container with `manifest.json` (`format: "bnotes"`, `schemaVersion: 1`, `appVersion`, `exportedAt`) and `data.json` (notes array, settings map). UTF-8, ISO-8601 UTC timestamps, UUID v4 note IDs. No Bible database, no EPUB files.
- **Import validation:** Read entire archive and validate JSON shape/version before opening a write transaction. Unknown newer versions are rejected. Merge: insert new IDs; for existing IDs update when backup `updated_at` is newer; keep unrelated local notes. Replace: after confirmation, delete notes and restore backup inside one transaction; rollback on any failure.
- **Markdown export:** YAML frontmatter (`title`, `category`, `updated`) plus body; filenames slugified from title, reserved/path characters replaced, collisions suffixed `-2`, `-3`; all-notes export writes one file per note into a chosen directory.
- **Why:** Human-readable/portable Markdown, robust versioned JSON backup, easy to test round-trips without external libraries beyond ZIP/JSON.

### 6. Content boundary and release cleanliness

- **Decision:** Add `.gitignore` entries for `/Examples/`, build outputs, local databases, and test temp files. Keep `Examples/` on disk locally only.
- **CI guard:** A release/test script scans tracked files and the staged Tauri bundle for forbidden publication artifacts (`Examples/`, `.epub`, `.rtf`, `.jwpub`, generated Bible SQLite files) and fails if found. No JW text is used in screenshots or README examples; docs use placeholder notes only.
- **Branding:** Working title "Bible Study Notes" with neutral icon and identifier `de.trstnjmn.biblestudynotes`; README and release notes carry the non-affiliation notice. No official logos or names.
- **Why:** Keeps public GitHub releases compliant with the personal/non-commercial content-use boundary and avoids distributing publication material.

### 7. Auto-update via Tauri updater and GitHub Releases

- **Decision:** Use the official Tauri updater plugin with `createUpdaterArtifacts: true` and GitHub Releases as the update source.
- **Release pipeline:** GitHub Actions on tags `v*.*.*` runs lint/tests, verifies content cleanliness, builds the AppImage with updater artifacts, and publishes a GitHub Release containing AppImage, `.sig`, and `latest.json`. Versions in `package.json`, `Cargo.toml`, and `tauri.conf.json` stay in sync and match the tag.
- **Signing:** Generate a minisign Tauri key pair once. Public key is embedded in `tauri.conf.json`; private key and password are stored only as GitHub Actions secrets (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). Losing the private key prevents updating existing installs without a manual reinstall.
- **Runtime:** Update endpoint is `https://github.com/trstnjmn/bible-study-notes/releases/latest/download/latest.json`. On startup (non-blocking) and via "Nach Updates suchen", call updater check; show version/release notes; download automatically when available; verify signature in updater plugin; require user confirmation to install and relaunch using the process plugin. Offline/failed checks are silent/graceful. If install path is not writable (AppImage), show error plus link to the release page.
- **Why:** Official Tauri mechanism provides signed updates on Linux AppImage; no custom update server or embedded GitHub token needed.

### 8. Responsive UI structure, IPC, and security

- **Frontend:** Svelte app with CSS-driven breakpoints and a single state model, so layout changes do not remount or lose the active note/draft. German UI strings hardcoded initially.
  - **Expanded (>= 1024px, desktop):** three panes — category/action sidebar, note list, editor with reading card at top. Editor text column has a readable `max-width` (~70ch) while the pane fills remaining space.
  - **Medium (600–1023px, tablet):** two panes — note list and editor; categories/actions live in a drawer or tab strip. Reading card stays on top of editor.
  - **Compact (< 600px, phone):** single pane with stacked navigation (note list ↔ editor, back button); category filter reachable in list view; reading card collapsible at top of editor; editor resizes/scrolls so caret stays visible above the soft keyboard.
- **Touch and readability:** minimum 44×44 CSS px targets on compact/medium; editor/body text ≥ 16px on compact; long words use `overflow-wrap: anywhere`/`word-break`; icon buttons have `aria-label`; focus rings for keyboard use. Controls use pointer/touch-friendly spacing and avoid hover-only affordances.
- **IPC:** Thin typed wrappers around Tauri `invoke` commands (`notes_*`, `bible_*`, `import_*`, `backup_*`, `updates_*`); Rust validates all input, filenames, and ownership. UI state stores draft text keyed by note ID; autosave debounced.
- **Security:** Tauri capability permissions limited to dialogs/fs/updater/process/clipboard needed by the flows; CSP disallows remote script/content.

### 9. Testing strategy

- Rust unit tests for reference grammar, German aliases, formatting variants, false positives, verse resolution, Markdown slugging/collision handling.
- Rust integration tests with generated synthetic EPUBs for NWT/MWB parsing, invalid-file rejection, transactional rollback, and `.bnotes` round-trip/merge/replace/error cases.
- Frontend unit tests for reading card state, responsive layout selection, and import/export UI flows; browser-based visual/responsive checks at 390px, 768px, and 1280px widths; manual smoke test of built AppImage on Linux (start, import synthetic EPUB, type reference, export/import, resize through breakpoints).
- CI runs tests and content-cleanliness check before any release; updater release job is gated on passing checks.

## Risks / Trade-offs

- **NWT EPUB structure changes in future editions** → strict structural validation with fail-safe error and explicit version/readiness message; tests use synthetic fixtures matching expected semantics.
- **German reference false positives/ambiguities (commas, lists, names without chapter)** → conservative grammar requiring chapter numbers, normalized aliases, comprehensive unit tests.
- **Missing WebKitGTK/Tauri Linux tools** → install prerequisites as first build task; AppImage bundles runtime dependencies.
- **AppImage location not writable for self-update** → detect and show clear error with manual release link.
- **Signing key loss or leak** → keep private key only in GitHub Secrets; document backup/generation; public key pinned in app.
- **Accidental inclusion of `Examples/` or JW content** → `.gitignore`, CI guard, synthetic-only fixtures, release artifact inspection.
- **Backup containing user-typed publication excerpts** → backups cover user notes by design; docs remind users backups are personal and must not be redistributed.
- **No authentication for update check** → endpoint and app are public, no token embedded; release assets are public.

## Migration Plan

- Greenfield: create the project skeleton, Rust core, Svelte UI, tests, CI workflow, and docs in the implementation change; no existing user data to migrate.
- First public release `v0.1.0` is installed manually as AppImage; subsequent releases use the update flow.
- If a schema migration is needed later, bump the internal SQLite/backup schema version and migrate transactionally with a backup prompt; rollback is manual reinstall of the previous release or restore of a `.bnotes` backup.
