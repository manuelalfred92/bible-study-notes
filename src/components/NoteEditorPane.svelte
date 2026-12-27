<script lang="ts">
  import {
    ui,
    backend,
    draftFor,
    drafts,
    notes,
    refreshNotes,
    setSelectedNoteId,
    setIsNewNote,
  } from "../lib/state.svelte";
  import { settings } from "../lib/settings.svelte";

  /** Im compact-Layout zeigt der Editor einen Zurück-Button (Task 3.3). */
  let {
    compact = false,
    onBack = undefined,
  }: { compact?: boolean; onBack?: (() => void) | undefined } = $props();

  const selected = $derived(notes.find((n) => n.id === ui.selectedNoteId) ?? null);
  /** Entwurfsschlüssel: echte Notiz-ID oder "neu" für den Erstentwurf. */
  const draftKey = $derived(ui.selectedNoteId ?? (ui.isNewNote ? "neu" : null));
  // Entwurf beim Erstbetreten einer bestehenden Notiz mit gespeichertem
  // Inhalt füllen; für neue Entwürfe gibt es noch nichts zu laden.
  $effect(() => {
    const id = ui.selectedNoteId;
    if (!id || ui.isNewNote) return;
    const draft = draftFor(id);
    if (draft.title === "" && draft.bodyText === "") {
      const note = notes.find((n) => n.id === id);
      if (note && note.snippet) {
        // Snippet ist gekürzt; der Volltext kommt aus dem Backend.
        backend.getNote(id).then((full) => {
          draft.title = full.title;
          draft.bodyText = full.bodyText;
        }).catch(() => {});
      }
    }
  });

  let saving = $state(false);
  let saveError = $state("");
  /**
   * Ungespeicherte Änderungen (Task 5.4): relevant nur im Modus ohne
   * „Automatisch speichern“ — dann zeigt der Editor einen Hinweis bis zum
   * expliziten Speichern (Strg+S/Leeren des Entwurfs folgt mit Task 6.3).
   */
  let dirty = $state(false);

  // Beim Wechsel von Notiz/Entwurf gilt der Inhalt wieder als gespeichert
  // (oder es wurde noch nichts geschrieben).
  $effect(() => {
    void draftKey;
    dirty = false;
  });

  async function save(): Promise<void> {
    const key = draftKey;
    if (!key) return;
    const draft = draftFor(key);
    saving = true;
    saveError = "";
    try {
      const existingId = ui.selectedNoteId;
      if (existingId && notes.some((n) => n.id === existingId)) {
        await backend.updateNote(existingId, { title: draft.title, bodyText: draft.bodyText });
      } else {
        const created = await backend.createNote({
          title: draft.title || "Ohne Titel",
          category: ui.activeCategory ?? settings.defaultCategory,
          bodyText: draft.bodyText,
        });
        // Entwurf vom Platzhalter "neu" auf die echte ID umziehen und
        // umschalten, damit weiterschreiben kann.
        const fresh = draftFor(created.id);
        fresh.title = created.title;
        fresh.bodyText = draft.bodyText;
        if (key === "neu") delete drafts["neu"];
        setSelectedNoteId(created.id);
        setIsNewNote(false);
      }
      await refreshNotes();
      dirty = false;
    } catch (err) {
      saveError = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }
</script>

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
      {/if}
      <span class="crumb">{selected?.category ?? ui.activeCategory ?? "Neue Notiz"}</span>
      {#if !settings.autosave && dirty}
        <span class="unsaved-hint" role="status" data-testid="editor-unsaved">
          Ungespeicherte Änderungen
        </span>
      {/if}
      <button
        type="button"
        class="btn-save"
        disabled={saving}
        data-testid="editor-save"
        onclick={save}
      >
        {saving ? "Speichert …" : "Speichern"}
      </button>
    </header>
    <div class="editor-scroll" data-testid="editor-scroll">
      <div class="editor-inner">
        <label class="sr-only" for="editor-title">Titel</label>
        <input
          id="editor-title"
          class="note-title"
          type="text"
          placeholder="Titel"
          value={drafts[draftKey ?? ""]?.title ?? ""}
          oninput={(e) => {
            draftFor(draftKey ?? "").title = (e.currentTarget as HTMLInputElement).value;
            dirty = true;
          }}
          data-testid="editor-title"
        />
        <label class="sr-only" for="editor-body">Notiztext</label>
        <textarea
          id="editor-body"
          class="note-body"
          placeholder="Notiztext …"
          value={drafts[draftKey ?? ""]?.bodyText ?? ""}
          oninput={(e) => {
            draftFor(draftKey ?? "").bodyText = (e.currentTarget as HTMLTextAreaElement).value;
            dirty = true;
          }}
          data-testid="editor-body"
        ></textarea>
        {#if saveError}
          <p class="save-error" role="alert" data-testid="editor-error">{saveError}</p>
        {/if}
      </div>
    </div>
  {:else}
    <div class="editor-empty" data-testid="editor-empty">
      <p>Keine Notiz ausgewählt.</p>
      <p class="muted">Wähle links eine Notiz oder lege eine neue an.</p>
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
    width: 44px;
    height: 44px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  .crumb {
    flex: 1;
    font-size: 12.5px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .btn-save {
    height: 44px;
    padding: 0 16px;
    border-radius: 12px;
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--accent-shadow);
    font-weight: 650;
    font-size: 13.5px;
  }
  .btn-save:disabled {
    opacity: 0.6;
  }
  .editor-scroll {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
  }
  .editor-inner {
    max-width: 840px;
    margin: 0 auto;
    padding: 20px 24px;
    display: flex;
    flex-direction: column;
    gap: 12px;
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
  }
  .note-body {
    border: 0;
    background: none;
    color: var(--text);
    font-family: var(--content-font-family);
    font-size: var(--content-font-size);
    line-height: var(--content-line-height);
    min-height: 40vh;
    resize: none;
    width: 100%;
  }
  /* Kompakt-Layout: Notiztext niemals unter 16px (Task 4.4). */
  .editor-pane.compact .note-body {
    font-size: max(16px, var(--content-font-size));
  }
  .save-error {
    color: var(--danger);
    font-size: 13px;
  }
  /* Hinweis auf ungespeicherte Änderungen (Task 5.4, autosave aus). */
  .unsaved-hint {
    font-size: 12px;
    font-weight: 650;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .editor-empty {
    margin: auto;
    text-align: center;
    color: var(--muted);
    padding: 24px;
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