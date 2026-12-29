<script lang="ts">
  /**
   * Ordner-Baum über Suche + Kategorie-Filter (Spec: note-folders — Folder
   * tree): geflachte Liste mit Einrückung pro `depth` (kein verschachteltes
   * DOM), Wurzel „Alle Notizen“ mit der Gesamtzahl aller Notizen. Der Badge
   * zeigt die REKURSIVE Zahl — sie passt zum Filterverhalten (Ordner =
   * Ordner + alle Unterordner); die direkte Zahl steht im Tooltip.
   * Klick setzt den Ordner-Filter, die Wurzel hebt ihn auf.
   *
   * Task 6.1 ergänzt pro Ordnerzeile ein ⋯-Menü („Umbenennen“ / „Löschen“)
   * mit Inline-Umbenennung (Enter/Escape, Konfliktnahme aus dem Backend) —
   * die Lösch-Bestätigung läuft global über `ui.folderDeleteId`.
   */
  import {
    foldersState,
    ui,
    setActiveFolder,
    renameFolder,
    requestDeleteFolder,
  } from "../lib/state.svelte";
  import { platform } from "../lib/platform.svelte";
  import type { FolderNode } from "../lib/api";
  import FolderTreeMenu from "./FolderTreeMenu.svelte";

  // --- ⋯-Menü (lokal: nur ein Menüpunkt zur Zeit offen) ---------------------
  let menuFolder = $state<{ id: string; name: string; x: number; y: number } | null>(
    null,
  );

  function openMenu(folder: FolderNode, x: number, y: number): void {
    menuFolder = { id: folder.id, name: folder.name, x, y };
  }

  function closeMenu(): void {
    menuFolder = null;
  }

  // --- Inline-Umbenennung (lokal, kein UI-State: nur dieser Baum editiert) --
  let renamingId = $state<string | null>(null);
  let renameDraft = $state("");
  let renameError = $state<string | null>(null);
  let renameInput = $state<HTMLInputElement | undefined>(undefined);

  $effect(() => {
    // Fokus + Textauswahl, sobald die Umbenennung startet.
    if (renamingId !== null) {
      renameInput?.focus();
      renameInput?.select();
    }
  });

  function startRename(folder: FolderNode): void {
    closeMenu();
    renamingId = folder.id;
    renameDraft = folder.name;
    renameError = null;
  }

  function cancelRename(): void {
    renamingId = null;
    renameError = null;
  }

  async function commitRename(): Promise<void> {
    const id = renamingId;
    if (id === null) return;
    const name = renameDraft.trim();
    if (!name) {
      // Spiegel der Rust-Validierung: leerer Name wird abgefangen, bevor
      // das Backend grünes Licht geben könnte.
      renameError = "Der Ordner-Name darf nicht leer sein.";
      return;
    }
    try {
      await renameFolder(id, name);
      renamingId = null;
      renameError = null;
    } catch (e) {
      // Backend-Fehler sind deutsch (u. a. Namenskollision je Parent).
      renameError = e instanceof Error ? e.message : "Umbenennen fehlgeschlagen.";
    }
  }

  function onRenameKeydown(e: KeyboardEvent): void {
    if (e.key === "Enter") {
      e.preventDefault();
      void commitRename();
    } else if (e.key === "Escape") {
      e.preventDefault();
      cancelRename();
    }
  }
</script>

