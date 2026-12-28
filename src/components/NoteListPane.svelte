<script lang="ts">
  import { untrack } from "svelte";
  import {
    ui,
    notes,
    categoryCounts,
    tagsState,
    requestSelectNote,
    requestNewNote,
    requestDeleteNote,
    refreshNotes,
    refreshTags,
    setActiveCategory,
    setActiveTag,
    setTagManagerOpen,
    setSearchQuery,
    type Category,
    type Tag,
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

  // --- Tag-Filter (Task 2.3) ------------------------------------------------
  // Gleiche Listbox-Muster wie der Kategorie-Filter; Optionen sind
  // „Alle Tags" plus alle vorhandenen Tags mit ihrem Zähler.
  const tagOptions = $derived<(Tag | null)[]>([
    null,
    ...tagsState.list,
  ]);
  const activeTag = $derived(
    tagsState.list.find((t) => t.id === ui.activeTagId) ?? null,
  );

  /** Zähler eines Tags; „Alle Tags" zählt alle Notizen (wie Kategorien). */
  function tagCountFor(id: string | null): number {
    if (id === null) return countFor(null);
    return tagsState.counts[id] ?? 0;
  }

  function chooseTag(id: string | null): void {
    setActiveTag(id);
  }

  let tagOpen = $state(false);
  let tagActiveIndex = $state(0);
  let tagFilterEl: HTMLDivElement | undefined = $state();
  let tagTriggerEl: HTMLButtonElement | undefined = $state();

  function indexOfTagOption(id: string | null): number {
    return tagOptions.findIndex((t) => (t === null ? null : t.id) === id);
  }

  function openTagMenu(): void {
    tagActiveIndex = Math.max(0, indexOfTagOption(ui.activeTagId));
    tagOpen = true;
  }

  function closeTagMenu(): void {
    tagOpen = false;
    tagTriggerEl?.focus();
  }

  function selectTagAt(i: number): void {
    const opt = tagOptions[i];
    chooseTag(opt === null ? null : opt.id);
    tagOpen = false;
    tagTriggerEl?.focus();
  }

  function onTagTriggerKeydown(e: KeyboardEvent): void {
    switch (e.key) {
      case "ArrowDown":
      case "ArrowUp": {
        e.preventDefault();
        if (!tagOpen) {
          openTagMenu();
        } else {
          const delta = e.key === "ArrowDown" ? 1 : -1;
          tagActiveIndex =
            (tagActiveIndex + delta + tagOptions.length) % tagOptions.length;
        }
        break;
      }
      case "Home":
        if (tagOpen) {
          e.preventDefault();
          tagActiveIndex = 0;
        }
        break;
      case "End":
        if (tagOpen) {
          e.preventDefault();
          tagActiveIndex = tagOptions.length - 1;
        }
        break;
      case "Enter":
      case " ":
        e.preventDefault();
        if (tagOpen) selectTagAt(tagActiveIndex);
        else openTagMenu();
        break;
      case "Tab":
        tagOpen = false;
        break;
    }
  }

  // Klick außerhalb und Escape schließen auch das Tag-Menü.
  $effect(() => {
    if (!tagOpen) return;
    const onPointer = (e: PointerEvent) => {
      if (tagFilterEl && !tagFilterEl.contains(e.target as Node)) tagOpen = false;
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeTagMenu();
    };
    document.addEventListener("pointerdown", onPointer, true);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("pointerdown", onPointer, true);
      document.removeEventListener("keydown", onKey);
    };
  });

  // Tags beim Mount laden (Liste + Zähler).
  $effect(() => {
    refreshTags();
  });

  // Eigene Dropdown-Listbox statt nativem <select>: das Popup nativer
  // Auswahlfelder wird unter WebKitGTK vom Betriebssystem gezeichnet und
  // lässt sich nicht an das App-Design anpassen.
  let open = $state(false);
  let activeIndex = $state(0);
  let filterEl: HTMLDivElement | undefined = $state();
  let triggerEl: HTMLButtonElement | undefined = $state();

  function indexOfCategory(c: Category | null): number {
    return categories.indexOf(c);
  }

  function openMenu(): void {
    activeIndex = Math.max(0, indexOfCategory(ui.activeCategory));
    open = true;
  }

  function closeMenu(): void {
    open = false;
    triggerEl?.focus();
  }

  function selectAt(i: number): void {
    chooseCategory(categories[i]);
    open = false;
    triggerEl?.focus();
  }

  function onTriggerKeydown(e: KeyboardEvent): void {
    switch (e.key) {
      case "ArrowDown":
      case "ArrowUp": {
        e.preventDefault();
        if (!open) {
          openMenu();
        } else {
          const delta = e.key === "ArrowDown" ? 1 : -1;
          activeIndex = (activeIndex + delta + categories.length) % categories.length;
        }
        break;
      }
      case "Home":
        if (open) {
          e.preventDefault();
          activeIndex = 0;
        }
        break;
      case "End":
        if (open) {
          e.preventDefault();
          activeIndex = categories.length - 1;
        }
        break;
      case "Enter":
      case " ":
        e.preventDefault();
        if (open) selectAt(activeIndex);
        else openMenu();
        break;
      case "Tab":
        open = false;
        break;
    }
  }

  // Klick außerhalb und Escape schließen das Menü.
  $effect(() => {
    if (!open) return;
    const onPointer = (e: PointerEvent) => {
      if (filterEl && !filterEl.contains(e.target as Node)) open = false;
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeMenu();
    };
    document.addEventListener("pointerdown", onPointer, true);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("pointerdown", onPointer, true);
      document.removeEventListener("keydown", onKey);
    };
  });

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

  <div class="cat-filter" bind:this={filterEl}>
    <button
      type="button"
      class={["cat-trigger", ui.activeCategory && "active"]}
      role="combobox"
      aria-expanded={open}
      aria-haspopup="listbox"
      aria-controls="category-list"
      aria-activedescendant={open ? `category-opt-${activeIndex}` : undefined}
      aria-label="Kategorie filtern"
      data-testid="cat-chips"
      onclick={() => (open ? closeMenu() : openMenu())}
      onkeydown={onTriggerKeydown}
    >
      <span>{label(ui.activeCategory)} ({countFor(ui.activeCategory)})</span>
      <svg class="cat-chevron" viewBox="0 0 24 24" fill="none"
        stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
        aria-hidden="true"><path d="m6 9 6 6 6-6" /></svg>
    </button>

    {#if open}
      <div id="category-list" class="cat-menu" role="listbox" aria-label="Kategorien">
        {#each categories as cat, i (label(cat))}
          <button
            type="button"
            id={`category-opt-${i}`}
            role="option"
            aria-selected={ui.activeCategory === cat}
            class={[
              "cat-option",
              ui.activeCategory === cat && "selected",
              activeIndex === i && "focused",
            ]}
            onmouseenter={() => (activeIndex = i)}
            onclick={() => selectAt(i)}
          >
            <span>{label(cat)}</span>
            <span class="cat-count">{countFor(cat)}</span>
            {#if ui.activeCategory === cat}
              <svg class="cat-check" viewBox="0 0 24 24" aria-hidden="true">
                <polyline points="20 6 9 17 4 12" />
              </svg>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>

  <div class="tag-filter" bind:this={tagFilterEl}>
    <button
      type="button"
      class={["cat-trigger", "tag-trigger", activeTag && "active"]}
      role="combobox"
      aria-expanded={tagOpen}
      aria-haspopup="listbox"
      aria-controls="tag-list"
      aria-activedescendant={tagOpen ? `tag-opt-${tagActiveIndex}` : undefined}
      aria-label="Nach Tag filtern"
      data-testid="tag-filter"
      onclick={() => (tagOpen ? closeTagMenu() : openTagMenu())}
      onkeydown={onTagTriggerKeydown}
    >
      <span>{activeTag ? activeTag.name : "Alle Tags"} ({tagCountFor(ui.activeTagId)})</span>
      <svg class="cat-chevron" viewBox="0 0 24 24" fill="none"
        stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
        aria-hidden="true"><path d="m6 9 6 6 6-6" /></svg>
    </button>
    <button
      type="button"
      class="icon-btn tag-manage"
      aria-label="Tags verwalten"
      data-testid="tag-manage"
      onclick={() => setTagManagerOpen(true)}
    >
      <svg class="ico ico-sm" viewBox="0 0 24 24" fill="none"
        stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
        aria-hidden="true">
        <path d="M12 2H2v10l9.3 9.3a1 1 0 0 0 1.4 0l8.6-8.6a1 1 0 0 0 0-1.4Z" />
        <circle cx="7" cy="7" r="1.5" />
      </svg>
    </button>

    {#if tagOpen}
      <div id="tag-list" class="cat-menu tag-menu" role="listbox" aria-label="Tags">
        {#each tagOptions as tag, i (tag === null ? "__all__" : tag.id)}
          <button
            type="button"
            id={`tag-opt-${i}`}
            role="option"
            aria-selected={(tag === null ? null : tag.id) === ui.activeTagId}
            class={[
              "cat-option",
              (tag === null ? null : tag.id) === ui.activeTagId && "selected",
              tagActiveIndex === i && "focused",
            ]}
            onmouseenter={() => (tagActiveIndex = i)}
            onclick={() => selectTagAt(i)}
          >
            <span>{tag === null ? "Alle Tags" : tag.name}</span>
            <span class="cat-count">{tagCountFor(tag === null ? null : tag.id)}</span>
            {#if (tag === null ? null : tag.id) === ui.activeTagId}
              <svg class="cat-check" viewBox="0 0 24 24" aria-hidden="true">
                <polyline points="20 6 9 17 4 12" />
              </svg>
            {/if}
          </button>
        {/each}
        <button
          type="button"
          class="cat-option tag-manage-option"
          data-testid="tag-manage-option"
          onclick={() => {
            tagOpen = false;
            setTagManagerOpen(true);
          }}
        >
          <span>Tags verwalten …</span>
        </button>
      </div>
    {/if}
  </div>

  <div class="list-scroll" bind:this={scrollEl} data-testid="list-scroll">
    {#if !ui.notesLoaded}
      <p class="empty">Lokaler Speicher wird vorbereitet …</p>
    {:else if notes.length === 0}
      {#if ui.activeTagId}
        <p class="empty" data-testid="list-empty-tag">
          Keine Notizen mit diesem Tag.
        </p>
      {:else}
        <p class="empty" data-testid="list-empty">Keine Notizen gefunden.</p>
      {/if}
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
            <span class="card-meta">
              <span class="mini-chip">{note.category}</span>
              {#if note.tags.length > 0}
                <span class="card-tags" data-testid={`note-tags-${note.id}`}>
                  {#each note.tags as tag (tag.id)}
                    <span class="tag-chip">#{tag.name}</span>
                  {/each}
                </span>
              {/if}
            </span>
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
    width: 30px;
    height: 30px;
    border-radius: 8px;
    display: grid;
    place-items: center;
  }
  .new-note {
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--accent-shadow);
  }
  /* Touch-Ziele ≥ 44×44 px auf kompakten und mittleren Layouts (Task 3.4). */
  @media (max-width: 1023px) {
    .icon-btn {
      width: 44px;
      height: 44px;
      border-radius: 10px;
    }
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
  /* Kategorie-Dropdown unter der Suche: gleiche Breite UND Höhe wie das
     Suchfeld (44 px, 14 px Innenabstand), im Button-Look; das offene Menü
     überlagert die Liste mit denselben Flächen/Linien/Tokens. */
  .cat-filter {
    position: relative;
    padding: 0 14px 10px;
    flex: none;
  }
  .cat-trigger {
    width: 100%;
    height: 44px;
    padding: 0 12px;
    border: 1px solid transparent;
    border-radius: 10px;
    background: var(--panel-3);
    color: var(--muted);
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 650;
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
    cursor: pointer;
  }
  .cat-trigger:hover {
    border-color: var(--line-strong);
    color: var(--text);
  }
  .cat-trigger.active,
  .cat-trigger.active:hover {
    background: var(--accent);
    border-color: transparent;
    color: var(--on-accent);
    box-shadow: var(--accent-shadow);
  }
  .cat-chevron {
    width: 15px;
    height: 15px;
    margin-left: auto;
    flex: none;
    transition: transform 0.15s ease;
  }
  .cat-trigger[aria-expanded="true"] .cat-chevron {
    transform: rotate(180deg);
  }
  .cat-menu {
    position: absolute;
    top: calc(100% - 10px);
    left: 14px;
    right: 14px;
    z-index: 40;
    padding: 5px;
    border: 1px solid var(--line-strong);
    border-radius: 11px;
    background: var(--panel);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .cat-option {
    width: 100%;
    height: 44px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--muted);
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 650;
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
    cursor: pointer;
  }
  .cat-option.focused,
  .cat-option:hover {
    background: var(--panel-3);
    color: var(--text);
  }
  .cat-option.selected {
    background: var(--accent-soft);
    color: var(--accent-dark);
    font-weight: 700;
  }
  .cat-option.selected.focused,
  .cat-option.selected:hover {
    background: var(--accent-soft-2);
  }
  .cat-count {
    margin-left: auto;
    font-size: 11.5px;
    font-weight: 650;
    color: var(--faint);
  }
  .cat-option.selected .cat-count {
    color: var(--accent-dark);
  }
  .cat-check {
    width: 16px;
    height: 16px;
    stroke: currentColor;
    fill: none;
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
    flex: none;
  }
  /* Tag-Filter unter dem Kategorie-Dropdown (Task 2.3): gleicher Look,
     plus Verwaltungs-Icon rechts. */
  .tag-filter {
    position: relative;
    padding: 0 14px 10px;
    flex: none;
    display: flex;
    gap: 8px;
  }
  .tag-trigger {
    flex: 1;
    min-width: 0;
  }
  .tag-manage {
    flex: none;
    border: 1px solid var(--line-strong);
    background: var(--panel-3);
    color: var(--muted);
  }
  .tag-manage:hover {
    border-color: var(--line-strong);
    color: var(--text);
    background: var(--panel-3);
  }
  .tag-menu {
    top: calc(100% - 6px);
    left: 14px;
    right: 14px;
  }
  .tag-manage-option {
    border-top: 1px solid var(--line);
    border-radius: 0 0 8px 8px;
    margin-top: 2px;
    padding-top: 0;
    color: var(--accent-dark);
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
    width: 30px;
    height: 30px;
    border-radius: 8px;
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
  @media (max-width: 1023px) {
    .note-delete {
      width: 44px;
      height: 44px;
      border-radius: 10px;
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
    font-weight: 700;
    color: var(--accent-dark);
    background: var(--accent-soft);
    border-radius: 6px;
    padding: 3px 7px;
  }
  /* Kategorie-Chip + Tag-Chips auf der Karte (Task 2.2). */
  .card-meta {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 5px;
  }
  .card-tags {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 4px;
    min-width: 0;
  }
  .tag-chip {
    font-size: 10.5px;
    font-weight: 650;
    color: var(--muted);
    background: var(--panel-3);
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 2px 6px;
    max-width: 120px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>