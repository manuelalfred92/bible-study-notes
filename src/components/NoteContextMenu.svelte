<script lang="ts">
  /**
   * Kontextmenü der Notizkarte (add-note-folders Task 4.1): wird von der
   * Karte ausgelöst über Rechtsklick (Desktop), langen Druck (~500 ms) oder
   * den ⋯-Button. Menüpunkte: „Verschieben nach …“ / „Kopieren nach …“ —
   * beide öffnen den FolderPickerDialog (Task 4.2); die Liste ist damit
   * leicht erweiterbar.
   *
   * Schließt über Escape oder Klick außerhalb (transparenter Scrim); die
   * Position wird an den Fensterrand geklemmt.
   */
  let {
    x,
    y,
    noteTitle,
    onMove,
    onCopy,
    onClose,
  }: {
    x: number;
    y: number;
    noteTitle: string;
    onMove: () => void;
    onCopy: () => void;
    onClose: () => void;
  } = $props();

  // Größen-Schätzung fürs Rand-Klemmen (jsdom: 1024×768).
  const MENU_W = 236;
  const MENU_H = 122;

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
<div class="ctx-scrim" data-testid="ctx-scrim" onclick={onClose}></div>

<div
  class="ctx-menu"
  style:left={`${left}px`}
  style:top={`${top}px`}
  role="menu"
  aria-label={`Aktionen für „${noteTitle}“`}
  data-testid="note-context-menu"
>
  <div class="ctx-title" aria-hidden="true">{noteTitle}</div>
  <button
    type="button"
    role="menuitem"
    class="ctx-item"
    bind:this={firstItem}
    data-testid="ctx-move"
    onclick={onMove}
  >
    <svg class="ctx-ico" viewBox="0 0 24 24" aria-hidden="true">
      <path
        d="M3 8V6a2 2 0 0 1 2-2h4.5a2 2 0 0 1 1.4.6L12.4 6H19a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"
      />
      <path d="M9 13h7m-2.5-2.5L16 13l-2.5 2.5" />
    </svg>
    Verschieben nach …
  </button>
  <button
    type="button"
    role="menuitem"
    class="ctx-item"
    data-testid="ctx-copy"
    onclick={onCopy}
  >
    <svg class="ctx-ico" viewBox="0 0 24 24" aria-hidden="true">
      <rect x="9" y="9" width="11" height="11" rx="2" />
      <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
    </svg>
    Kopieren nach …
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
    width: 236px;
    padding: 6px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 12px;
    box-shadow: 0 14px 38px rgba(15, 22, 17, 0.2);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .ctx-title {
    padding: 6px 10px 4px;
    font-size: 0.71875rem;
    font-weight: 650;
    color: var(--faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
  @media (max-width: 1023px) {
    .ctx-item {
      min-height: 44px;
    }
  }
</style>