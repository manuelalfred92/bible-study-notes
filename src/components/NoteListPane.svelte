<script lang="ts">
  import { untrack } from "svelte";
  import {
    ui,
    notes,
    categoryCounts,
    requestSelectNote,
    requestNewNote,
    requestDeleteNote,
    refreshNotes,
    setActiveCategory,
    setSearchQuery,
    type Category,
  } from "../lib/state.svelte";

  const categories: (Category | null)[] = [null, "Allgemein", "Arbeitsheft", "Kongress"];
  const label = (c: Category | null) => c ?? "Alle";

  /** Anzahl je Chip; „Alle“ ist die Summe der Kategorien. */
  function countFor(c: Category | null): number {
    if (c === null) {
      return categories
        .slice(1)
        .reduce((sum, k) => sum + (categoryCounts[k as Category] ?? 0), 0);
    }
    return categoryCounts[c] ?? 0;
  }

  function chooseCategory(c: Category | null): void {
    setActiveCategory(c);
    refreshNotes();
  }

  // Scrollposition der Liste merken und beim (Re-)Mount wiederherstellen,
  // damit der Listen-Scroll beim Wechsel List ↔ Editor bzw. über
  // Bereichswechsel erhalten bleibt (Task 3.5).
  let scrollEl: HTMLDivElement | undefined = $state();
  $effect(() => {
    const el = scrollEl;
    if (!el) return;
    // untrack: listScrollTop darf das Effect nicht neu auslösen, sonst
    // würde bei jedem Scroll-Event der Listener neu registriert.
    el.scrollTop = untrack(() => ui.listScrollTop);
    const onScroll = () => {
      ui.listScrollTop = el.scrollTop;
    };
    el.addEventListener("scroll", onScroll, { passive: true });
    return () => el.removeEventListener("scroll", onScroll);
  });
</script>

<section class="note-list-pane" aria-label="Notizliste" data-testid="note-list">
  <header class="list-head">
    <h2 class="list-title">Notizen</h2>
    <button
      type="button"
      class="icon-btn new-note"
      aria-label="Neue Notiz"
      data-testid="new-note"
      onclick={() => requestNewNote()}
    >
      <svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><line x1="12" y1="5" x2="12" y2="19" /><line x1="5" y1="12" x2="19" y2="12" /></svg>
    </button>
  </header>

  <div class="search-box">
    <svg class="ico ico-sm" viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="8" /><line x1="21" y1="21" x2="16.65" y2="16.65" /></svg>
    <input
      type="search"
      placeholder="Notizen durchsuchen…"
      aria-label="Notizen durchsuchen"
      value={ui.searchQuery}
      oninput={(e) => {
        setSearchQuery((e.currentTarget as HTMLInputElement).value);
        refreshNotes();
      }}
      data-testid="note-search"
    />
  </div>

  <div class="cat-chips" role="group" aria-label="Kategorie filtern" data-testid="cat-chips">
    {#each categories as cat (label(cat))}
      <button
        type="button"
        class={["chip", ui.activeCategory === cat && "active"]}
        aria-pressed={ui.activeCategory === cat}
        onclick={() => chooseCategory(cat)}
      >
        {label(cat)} <span class="chip-count">{countFor(cat)}</span>
      </button>
    {/each}
  </div>

  <div class="list-scroll" bind:this={scrollEl} data-testid="list-scroll">
    {#if !ui.notesLoaded}
      <p class="empty">Lokaler Speicher wird vorbereitet …</p>
    {:else if notes.length === 0}
      <p class="empty" data-testid="list-empty">Keine Notizen gefunden.</p>
    {:else}
      {#each notes as note (note.id)}
        <article class={["note-card", ui.selectedNoteId === note.id && "active"]}>
          <button
            type="button"
            class="note-card-hit"
            data-testid={`note-card-${note.id}`}
            onclick={() => requestSelectNote(note.id)}
          >
            <span class="note-card-title">{note.title}</span>
            <span class="note-card-snippet">{note.snippet}</span>
            <span class="mini-chip">{note.category}</span>
          </button>
          <button
            type="button"
            class="note-delete"
            aria-label={`Notiz „${note.title}“ löschen`}
            data-testid={`note-delete-${note.id}`}
            onclick={() => requestDeleteNote(note.id)}
          >
            <svg class="ico ico-sm" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M9 7V4h6v3M7 7l1 13h8l1-13" /><path d="M10 11v6M14 11v6" /></svg>
          </button>
        </article>
      {/each}
    {/if}
  </div>
</section>

<style>
  .note-list-pane {
    grid-area: list;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--panel);
    border-right: 1px solid var(--line);
  }
  .list-head {
    padding: 16px 16px 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .list-title {
    font-size: 20px;
    font-weight: 800;
    letter-spacing: -0.03em;
    margin: 0;
  }
  .icon-btn {
    width: 44px;
    height: 44px;
    border-radius: 12px;
    display: grid;
    place-items: center;
  }
  .new-note {
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--accent-shadow);
  }
  .search-box {
    margin: 4px 14px 10px;
    height: 44px;
    border-radius: 12px;
    background: var(--panel-2);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    color: var(--muted);
  }
  .search-box input {
    border: 0;
    background: none;
    flex: 1;
    min-width: 0;
    font: inherit;
    color: var(--text);
    outline: none;
  }
  .cat-chips {
    display: flex;
    gap: 7px;
    padding: 0 14px 10px;
    overflow-x: auto;
    flex: none;
  }
  .chip {
    min-height: 44px;
    padding: 0 14px;
    border-radius: 999px;
    display: inline-flex;
    align-items: center;
    font-size: 12.5px;
    font-weight: 650;
    color: var(--muted);
    background: var(--panel-2);
    white-space: nowrap;
  }
  .chip.active {
    background: var(--accent);
    color: var(--on-accent);
  }
  .chip-count {
    font-weight: 600;
    opacity: 0.75;
    margin-left: 3px;
  }
  .list-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 0 12px 12px;
    min-height: 0;
  }
  .empty {
    color: var(--faint);
    text-align: center;
    padding: 32px 16px;
    font-size: 13.5px;
  }
  .note-card {
    position: relative;
    border: 1px solid transparent;
    border-radius: 14px;
    margin-bottom: 6px;
  }
  .note-card.active {
    background: var(--panel-2);
    border-color: var(--line);
  }
  .note-card-hit {
    width: 100%;
    text-align: left;
    padding: 11px 12px;
    padding-right: 48px;
    display: flex;
    flex-direction: column;
    gap: 5px;
    border-radius: 14px;
  }
  .note-delete {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 44px;
    height: 44px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    color: var(--faint);
    opacity: 0;
    pointer-events: none;
  }
  .note-card:hover .note-delete,
  .note-card:focus-within .note-delete,
  .note-delete:focus-visible {
    opacity: 1;
    pointer-events: auto;
  }
  .note-delete:hover {
    color: var(--danger);
    background: var(--panel-3);
  }
  /* Auf Touch-Geräten ohne Hover ist der Button immer erreichbar. */
  @media (hover: none) {
    .note-delete {
      opacity: 1;
      pointer-events: auto;
    }
  }
  .note-card-title {
    font-size: 13.5px;
    font-weight: 700;
    line-height: 1.3;
  }
  .note-card-snippet {
    font-size: 12px;
    line-height: 1.45;
    color: var(--muted);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .mini-chip {
    align-self: flex-start;
    font-size: 10.5px;
    font-weight: 650;
    color: var(--accent-dark);
    background: var(--accent-soft);
    border-radius: 6px;
    padding: 2px 6px;
  }
</style>