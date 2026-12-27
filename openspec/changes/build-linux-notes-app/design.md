# Design

## Context

See `proposal.md` for motivation and `specs/` for required behavior. The repository is greenfield: it currently contains the local `Examples/` folder (not to be committed), the initialized OpenSpec directory, and untracked UI mockups under `docs/mockups/`. The first release targets Linux x64 as an AppImage; Tauri 2 keeps the same Rust core portable to Windows, macOS, Android, and iOS later. JW publication files are user-supplied at runtime only and must never enter Git, test fixtures, build artifacts, mockups, or releases.

## Goals / Non-Goals

**Goals:**

- A local-first Linux AppImage with WYSIWYG notes, categories, inline Bible references, a guided reference picker with suggestion-only typo help, configurable reading surfaces, and a dedicated locally searched Bible area.
- Light/dark/system design with six classic color schemes and a custom accent color picker that derives readable light and dark palettes.
- Manual EPUB import with preview before commit (NWT metadata/scope; MWB weekly sections with checkboxes and title editing) and plain-text paste fallback.
- Optional, off-by-default external search that hands marked text to the system browser with a Google query restricted to jw.org; no embedded web content and no automatic jw.org access.
- Versioned `.bnotes` backup/restore and Markdown export that preserve rich-text notes but exclude the Bible database and source EPUB files.
- Signed GitHub auto-updates via the Tauri updater with user-confirmed install/restart.
- A clean content boundary: zero bundled JW data, no scraping, no telemetry, neutral branding, and synthetic fixtures only.
- Deterministic, testable parsers in Rust and a responsive, touch-friendly Svelte UI for desktop, tablet, and phone widths.

**Non-Goals:**

- Windows/macOS/Android/iOS packaging in this change.
- JWPUB or RTF parsing.
- Automatic download, scanning, crawling, or scraping of publications or jw.org content.
- Any embedded browser/webview, in-app Google results, or server-side search.
- Runtime LLM features, cloud sync, multi-user accounts, or monetization.
- Including MWB `-extracted.xhtml` citation pages in the initial import.

## Decisions

### 1. Stack: Tauri 2, Rust core, Svelte 5 + TypeScript UI

- **Decision:** Tauri 2 application with a Rust backend and Svelte 5 + TypeScript + Vite frontend. Packaged target for this change is `appimage` (Linux x64) only. Notes use a ProseMirror-based rich-text editor integrated into Svelte.
- **Why:** One codebase reaches desktop and later mobile; Rust handles parsing, SQLite, reference/detection logic, import validation, and update logic; the web UI provides WYSIWYG editing, text selection handling, and IME/soft-keyboard support.
- **Alternatives:** Flutter (not Rust, heavier ecosystem change); pure Rust GUI (weaker rich-text and mobile maturity); Electron (large bundles, no clean mobile path).
- **Prerequisites:** The system currently lacks WebKitGTK 4.1 development packages; implementation installs Tauri Linux prerequisites before the first build.

### 2. Storage: SQLite in the app data directory, no content in assets

- **Decision:** One SQLite database in the Tauri app data directory (`~/.local/share/de.trstnjmn.biblestudynotes/`), using bundled SQLite via `rusqlite`, WAL mode, foreign keys, and `PRAGMA user_version` migrations.
- **Schema (initial):**
  - `notes(id TEXT PK, title TEXT NOT NULL, body_json TEXT NOT NULL, body_text TEXT NOT NULL, category TEXT NOT NULL, source_kind TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL)`
  - `settings(key TEXT PK, value TEXT NOT NULL)`
  - `bible_meta(key TEXT PK, value TEXT)`
  - `bible_verses(book INTEGER NOT NULL, chapter INTEGER NOT NULL, verse INTEGER NOT NULL, text TEXT NOT NULL, PRIMARY KEY(book, chapter, verse))`
  - `reading_state(id INTEGER PRIMARY KEY CHECK (id = 1), book INTEGER, chapter INTEGER, verse INTEGER, updated_at TEXT)`
  - Local note search and `bible_verses` keyword search use `LIKE` over Rust-normalized fold columns (case- and umlaut-folded text). FTS5 was evaluated but deliberately not used: the bundled-SQLite `rusqlite` build stays lean, and fold-column `LIKE` keeps German diacritic handling in one place instead of depending on the `unicode61` tokenizer.
