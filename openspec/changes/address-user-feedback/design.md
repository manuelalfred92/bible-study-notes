# Design

## Context

Siehe `proposal.md` – Why. Current state that shapes the approach:

- Notes are stored as `body_json` (ProseMirror doc) + derived `body_text` in SQLite;
  the ProseMirror schema is defined TypeScript-side (`src/lib/richtext.ts` mirrors the
  node/mark set), Rust treats `body_json` as opaque except for import (`epub.rs`).
- Only three fixed categories exist (`Allgemein`, `Arbeitsheft`, `Kongress`); there is
  **no** tag concept in the schema.
- The editor toolbar currently offers bold/italic/underline/h1/h2/ul/ol/quote.
- `reset_all` (Rust, `data.rs`) clears notes, settings, workbook notes, Bible DB and
  reading state in one transaction with no sub-options.
- Layout panes: the right reading sidebar width comes from a setting
  (`readerSidebarWidthPx`, `--reader-w`); panes are not user-draggable; the editor
  column is fixed-width on desktop.
- The „Weiterlesen" card in `BibleArea.svelte` uses a fixed green surface.
- Content-cleanliness guard (`npm run check:content`) and version-sync guard must keep
  passing; no JW content may enter repo/tests/bundle.

## Goals / Non-Goals

**Goals:**
- Add a durable tag system (create/rename/delete/assign/filter) without breaking
  existing notes, backups, or the content guard.
- Extend the editor schema additively (backwards-compatible `body_json`).
- Make desktop panes draggable and the editor full-width; keep compact layouts intact.
- Generalize the MWB EPUB extractor to arbitrary user EPUBs with a tag choice.
- Keep every change behind automated tests (frontend vitest + Rust cargo) where feasible.

**Non-Goals:**
- No Windows/macOS/Android packaging; no new network fetches; no jw.org integration.
- No rewrite of the existing reference engine or picker.
- No change to the updater/release pipeline.

## Decisions

- **Tags as relational tables.** New `tags(id, name, created_at)` and
  `note_tags(note_id, tag_id)` with an additive migration; names unique (case- and
  umlaut-normalized for matching, stored as entered). Rationale: relational keeps
  filtering/deletion efficient and survives renames; a JSON array on `notes` would
  complicate filtering and the tag-delete cascade. Alt (JSON column) rejected.
- **Tags in backups.** Tags are user metadata (not imported JW source), so `.bnotes`
  export/import includes them; the content guard stays green because no publication
  text is added.
- **Editor schema grows additively.** Add a `link` mark (`href`) and text-style marks
  / node attrs for color, background, size, alignment, and indent, all with defaults so
  existing `body_json` parses unchanged. Update `src/lib/richtext.ts` mirror and the
  Rust import only where it constructs nodes. Rationale: defaults keep round-trip and
  search snippets stable. Risk: schema growth is the largest single effort here.
- **Resizable panes via CSS grid + pointer drag.** Store left/right pane widths in
  settings (bounded min/max, clamped), apply as CSS variables; drag handles update them
  live and persist on release. Reuse the existing `--reader-w` mechanism for the right
  pane. Compact layouts keep the current stacked behavior.
- **Continue-reading accent.** Replace the fixed green with the accent color tokens
  already produced by `appearance` (light+dark, contrast-protected), so #11 needs no
  new color logic.
- **Draggable overlay.** Pointer-based drag on the reading-surface header with
  viewport clamping; position is transient (not persisted) to avoid stale off-screen
  positions across restarts.
- **Overlay gating.** Render `ReadingSurface` only when the active area is `Notizen`;
  the `Bibel` area keeps its dedicated chapter view.
- **Reset sub-option.** Extend `reset_all` with an `include_bible: bool`; the UI asks
  before deleting. Delete-by-tag is a separate command that deletes only matching notes.

## Risks / Trade-offs

- **Editor schema growth** could regress round-trip, search snippets, or the TS/Rust
  mirror; mitigate with additive defaults + dedicated round-trip tests.
- **Generic EPUB import** reuses the MWB extractor, which assumes workbook structure;
  generalizing must not break MWB previews (keep MWB path and add a generic path).
- **Resizable panes** can produce awkward widths on small windows; mitigate with
  min/max clamps and a reset-to-default affordance.
- **Tag migration** must be idempotent and safe on existing databases; verify with a
  reopen/migration test.