<nav class="folder-tree" aria-label="Nach Ordner filtern" data-testid="folder-tree">
  <button
    type="button"
    class={["tree-entry", ui.activeFolderId === null && "selected"]}
    aria-pressed={ui.activeFolderId === null}
    title="Alle Notizen, unabhängig vom Ordner"
    data-testid="folder-root"
    onclick={() => setActiveFolder(null)}
  >
    <svg class="tree-ico" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M4 6h16M4 12h16M4 18h10" />
    </svg>
    <span class="tree-name">Alle Notizen</span>
    <span class="tree-count" data-testid="folder-count-root">{foldersState.rootCount}</span>
  </button>

  {#each foldersState.list as folder (folder.id)}
    {#if renamingId === folder.id}
      <!-- Umbenennen-Zeile ersetzt die Filter-Schaltfläche. -->
      <div class="tree-row" style:--depth={folder.depth} data-depth={folder.depth}>
        <input
          class="rename-input"
          type="text"
          bind:value={renameDraft}
          aria-label={`Ordner „${folder.name}“ umbenennen`}
          data-testid="folder-rename-input"
          onkeydown={onRenameKeydown}
        />
        <button
          type="button"
          class="rename-check"
          title="Umbenennen bestätigen"
          disabled={!renameDraft.trim()}
          data-testid="folder-rename-confirm"
          onclick={() => void commitRename()}
        >
          <svg class="rename-ico" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M4 12.5l5 5L20 6.5" />
          </svg>
        </button>
        <button
          type="button"
          class="rename-x"
          title="Umbenennen abbrechen"
          data-testid="folder-rename-cancel"
          onclick={cancelRename}
        >
          <svg class="rename-ico" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M6 6l12 12M18 6L6 18" />
          </svg>
        </button>
      </div>
      {#if renameError}
        <div class="rename-error" data-testid="folder-rename-error">{renameError}</div>
      {/if}
    {:else}
      <div class="tree-row" style:--depth={folder.depth} data-depth={folder.depth}>
        <button
          type="button"
          class={[
            "tree-entry",
            "tree-folder",
            ui.activeFolderId === folder.id && "selected",
          ]}
          aria-pressed={ui.activeFolderId === folder.id}
          style:--depth={folder.depth}
          data-depth={folder.depth}
          title={`${folder.noteCount} im Ordner direkt, ${folder.totalCount} inklusive Unterordner`}
          data-testid={`folder-${folder.id}`}
          onclick={() => setActiveFolder(folder.id)}
        >
          <svg class="tree-ico" viewBox="0 0 24 24" aria-hidden="true">
            <path
              d="M3 8V6a2 2 0 0 1 2-2h4.5a2 2 0 0 1 1.4.6L12.4 6H19a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"
            />
          </svg>
          <span class="tree-name">{folder.name}</span>
          <span class="tree-count" data-testid={`folder-count-${folder.id}`}>
            {folder.totalCount}
          </span>
        </button>
        <button
          type="button"
          class={["tree-more", platform() === "android" && "touch-always"]}
          aria-label={`Aktionen für Ordner „${folder.name}“`}
          data-testid={`folder-more-${folder.id}`}
          onclick={(e) => {
            const r = e.currentTarget.getBoundingClientRect();
            openMenu(folder, r.left, r.bottom);
          }}
        >
          <svg class="tree-more-ico" viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="5" cy="12" r="1.4" fill="currentColor" stroke="none" />
            <circle cx="12" cy="12" r="1.4" fill="currentColor" stroke="none" />
            <circle cx="19" cy="12" r="1.4" fill="currentColor" stroke="none" />
          </svg>
        </button>
      </div>
    {/if}
  {/each}
</nav>

{#if menuFolder}
  <FolderTreeMenu
    x={menuFolder.x}
    y={menuFolder.y}
    folderName={menuFolder.name}
    onRename={() => {
      const f = foldersState.list.find((o) => o.id === menuFolder?.id);
      if (f) startRename(f);
    }}
    onDelete={() => {
      const id = menuFolder?.id;
      closeMenu();
      if (id) requestDeleteFolder(id);
    }}
    onClose={closeMenu}
  />
{/if}

<style>
  /* eigener Scrollbereich, damit ein langer Baum die Notizliste nie
     verdrängt (viele Ordner bleiben bedienbar). */
  .folder-tree {
    flex: none;
    padding: 0 14px 10px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 30vh;
    overflow-y: auto;
  }
  /* Zeile = Filter-Schaltfläche + ⋯-Button (Nacheinander im Flex, damit
     existing Tests auf `folder-${id}` klicken können). */
  .tree-row {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .tree-row .tree-entry {
    flex: 1;
    min-width: 0;
  }
  .tree-entry {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 10px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--muted);
    font-family: inherit;
    font-size: 0.84375rem;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .tree-entry:hover {
    background: var(--panel-3);
    color: var(--text);
  }
  /* Einrückung pro Baumtiefe (JS-Variable `--depth` vom Template); jsdom
     rechnet calc() nicht — der Test prüft data-depth + diese Quelle. */
  .tree-folder {
    padding-left: calc(10px + (var(--depth, 0) + 1) * 14px);
  }
  .tree-entry.selected {
    background: var(--accent-soft);
    color: var(--accent-dark);
    font-weight: 700;
  }
  .tree-entry.selected:hover {
    background: var(--accent-soft-2);
  }
  .tree-ico {
    width: 15px;
    height: 15px;
    stroke: currentColor;
    fill: none;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
    flex: none;
  }
  .tree-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tree-count {
    margin-left: auto;
    flex: none;
    min-width: 22px;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--panel-3);
    color: var(--faint);
    font-size: 0.71875rem;
    font-weight: 650;
    text-align: center;
  }
  .tree-entry.selected .tree-count {
    background: var(--accent-soft-2);
    color: var(--accent-dark);
  }
  /* ⋯-Button: wie bei den Notizen per Hover erreichbar, auf Android
     (platform_kind) immer sichtbar. */
  .tree-more {
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    color: var(--faint);
    opacity: 0;
    pointer-events: none;
  }
  .tree-row:hover .tree-more,
  .tree-row:focus-within .tree-more,
  .tree-more:focus-visible {
    opacity: 1;
    pointer-events: auto;
  }
  .tree-more.touch-always {
    opacity: 1;
    pointer-events: auto;
  }
  .tree-more:hover {
    color: var(--text);
    background: var(--panel-3);
  }
  .tree-more-ico {
    width: 16px;
    height: 16px;
  }
  /* Auf Touch-Geräten ohne Hover ist der Button immer erreichbar. */
  @media (hover: none) {
    .tree-more {
      opacity: 1;
      pointer-events: auto;
    }
  }
  /* --- Inline-Umbenennung -------------------------------------------------- */
  .rename-input {
    flex: 1;
    min-width: 0;
    padding: 5px 9px;
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    font-family: inherit;
    font-size: 0.84375rem;
    font-weight: 600;
  }
  .rename-input:focus {
    outline: 2px solid var(--accent);
    outline-offset: -1px;
  }
  .rename-check,
  .rename-x {
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  .rename-check {
    color: var(--accent-dark);
  }
  .rename-check:hover,
  .rename-x:hover {
    background: var(--panel-3);
  }
  .rename-check:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .rename-ico {
    width: 15px;
    height: 15px;
    stroke: currentColor;
    fill: none;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .rename-error {
    padding: 2px 10px 4px;
    font-size: 0.71875rem;
    color: var(--danger);
  }
</style>