- **Rich-text body:** `body_json` stores the ProseMirror document (paragraphs, headings, bold/italic/underline, lists, inline reference decorations, structured Bible quote nodes). `body_text` is a derived plain-text projection used for note list snippets, search, and backup summaries.
- **Categories:** Fixed set `Allgemein`, `Arbeitsheft`, `Kongress`; validated in Rust. Unknown categories from imports/backups reject validation.
- **No packaged data:** No `.sqlite`/`.db`, EPUB, or publication text asset is bundled. The NWT database exists only after the user imports a local EPUB; `bible_meta` records readiness and metadata/import timestamp.
- **Why:** Local-first, fast, transactional imports/backups, offline operation, deterministic tests.

### 3. Rich-text editor and note model

- **Decision:** ProseMirror document model with a custom `bibleQuote` block node carrying attributes `reference`, `translation` (`NWT`), and `style` (`block`, `italic`, `paragraph`), containing editable text content. The quote caption is rendered from attributes; editing text inside the quote does not corrupt the caption.
- **Inline references:** Recognized reference spans are computed from plain text by the Rust reference engine and rendered as inline decorations/links with stable source positions; they are not stored as custom markup in the note's text. Clicking/tapping activates the reference and opens the configured reading surface.
- **Selection toolbar:** Implemented in the webview for mouse, touch handles, and keyboard selection. It shows `Kopieren` and, only when the settings `Auswahl-Werkzeugleiste` and `Auf jw.org suchen (Google)` are enabled, `Auf jw.org suchen`; it never fires on selection alone. Copy uses the clipboard capability/browser clipboard API.
- **Autosave:** With `Automatisch speichern` on (default), edits are debounced and persisted automatically. With it off, the editor tracks dirty state, saves only via explicit save/Ctrl+S/Cmd+S, and guards navigation/closing with save/discard/cancel.
- **Formatting toolbar:** Bold, italic, underline, quotes, bulleted/numbered lists, headings; active formatting is reflected from editor selection state. Formatting is rendered as formatted content, not raw markup.

### 4. Appearance: tokens, classic palettes, custom accent derivation

- **Decision:** All surfaces use documented CSS custom-property tokens (`--bg`, `--panel`, `--panel-2`, `--panel-3`, `--line`, `--text`, `--muted`, `--faint`, `--accent`, `--accent-dark`, `--accent-soft`, `--link`, `--selected`, `--danger`, etc.). Theme mode (`Hell`, `Dunkel`, `System`) controls light/dark token sets on the root; `System` follows `prefers-color-scheme` live. No component uses unthemed hard-coded surface/text colors.
- **Classic schemes:** Six schemes — `Klassisch Grün` (default), `Klassisch Blau`, `Klassisch Rot`, `Klassisch Gold`, `Klassisch Violett`, `Klassisch Anthrazit`. Each defines coordinated light and dark token sets (accent, hover/dark accent, soft backgrounds, link, selected states).
- **Custom accent:** The picker provides a saturation/brightness area, hue slider, hex input with validation, a classic quick-palette, and light/dark previews from a sample note card. The UI computes derived tokens for light and dark from the chosen accent in a deterministic TypeScript theme module (perceptual lightness/contrast adjustment), so normal text meets WCAG AA 4.5:1 and UI/large text meets 3:1. Cancel leaves the active scheme unchanged; `Farbe übernehmen` persists the custom color.
- **Typography:** Font size, font family (`System`, sans-serif, serif), and line spacing (`Eng`, `Normal`, `Weit`) apply to note and Bible text; compact-layout body/editor text never drops below 16 CSS pixels.
- **Testing:** Unit tests evaluate every classic palette and sample custom accents in light and dark against the contrast thresholds, ensuring tokens stay in sync with CSS and components.
- **Why:** Consistent, themeable UI that matches the mockups and stays readable even when users pick arbitrary colors.

