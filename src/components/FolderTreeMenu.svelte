<script lang="ts">
  /**
   * ⋯-Menü eines Ordners (add-note-folders Task 6.1): „Umbenennen“ startet
   * die Inline-Umbenennung im Baum, „Löschen“ öffnet die Lösch-Warnung
   * (DeleteFolderDialog). Muster: NoteContextMenu — Scrim für Klick
   * außerhalb, Escape schließt, Position wird an den Fensterrand geklemmt.
   */
  let {
    x,
    y,
    folderName,
    onRename,
    onDelete,
    onClose,
  }: {
    x: number;
    y: number;
    folderName: string;
    onRename: () => void;
    onDelete: () => void;
    onClose: () => void;
  } = $props();

  // Größen-Schätzung fürs Rand-Klemmen (jsdom: 1024×768).
  const MENU_W = 200;
  const MENU_H = 108;

  const left = $derived(Math.max(8, Math.min(x, window.innerWidth - MENU_W - 8)));
  const top = $derived(Math.max(8, Math.min(y, window.innerHeight - MENU_H - 8)));

  let firstItem: HTMLButtonElement | undefined = $state();
  $effect(() => {
    firstItem?.focus();
  });

  function onKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") onClose();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<!-- Klick außerhalb schließt; das Menü selbst ist kein Kind des Scrims. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="ctx-scrim" data-testid="folder-ctx-scrim" onclick={onClose}></div>

<div
  class="ctx-menu"
  style:left={`${left}px`}
  style:top={`${top}px`}
  role="menu"
  aria-label={`Aktionen für Ordner „${folderName}“`}
  data-testid="folder-tree-menu"
>
  <button
    type="button"
    role="menuitem"
    class="ctx-item"
    bind:this={firstItem}
    data-testid="folder-ctx-rename"
    onclick={onRename}
  >
    <svg class="ctx-ico" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M4 20h4L18.5 9.5a2.1 2.1 0 0 0-3-3L5 17v3Z" />
      <path d="M13.5 6.5l3 3" />
    </svg>
    Umbenennen
  </button>
  <button
    type="button"
    role="menuitem"
    class="ctx-item danger"
    data-testid="folder-ctx-delete"
    onclick={onDelete}
  >
    <svg class="ctx-ico" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M4 7h16M9 7V4h6v3M7 7l1 13h8l1-13" />
      <path d="M10 11v6M14 11v6" />
    </svg>
    Löschen
  </button>
</div>

<style>
  .ctx-scrim {
    position: fixed;
    inset: 0;
    z-index: 90;
    background: transparent;
  }
  .ctx-menu {
    position: fixed;
    z-index: 91;
    width: 200px;
    padding: 6px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 12px;
    box-shadow: 0 14px 38px rgba(15, 22, 17, 0.2);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .ctx-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 8px 10px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-family: inherit;
    font-size: 0.84375rem;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .ctx-item:hover {
    background: var(--panel-3);
  }
  .ctx-item.danger {
    color: var(--danger);
  }
  .ctx-item:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .ctx-ico {
    width: 16px;
    height: 16px;
    stroke: currentColor;
    fill: none;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
    flex: none;
    color: var(--muted);
  }
  .ctx-item.danger .ctx-ico {
    color: var(--danger);
  }
  @media (max-width: 1023px) {
    .ctx-item {
      min-height: 44px;
    }
  }
</style>