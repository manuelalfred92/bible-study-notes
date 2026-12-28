<script lang="ts">
  /**
   * Notiz-Editor (Task 6.1–6.4): Titel + ProseMirror-Richtext in einen
   * Entwurf (state.svelte.ts), Autosave mit Debounce oder explizites
   * Speichern (Button/Strg+S), Kategorie-Umschalter, Lösch-Aktion mit
   * Bestätigung (Dialog in AppShell), Navigations-Guard über request*.
   *
   * Aufbau folgt docs/mockups: Desktop-Titel + `.note-meta` (Kategorie-Pill,
   * Datum, „Gespeichert“) über der Werkzeugleiste; Phone-Appbar mit
   * „Notiz bearbeiten“ + `.saved-line`, Meta-Zeile über dem Titel.
   */
  import {
    ui,
    drafts,
    notes,
    tagsState,
    draftFor,
    loadNoteIntoDraft,
    markDraftChanged,
    saveDraft,
    setNoteCategory,
    toggleNoteTag,
    setTagManagerOpen,
    requestDeleteNote,
    type Category,
  } from "../lib/state.svelte";
  import { settings } from "../lib/settings.svelte";
  import RichTextEditor from "./RichTextEditor.svelte";
  import { bodyTextFromDocJSON, type DocJSON } from "../lib/richtext";
  import { parseReferences, type ReferenceBody } from "../lib/referenceEngine";
  import {
    openReference,
    reading,
    setNoteRefs,
    type NoteRefEntry,
  } from "../lib/reading.svelte";
  import { setNoteEditorApi } from "../lib/noteEditor.svelte";
  import { backupFlow, startMarkdownExport } from "../lib/backupFlow.svelte";

  /** Im compact-Layout zeigt der Editor einen Zurück-Button (Task 3.3). */
  let {
    compact = false,
    onBack = undefined,
  }: { compact?: boolean; onBack?: (() => void) | undefined } = $props();

  const CATEGORIES: Category[] = ["Allgemein", "Arbeitsheft", "Kongress"];

  const selected = $derived(notes.find((n) => n.id === ui.selectedNoteId) ?? null);
  /** Entwurfsschlüssel: echte Notiz-ID oder "neu" für den Erstentwurf. */
  const draftKey = $derived(ui.selectedNoteId ?? (ui.isNewNote ? "neu" : null));
  const draft = $derived(draftKey ? drafts[draftKey] : undefined);

  // Entwurf sicherstellen; bestehende Notizen vollständig laden (Task 6.3).
  $effect(() => {
    const key = draftKey;
    if (!key) return;
    draftFor(key);
    if (key !== "neu") {
      loadNoteIntoDraft(key).catch(() => {
        // Ladefehler: Entwurf bleibt leer, Speichern würde überschreiben —
        // der Nutzer sieht den Titel anyway nicht; Fehler kommt beim Save.
      });
    }
  });

  let saveError = $state("");

  /** Speicher-Status für Indicators (Autosave und explizit). */
  const saveState = $derived(
    ui.savingDraft ? "saving" : draft?.dirty ? "dirty" : "saved",
  );

  /** Kategorie des Pills: Entwurf > Liste > aktiver Filter > Standard. */
  const noteCategory = $derived<Category>(
    draft?.category ??
      selected?.category ??
      ui.activeCategory ??
      settings.defaultCategory,
  );

  async function changeCategory(e: Event): Promise<void> {
    const key = draftKey;
    if (!key) return;
    const value = (e.currentTarget as HTMLSelectElement).value as Category;
    try {
      await setNoteCategory(key, value);
      saveError = "";
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    }
  }

  // --- Tag-Zuweisung (Task 2.2) ---------------------------------------------
  // Aktive Tags: Erstentwurf merkt sich die Wahl im Entwurf (gilt beim
  // Anlegen), Bestandsnotizen zeigen die Zuordnung aus der Liste.
  const noteTagIds = $derived.by(() => {
    if (ui.isNewNote) return drafts["neu"]?.tagIds ?? [];
    return selected?.tags.map((t) => t.id) ?? [];
  });

  async function toggleTag(tagId: string): Promise<void> {
    const key = draftKey;
    if (!key) return;
    try {
      await toggleNoteTag(key, tagId);
      saveError = "";
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    }
  }

  function onTitleInput(e: Event): void {
    const key = draftKey;
    if (!key) return;
    draftFor(key).title = (e.currentTarget as HTMLInputElement).value;
    markDraftChanged(key);
  }

  function onBodyChange(json: DocJSON): void {
    const key = draftKey;
    if (!key) return;
    draftFor(key).bodyJson = json;
    markDraftChanged(key);
  }

  // --- Bibelstellen-Erkennung und Leseflächen-Anbindung (Task 8.1/8.4) -----

  /** Klartext des aktuellen Entwurfs (für Wortzahl + Referenz-Liste). */
  const bodyText = $derived.by(() => {
    const key = draftKey;
    if (!key) return "";
    const d = drafts[key];
    if (!d) return "";
    return d.bodyJson ? bodyTextFromDocJSON(d.bodyJson) : d.bodyText;
  });

  const wordCount = $derived(
    bodyText.trim() ? bodyText.trim().split(/\s+/).length : 0,
  );
  const readMinutes = $derived(Math.max(1, Math.ceil(wordCount / 200)));

  /** Erkannte Referenzen des Entwurfs (Text-Reihenfolge). */
  const detectedRefs = $derived(
    parseReferences(bodyText, undefined, settings.wholeWordsOnly).references,
  );
  const refCount = $derived(detectedRefs.length);
  /** „1 geöffnet": die Lesefläche ist aus dieser Notiz heraus offen. */
  const openedCount = $derived(
    reading.open && reading.source === "note" && reading.reference ? 1 : 0,
  );

  /** Referenzliste der Notiz für den Chip „1 von 2 Bibelstellen". */
  function noteRefEntries(): NoteRefEntry[] {
    return detectedRefs.map((r) => ({ book: r.book, body: r.body }));
  }

  function sameBody(a: ReferenceBody, b: ReferenceBody): boolean {
    if (a.chapter !== b.chapter || a.chapterEnd !== b.chapterEnd) return false;
    if (a.verseSegments === null || b.verseSegments === null) {
      return a.verseSegments === b.verseSegments;
    }
    if (a.verseSegments.length !== b.verseSegments.length) return false;
    return a.verseSegments.every(
      (s, i) => s[0] === b.verseSegments![i][0] && s[1] === b.verseSegments![i][1],
    );
  }

  /** Klick auf Inline-Bibelstelle: Lesefläche mit Notiz-Kontext öffnen. */
  function onReferenceActivate(ref: {
    book: number;
    from: number;
    to: number;
    body: ReferenceBody;
  }): void {
    const refs = noteRefEntries();
    const idx = refs.findIndex(
      (e) => e.book === ref.book && sameBody(e.body, ref.body),
    );
    const seg = ref.body.verseSegments?.[0];
    openReference(
      {
        book: ref.book,
        chapter: ref.body.chapter,
        from: seg ? seg[0] : null,
        to: seg ? seg[1] : null,
      },
      { source: "note", body: ref.body, noteRefs: refs, noteRefIndex: idx },
    );
  }

  // Entwurfstext ändert sich: Referenzliste der offenen Lesefläche
  // aktuell halten (Chips „1 von N Bibelstellen").
  $effect(() => {
    if (!reading.open || reading.source !== "note") return;
    const refs = noteRefEntries();
    const idx = Math.min(reading.noteRefIndex, refs.length - 1);
    setNoteRefs(refs, idx);
  });

  /** Explizites Speichern (Button/Strg+S); Autosave läuft über state.svelte. */
  async function saveNow(): Promise<void> {
    const key = draftKey;
    if (!key || !drafts[key]?.dirty) return;
    try {
      await saveDraft(key);
      saveError = "";
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    }
  }

  // --- Markdown-Export dieser Notiz (Task 11.5, OpenSpec data-transfer) ----

  let exporting = $state(false);
  let exportMessage = $state("");
  let exportIsError = $state(false);

  /** Exportiert die aktuelle Notiz als Markdown-Datei (Zielverzeichnis
   *  wählen); ungespeicherte Entwurfsänderungen werden vorher gesichert. */
  async function exportSingleNote(): Promise<void> {
    const key = draftKey;
    if (!key || !ui.selectedNoteId || exporting) return;
    exporting = true;
    exportMessage = "";
    try {
      // Entwurf zuerst sichern, damit der Export den aktuellen Stand enthält.
      if (drafts[key]?.dirty) await saveDraft(key);
      const message = await startMarkdownExport(ui.selectedNoteId);
      if (message) {
        exportMessage = message;
        exportIsError = backupFlow.error !== null && message === backupFlow.error;
      }
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      exporting = false;
    }
  }

  function onKeydown(e: KeyboardEvent): void {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      e.preventDefault();
      void saveNow();
    }
  }

  /** „Heute, 14:32“ / „Gestern, …“ / „27.12.2026, 14:32“ (Mockup-Muster). */
  function formatMetaDate(iso: string): string {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "";
    const now = new Date();
    const time = d.toLocaleTimeString("de-DE", {
      hour: "2-digit",
      minute: "2-digit",
    });
    if (d.toDateString() === now.toDateString()) return `Heute, ${time}`;
    const yesterday = new Date(now);
    yesterday.setDate(now.getDate() - 1);
    if (d.toDateString() === yesterday.toDateString()) {
      return `Gestern, ${time}`;
    }
    return `${d.toLocaleDateString("de-DE")}, ${time}`;
  }

  const metaDate = $derived(selected ? formatMetaDate(selected.updatedAt) : "");

  function savedLabel(): string {
    if (saveState === "saving") return "Speichert …";
    if (saveState === "dirty") return "Ungespeichert";
    return "Gespeichert";
  }