### 5. German scripture reference engine and typo suggestions

- **Decision:** A deterministic Rust module with a static catalog of 66 books: canonical number, full German name, standard abbreviation, and accepted aliases (`1. Mose`/`Genesis`/`1Mo`, `Psalm`/`Ps`, `Johannes`/`Joh`, `Römer`/`Röm`, etc.).
- **Pipeline:** Unicode NFC and casefold → tokenization and whole-word matching (configurable) → date-free reference grammar (colon/comma chapter-verse, hyphen/en dash ranges, comma/period verse lists, chapter-only, semicolon/newline-separated references) → validation against catalog and imported Bible bounds → ordered `Reference` objects with source spans, resolved verse ranges, and formatted display. Book-only mentions, prose words, and out-of-range numbers are rejected.
- **Typo suggestions:** For a token followed by a chapter/verse pattern that does not match a book, compute bounded Damerau-Levenshtein distances against catalog names and aliases. Only suggest a single confident nearest candidate within a small edit limit (scaled by name length); never include ordinary prose tokens. The result carries the misspelled span and suggested candidate. The UI renders a `Meintest du …?` affordance with `Übernehmen`/`Ignorieren`; accepting replaces only that span; ignoring/dismissing or any text change removes the suggestion. Detection results are computed at most after a short debounce (~150–200 ms) and never mutate text.
- **Formatting setting:** `Referenz-Format` chooses `Kurz` (e.g. `Ps 37:10`, default) or `Lang` (e.g. `Psalm 37:10`) with colon chapter-verse and en dash ranges for newly inserted references only.
- **Why:** Offline, fast, predictable, unit-testable; suggestions must remain assistive, never auto-correcting.

### 6. Guided reference picker and insertion

- **Detection trigger:** While typing in the editor, when the token immediately before/at the caret matches a book-name or alias prefix with length ≥ `Vorschläge ab` (3 default, 4 or 5) and is at a word boundary, the picker opens near the caret (or as a bottom sheet on compact layouts) without stealing editor focus.
- **Flow:** Frontend Svelte `ReferencePicker` receives the trigger span and matched books from the Rust catalog command. Multiple matches show a book list with chapter counts. A unique match continues directly to the chapter grid when `Bei eindeutigem Treffer direkt weiter` is on; otherwise a single-book card offers continuation. Chapters are rendered as a touch-usable grid 1..N; choosing one renders verses 1..M. Tap selects one verse; pointer drag across verse numbers (pointer capture, either direction) selects a contiguous range. Summary shows e.g. `Psalm 37:10–12 · 3 Verse`; back controls return to chapters/books. On narrow phones, grid content scrolls within the overlay; large chapters like Psalm 119 do not overflow horizontally.
- **Confirmation:** Inserting replaces only the trigger fragment in the editor transaction with the formatted reference and adds the configured quote node after it if verse text should be included. `Standard beim Einfügen` (`Nur Bibelstelle`, `Stelle + Zitat` default, `Jedes Mal fragen`) and the picker checkbox `Vers-Text als Zitat einfügen` determine quote inclusion; `Jedes Mal fragen` prompts before insertion. Quote text comes only from the local NWT; if the NWT is missing, the app offers an import prompt and inserts only the reference. Dismissing the picker leaves the typed text untouched.
- **Why:** Matches the validated UX flow (book list → chapter grid → verse grid → summary) and supports both tap and drag selection on touch and desktop.

### 7. Reading surfaces and Bible area

- **Global reading state:** A shared store tracks the active reference, its source (inline note reference or Bible reader), open/closed state, current chapter, previous/next chapter, and note-reference list position. Layout changes or resizing recompute only placement, never dismiss the surface or lose editor state.
- **Reading surfaces:** For inline references, `Öffnen in` (`Automatisch`, `Seitenleiste`, `Popup`) picks the surface. `Automatisch`: compact layouts use a popup/bottom sheet; tablet landscape and expanded layouts use an in-layout reading sidebar on the configured side (`Links`/`Rechts`) with bounded width (default 312 px) and a usable editor minimum width. `Popup` forces a popup everywhere. `Seitenleiste` on compact layouts becomes a side sheet overlay from the configured side. The surface shows reference, NWT text, chapter context, note-reference position (e.g. `1 von 2 Bibelstellen`), previous/next chapter, and `Vers-Text als Zitat einfügen` (adds a quote without duplicating the inline reference). Close via control, outside tap (bottom sheet), or Escape; focus returns to the editor/inline reference. Missing NWT shows an import prompt instead of text.
- **Bible area:** A primary-navigation destination with its own state. Overview shows search field (`Bibelstelle oder Stichwort suchen`), `Weiterlesen` card from persisted `reading_state`, and a 66-book grid grouped `Altes Testament · 39` / `Neues Testament · 27` with German names and chapter counts. Book → chapter grid → chapter reader. The chapter reader renders all verses from SQLite with verse numbers, follows typography tokens, supports prev/next chapter controls (disabled at bounds), and runs a selection action bar with `In Notiz einfügen` using the same insertion service and settings as the picker. If no note is open, it creates a new note in the default category.
- **Bible search:** The search field first checks whether the query parses as a valid reference (opening that chapter and focusing the verse); otherwise it runs a local normalized-`LIKE` search over the fold columns returning canonical-order results with reference and highlighted snippet. Empty states prompt for importing the NWT when missing.
- **Reading position:** `reading_state` is updated when reading a chapter; the overview hides/ignores invalid positions after a different NWT is imported.
- **Why:** Keeps reading surfaces configurable and touch-friendly while giving the Bible its own browsing/search experience without network access.

### 8. External search and jw.org terms boundary

- **Decision:** `enabled` default off, `directOpen` default off, `toolbarEnabled` default on. When enabled and selection non-empty, the selection toolbar shows `Auf jw.org suchen`. On activation, trim/collapse whitespace of the marked text, build `query = "site:jw.org " + cleanedText` and `url = "https://www.google.com/search?q=" + encodeURIComponent(query)`.
- **Handoff:** Use the Tauri opener plugin to open the URL in the system default browser. Default behavior shows a confirmation sheet/dialog showing the query, browser/Google handoff notice, `Abbrechen`/`Im Browser öffnen`, and `Immer direkt im Browser öffnen` (which sets `directOpen`). With `directOpen` on, open immediately. Cancelling changes nothing; opener failure shows an error and keeps selection intact.
- **No integration:** No HTTP client request to Google/jw.org, no webview/iframe, no response parsing, no search history storage, no tracking parameters. Only marked text reaches Google via the browser URL.
- **Compliance rationale:** jw.org terms currently permit personal non-commercial viewing/downloading and linking, while prohibiting republishing/integrating content, embedding in software, and automated data collection. The app stays a local personal tool with user-imported files, no bundled JW content, neutral branding/non-affiliation notices, and only a plain link-out search after explicit action. README/Settings disclose this, note that terms can change, and the project avoids monetization of jw.org content; this is an engineering compliance posture, not legal advice.
- **Why:** Meets the user's workflow while keeping the app offline-by-default and outside jw.org's no-integration/no-scraping boundaries.

### 9. Import pipeline with two-phase preview