</script>

<svelte:window onkeydown={onKeydown} />

<section
  class={["editor-pane", compact && "compact"]}
  aria-label="Notiz-Editor"
  data-testid="note-editor"
  data-note-id={ui.selectedNoteId ?? ""}
>
  {#if draftKey}
    <header class="editor-top">
      {#if compact}
        <button
          type="button"
          class="icon-btn"
          aria-label="Zurück zur Liste"
          data-testid="editor-back"
          onclick={() => onBack?.()}
        >
          <svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><polyline points="15 18 9 12 15 6" /></svg>
        </button>
        <div class="appbar-titles">
          <span class="appbar-title">{ui.isNewNote ? "Neue Notiz" : "Notiz bearbeiten"}</span>
          <span class="saved-line" role="status" data-testid="editor-saved-line">
            <span class={["dot", saveState === "saving" && "saving"]}></span>
            {savedLabel()}
          </span>
        </div>
      {:else}
        <span class="crumb">
          {selected?.category ?? noteCategory}
          <span class="faint">›</span>
          <b>{draft?.title || (ui.isNewNote ? "Neue Notiz" : "Ohne Titel")}</b>
        </span>
      {/if}
      {#if !settings.autosave}
        {#if draft?.dirty}
          <span class="unsaved-hint" role="status" data-testid="editor-unsaved">
            Ungespeicherte Änderungen
          </span>
        {/if}
        <button
          type="button"
          class="btn-save"
          disabled={!draft?.dirty || ui.savingDraft}
          data-testid="editor-save"
          onclick={saveNow}
        >
          {ui.savingDraft ? "Speichert …" : "Speichern"}
        </button>
      {/if}
      {#if ui.selectedNoteId}
        <button
          type="button"
          class="icon-btn"
          aria-label="Notiz als Markdown exportieren"
          data-testid="editor-markdown-export"
          disabled={exporting}
          onclick={exportSingleNote}
        >
          <svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v12m0 0 4-4m-4 4-4-4" /><path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" /></svg>
        </button>
        <button
          type="button"
          class="icon-btn delete"
          aria-label="Notiz löschen"
          data-testid="editor-delete"
          onclick={() => requestDeleteNote(ui.selectedNoteId as string)}
        >
          <svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M9 7V4h6v3M7 7l1 13h8l1-13" /><path d="M10 11v6M14 11v6" /></svg>
        </button>
      {/if}
    </header>
    <div class="editor-scroll" data-testid="editor-scroll">
      <div class="editor-inner">
        {#snippet noteTagsRow()}
          <div class="note-tags" data-testid="editor-tags">
            {#if tagsState.list.length === 0}
              <span class="tags-hint">Noch keine Tags</span>
            {:else}
              {#each tagsState.list as tag (tag.id)}
                <button
                  type="button"
                  class={["tag-pick", noteTagIds.includes(tag.id) && "on"]}
                  aria-pressed={noteTagIds.includes(tag.id)}
                  data-testid={`editor-tag-${tag.id}`}
                  onclick={() => toggleTag(tag.id)}
                >
                  #{tag.name}
                </button>
              {/each}
            {/if}
            <button
              type="button"
              class="tag-pick tag-pick-add"
              aria-label="Tags verwalten"
              data-testid="editor-tag-manage"
              onclick={() => setTagManagerOpen(true)}
            >
              +
            </button>
          </div>
        {/snippet}
        {#if compact}
          <div class="note-meta compact-meta">
            <label class="sr-only" for="editor-category-compact">Kategorie</label>
            <span class="select-wrap">
              <select
                id="editor-category-compact"
                class="pill pill-select"
                data-testid="editor-category"
                value={noteCategory}
                onchange={changeCategory}
              >
                {#each CATEGORIES as cat (cat)}
                  <option value={cat}>{cat}</option>
                {/each}
              </select>
              <svg class="select-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none"
                stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
                aria-hidden="true"><path d="m6 9 6 6 6-6" /></svg>
            </span>
            {#if metaDate}<span class="meta-date">{metaDate}</span>{/if}
          </div>
          {@render noteTagsRow()}
        {/if}
        <label class="sr-only" for="editor-title">Titel</label>
        <input
          id="editor-title"
          class={["note-title", compact && "phone-title"]}
          type="text"
          placeholder="Titel"
          value={draft?.title ?? ""}
          oninput={onTitleInput}
          data-testid="editor-title"
        />
        {#if !compact}
          <div class="note-meta">
            <label class="sr-only" for="editor-category">Kategorie</label>
            <span class="select-wrap">
              <select
                id="editor-category"
                class="pill pill-select"
                data-testid="editor-category"
                value={noteCategory}
                onchange={changeCategory}
              >
                {#each CATEGORIES as cat (cat)}
                  <option value={cat}>{cat}</option>
                {/each}
              </select>
              <svg class="select-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none"
                stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
                aria-hidden="true"><path d="m6 9 6 6 6-6" /></svg>
            </span>
            {#if metaDate}<span class="meta-date">{metaDate}</span>{/if}
            {#if settings.autosave}
              <span class="saved-dot" role="status" data-testid="editor-saved-dot">
                <span class={["dot", saveState === "saving" && "saving"]}></span>
                {savedLabel()}
              </span>
            {/if}
          </div>
          {@render noteTagsRow()}
        {/if}
        <RichTextEditor
          value={draft?.bodyJson ?? null}
          onChange={onBodyChange}
          testid="editor-body"
          toolbarPlacement={compact ? "bottom" : "top"}
          onReferenceActivate={onReferenceActivate}
          registerInsertApi={setNoteEditorApi}
        />
        {#if saveError}
          <p class="save-error" role="alert" data-testid="editor-error">{saveError}</p>
        {/if}
        {#if exportMessage}
          <p
            class={exportIsError ? "save-error" : "export-ok"}
            role={exportIsError ? "alert" : "status"}
            data-testid="editor-export-message"
          >
            {exportMessage}
          </p>
        {/if}
      </div>
    </div>
  {:else}
    <div class="editor-empty" data-testid="editor-empty">
      <p>Keine Notiz ausgewählt.</p>
      <p class="muted">Wähle links eine Notiz oder lege eine neue an.</p>
    </div>
  {/if}
  {#if draftKey && !compact}
    <div class="editor-status" data-testid="editor-status">
      <span>{wordCount} {wordCount === 1 ? "Wort" : "Wörter"} · ca. {readMinutes} Min. Lesezeit</span>
      <span data-testid="editor-ref-count">
        {refCount} {refCount === 1 ? "Bibelstelle erkannt" : "Bibelstellen erkannt"} · {openedCount} geöffnet
      </span>
    </div>
  {/if}
</section>

<style>
  .editor-pane {
    grid-area: editor;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--panel);
  }
  .editor-top {
    height: 56px;
    border-bottom: 1px solid var(--line);
    padding: 0 16px;
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
  }
  .icon-btn {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    color: var(--muted);
    flex: none;
  }
  /* Touch-Ziele ≥ 44×44 px auf kompakten und mittleren Layouts (Task 3.4). */
  @media (max-width: 1023px) {
    .icon-btn {
      width: 44px;
      height: 44px;
      border-radius: 10px;
    }
  }
  .icon-btn:hover {
    background: var(--panel-2);
    color: var(--text);
  }
  .icon-btn.delete:hover {
    color: var(--danger);
  }
  .icon-btn .ico {
    width: 19px;
    height: 19px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .crumb {
    flex: 1;
    font-size: 12.5px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .crumb b {
    color: var(--text);
    font-weight: 700;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .faint {
    color: var(--faint);
  }
  /* Phone-Appbar (Mockup phone-editor): Titel + Speicher-Zeile. */
  .appbar-titles {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .appbar-title {
    font-size: 14px;
    font-weight: 750;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .saved-line {
    font-size: 10.5px;
    color: var(--accent-dark);
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 1px;
  }
  .btn-save {
    height: 28px;
    padding: 0 11px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--accent-shadow);
    font-weight: 650;
    font-size: 12px;
    flex: none;
  }
  .btn-save:disabled {
    opacity: 0.6;
  }
  @media (max-width: 1023px) {
    .btn-save {
      height: 44px;
      padding: 0 16px;
      border-radius: 10px;
      font-size: 13px;
    }
  }
  .editor-scroll {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .editor-inner {
    max-width: 840px;
    width: 100%;
    margin: 0 auto;
    padding: 20px 24px;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }
  .editor-pane.compact .editor-inner {
    padding: 12px 14px 0;
    max-width: none;
  }
  .note-title {
    font-size: 26px;
    font-weight: 800;
    letter-spacing: -0.03em;
    border: 0;
    background: none;
    color: var(--text);
    padding: 4px 0;
    width: 100%;
    font-family: var(--content-font-family);
  }
  .note-title.phone-title {
    font-size: 20px;
    margin-top: 2px;
  }
  /* Meta-Zeile (Mockup common.css `.note-meta`): Pill, Datum, Speicher-Status. */
  .note-meta {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--muted);
    font-size: 12px;
    margin: 6px 0 14px;
    flex-wrap: wrap;
  }
  .note-meta.compact-meta {
    margin: 4px 0 2px;
  }
  /* Tag-Zeile (Task 2.2): umschaltbare Chips unter der Meta-Zeile. */
  .note-meta + .note-tags {
    margin-top: -8px;
  }
  .note-tags {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0 0 12px;
  }
  .tags-hint {
    font-size: 12px;
    color: var(--faint);
  }
  .tag-pick {
    min-height: 28px;
    padding: 0 10px;
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    background: transparent;
    color: var(--muted);
    font-family: inherit;
    font-size: 11.5px;
    font-weight: 650;
    cursor: pointer;
  }
  .tag-pick:hover {
    border-color: var(--accent);
    color: var(--text);
  }
  .tag-pick.on {
    background: var(--accent-soft);
    border-color: transparent;
    color: var(--accent-dark);
    font-weight: 700;
  }
  .tag-pick-add {
    width: 28px;
    padding: 0;
    display: grid;
    place-items: center;
    font-size: 15px;
    line-height: 1;
    color: var(--accent-dark);
  }
  @media (max-width: 1023px) {
    .tag-pick {
      min-height: 44px;
      font-size: 12.5px;
    }
    .tag-pick-add {
      width: 44px;
      font-size: 17px;
    }
  }
  .pill-select {
    appearance: none;
    -webkit-appearance: none;
    min-height: 28px;
    padding: 0 24px 0 10px;
    border-radius: 8px;
    border: 1px solid transparent;
    font: inherit;
    font-size: 12px;
    font-weight: 650;
    color: var(--accent-dark);
    background: var(--accent-soft);
    cursor: pointer;
  }
  @media (max-width: 1023px) {
    .pill-select {
      min-height: 44px;
      padding: 0 26px 0 14px;
      border-radius: 10px;
    }
  }
  .meta-date {
    color: var(--muted);
  }
  .saved-dot {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--accent-dark);
    font-weight: 600;
    margin-left: auto;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #5b9c7b;
    flex: none;
  }
  .saved-line .dot {
    width: 5px;
    height: 5px;
  }
  .dot.saving {
    background: var(--gold-text);
    animation: pulse 1s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }
  .unsaved-hint {
    font-size: 12px;
    font-weight: 650;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .save-error {
    color: var(--danger);
    font-size: 13px;
  }
  .export-ok {
    color: var(--accent-dark);
    font-size: 13px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .icon-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .editor-empty {
    margin: auto;
    text-align: center;
    color: var(--muted);
    padding: 24px;
  }
  /* Statuszeile unten im Editor-Pane (Mockup desktop `.editor-status`). */
  .editor-status {
    height: 34px;
    border-top: 1px solid var(--line);
    padding: 0 26px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 11px;
    color: var(--faint);
    background: var(--panel-2);
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
  }
</style>