- **Rust imports:** `zip` plus XML/XHTML parsing (`quick-xml`/`roxmltree`) read metadata, OPF/spine, and documents. Parsers live in Rust modules exposed through staged Tauri commands.
- **NWT:** Preview command parses the selected `nwt_X.epub`, extracts metadata (title, language, edition/year when present), parses verse anchors (`chapterN_verseM`) removing footnotes/navigation/page artifacts and assembling multi-paragraph verses, validates structure (66 books and 1,189 chapters as hard requirements; verse count derived from the file with a plausibility check rather than a hard-coded total), and stages the validated dataset in backend memory keyed by a preview ID with expiry; it returns metadata, counts, and validation status without touching SQLite. Commit command writes the staged dataset inside one transaction and replaces prior NWT data, then clears staging. Cancel/expiry discards staging. Re-import shows replacement warning; failures roll back and keep old data.
- **MWB:** Preview command detects weekly sections in spine documents (ignoring images, CSS, and `-extracted.xhtml`), extracts headings/paragraph/list text, and returns sections with default selected=true and editable titles; staging is stored in backend memory. Commit takes selected section IDs and edited titles and creates one `Arbeitsheft` note per selected week transactionally; failures roll back. Files with no detectable weeks are rejected.
- **Preview off:** `Vorschau vor jedem Import` off shows a compact confirmation summary (type and detected scope, e.g. `4 Wochen`) before committing; explicit confirmation is always required.
- **Paste:** Frontend paste dialog (clipboard or typed/pasted text, category selector) creates an ordinary note in the chosen category preserving paragraph breaks; references are detected by the same engine.
- **Local-only:** Only user-selected files are read; no scanning/watching/downloading; original EPUBs are not bundled, exported, or retained as redistributable sources.
- **Why:** Predictable two-phase UI (preview → confirm → transactional commit) prevents partial writes and gives users control over what enters their notes.

### 10. Settings and data transfer

- **Settings:** Stored in `settings` key/value table, validated against a typed registry with defaults and migrations. Changes apply immediately via Svelte stores and persist across restarts. The Settings UI has seven groups (`Darstellung`, `Bibelstellen`, `Notizen & Editor`, `Import`, `Updates`, `Daten & Datenschutz`, `Über`), navigation matching layout class, and a client-side search index over setting titles/descriptions/keywords that filters and jumps to rows. Invalid stored values fall back to defaults (external search off, safe sidebar width, valid trigger length 3/4/5).
- **`.bnotes`:** ZIP with `manifest.json` (`format: "bnotes"`, `schemaVersion: 1`, `appVersion`, `exportedAt`) and `data.json` (notes with `body_json` body/category/UUID/timestamps, settings map). Import validates the entire archive shape/schema/categories/ids before writing, shows a summary (note count, new vs existing), then merge (new IDs inserted; same-ID updated only if backup `updatedAt` is newer; local-only kept) or replace (explicit confirmation; notes+settings replaced; Bible DB kept) in one transaction with rollback. Unsupported newer `schemaVersion` is rejected.
- **Markdown export:** Converts `body_json` to Markdown (headings, lists, emphasis, references as text, `bibleQuote` nodes as blockquotes with reference captions), writes YAML frontmatter `title`, `category`, `updated`, one `.md` per note, slugified filenames with unsafe characters removed and numeric collision suffixes; single-note and all-notes export.
- **Why:** Portable, versioned, human-readable backups with deterministic merge/replace behavior and no leakage of Bible data or source EPUBs.

### 11. Content boundary, privacy, and release cleanliness

- **Git hygiene:** `.gitignore` ignores `/Examples/`, build outputs, local SQLite data, generated updater keys, and temporary test files. `Examples/` remains local only and untracked.
- **CI guard:** A script scans tracked files and the staged Tauri bundle for `Examples/`, `.epub`, `.rtf`, `.jwpub`, generated Bible SQLite files, and real publication extracts; it fails CI/release on any match. Tests generate synthetic EPUB archives with self-authored placeholder text in temp directories.
- **Mockups/docs:** README, screenshots, and mockups use placeholder text only (e.g. `Hier erscheint der von dir importierte NWT-Text …`). UI mockups under `docs/mockups/` are design exploration; they are not part of the app bundle.
- **Network boundary:** The app makes no automatic network requests during startup/editing/import unless `Automatisch nach Updates suchen` is on, in which case only the GitHub Releases update endpoint is contacted. External search is the only other network-capable action and happens via the system browser handoff; no telemetry/analytics/cloud upload exists.
- **Branding and disclosures:** Working name `Bible Study Notes`, neutral icon, identifier `de.trstnjmn.biblestudynotes`; README, `Über`, and release notes carry the non-affiliation notice, personal non-commercial use explanation, free/non-commercial status, external-search privacy disclosure, and a note that jw.org terms may change.

### 12. Auto-update via Tauri updater and GitHub Releases

- **Decision:** Official Tauri updater plugin with `createUpdaterArtifacts: true` and GitHub Releases as update source.
- **Release pipeline:** GitHub Actions on tags `v*.*.*` runs tests, content-cleanliness check, version sync check (`package.json`, `Cargo.toml`, `tauri.conf.json` must match the tag), builds the Linux x64 AppImage and updater artifacts, and publishes a GitHub Release with AppImage, `.sig`, `latest.json`, and the non-affiliation notice.
- **Signing:** One minisign key pair generated once. Public key embedded in `tauri.conf.json`; private key/password only in GitHub Actions secrets (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). Losing the private key prevents updating existing installs without manual reinstall.
- **Runtime:** Update endpoint `https://github.com/trstnjmn/bible-study-notes/releases/latest/download/latest.json`. On startup when `Automatisch nach Updates suchen` is on (default on; non-blocking) and via Settings → Updates `Nach Updates suchen`, check; compare semantic versions; show current version and new version/release notes; download and verify signature; require explicit user confirmation to install and relaunch via the process plugin; preserve local data. Offline/failure is silent on startup and informative on manual check. Unwritable AppImage location shows an error and release link.
- **Why:** Official signed-update mechanism on Linux AppImage with no custom update server, no tokens in the app, and minimal user data exposure.

### 13. Responsive UI structure, IPC, and security

- **Frontend:** Svelte app with CSS-driven breakpoints and shared stores, so layout changes do not remount or lose note/draft/reader/picker state. German UI strings hardcoded initially.
  - **Expanded (>= 1024px, desktop):** navigation sidebar, note list, and editor; reading sidebar opens on left or right of the editor at configured width; editor column constrained to a readable max width (~70ch).
  - **Medium (600–1023px, tablet):** note list and editor side by side; navigation/categories reachable via drawer/tab strip. Landscape reading uses a sidebar; portrait automatic uses popup/bottom sheet; grids adapt to available width.
  - **Compact (< 600px, phone):** single pane with bottom navigation for `Notizen`, `Bibel`, `Import`, `Einstellungen`; editor has back control and category filter in list; reading uses bottom sheet (or side sheet overlay when forced); picker opens as bottom sheet/overlay; selection toolbar appears above selection handles.
- **Touch and accessibility:** minimum 44×44 CSS px interactive targets on compact/medium; editor/body text ≥ 16px on compact; long words wrap (`overflow-wrap: anywhere`); no hover-only affordances; visible focus rings; aria labels for icon-only buttons; Escape/outside tap/back close surfaces; keyboard operations preserved.
- **State preservation:** selected note, draft, active category, active area, open reading reference/surface, picker trigger, and scroll positions survive resize/orientation/area switches.
- **IPC:** Thin typed wrappers around Tauri `invoke` commands: `notes_*`, `settings_*`, `bible_detect`, `bible_resolve`, `bible_search`, `bible_reader_state`, `import_preview_*`, `import_commit_*`, `paste_create_note`, `transfer_*`, `updates_*`, `external_open_search`. Rust validates all input, paths, filenames, enums, and spans.
- **Security capabilities:** Tauri permissions limited to dialogs, fs access used by user-selected import/export paths, opener allowed only for the external search URL pattern (`https://www.google.com/search?...`), updater, process, and clipboard as needed. No HTTP client plugin, no shell, no embedded webview/browser; CSP disallows remote scripts/content/frames and remote image loading.

### 14. Testing strategy

- **Rust unit tests:** book catalog aliases, whole-word detection, reference grammar/formats/false positives/out-of-range, typo suggestion distance/conflicts/no auto-apply, reference formatting, wording/labels if relevant; SQLite migrations; settings defaults/validation/migration; `.bnotes` validation/merge/replace/rollback; Markdown slugging/collisions/conversion; palette/contrast helper if implemented in Rust (otherwise frontend).
- **Rust integration tests:** synthetic NWT and MWB EPUB archives generated in temp directories (preview metadata/counts, validation rejection, cancel leaves data, transaction rollback, re-import replace, MWB section selection/title edit/ignored extracted pages); Bible reference resolution against synthetic verse DB; local Bible search; update check with mocked responses.
- **Frontend tests (Vitest/Testing Library):** WYSIWYG formatting persistence, autosave on/off guard, quote block rendering/editing/removal, inline reference decorations and toggle, typo suggestion accept/ignore/no auto-change, picker book list/chapter/verse grid/tap-drag/summary/dismiss/trigger replacement, insertion preferences and quote checkbox, reading surfaces per layout/mode, selection toolbar/external search gating/confirmation/direct-open/URL UTF-8 encoding/no selection action, settings search/jump/persistence, import previews/MWB checkboxes, backup UI, appearance contrast for all palettes and sample custom colors in light/dark.
- **Responsive/visual checks:** browser runs at 390px, 768px, 1024px, 1440px in light and dark across desktop/tablet/phone mockup-equivalent screens: no horizontal overflow, ≥44px targets, ≥16px compact text, readable dark contrast, keyboard focus.
- **Manual smoke test of built AppImage:** start, import synthetic EPUBs, edit rich-text note, picker flow, click references, Bible area search, enable external search and verify browser URL/confirmation, backup/restore, resize through breakpoints, update-check error handling, content-cleanliness inspection. CI runs tests and the content guard before any release.

## Risks / Trade-offs

- **NWT EPUB structure changes in future editions** → strict structural validation, clear errors, transactional rollback, tests against synthetic fixtures matching semantics.
- **Typo suggestions can be noisy** → bounded distance, word/chapter context requirement, unique-best-candidate rule, suggestion-only with ignore, tests for prose and ambiguous cases.
- **Custom accent colors can fail contrast** → deterministic derivation with contrast clamp/guard and automated WCAG checks across light/dark; picker preview shows the result before confirm.
- **jw.org terms may change; compliance assessment is not legal advice** → link-out only, no scraping/embedding/redistribution, neutral branding, disclosures in README/Settings; re-evaluate if monetized or terms change.
- **External search dependency on default browser/Google** → failure shows a clear message and never falls back to in-app fetching; no history stored.
- **German reference false positives/ambiguities (commas, lists, names without chapter)** → conservative grammar requiring chapter numbers after book tokens, whole-word default, normalized aliases, comprehensive unit tests.
- **Large verse/chapter grids (Psalm 119)** → scrollable/virtualized grids and reader layout with overflow tests at 390px.
- **Missing WebKitGTK/Tauri Linux toolchain** → install prerequisites as first task; bundled AppImage runtime.
- **AppImage location not writable for self-update** → detect and show clear error with manual release link.
- **Signing key loss or leak** → private key only in GitHub Secrets, documented backup/generation, public key pinned in app.
- **Accidental inclusion of `Examples/` or JW content** → `.gitignore`, CI guard, synthetic-only fixtures, release asset inspection; mockups use placeholder text.
- **Backup privacy** → backups contain user notes and settings; documentation reminds users they are personal and not for redistributing imported excerpts.
- **Schema evolution** → `schemaVersion` checks for `.bnotes`, `user_version` migrations for SQLite, defaults for unknown settings; newer backup versions rejected.
- **No auth for update endpoint** → endpoint and releases are public; no token embedded; requests contain no user data.

## Migration Plan

- Greenfield: create project skeleton, Rust core, Svelte UI, tests, CI workflow, and docs. No existing user data.
- First public release `v0.1.0` is installed manually as AppImage; subsequent releases use the signed update flow with confirmation.
- Internal SQLite schema changes use sequential migrations inside a transaction; settings missing new keys receive defaults; invalid values fall back safely.
- `.bnotes` schema version 1 is the initial portable format; future versions reject newer files in older apps and migrate older data on import.
- Rollback is manual reinstall of the previous release or restore of a `.bnotes` backup; the Bible DB/source EPUBs are re-imported locally on new installations.
