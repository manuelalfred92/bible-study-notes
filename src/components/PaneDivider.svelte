<script lang="ts">
  /**
   * Schmaler Trenner zwischen zwei Pane (OpenSpec address-user-feedback
   * Task 8.1, Issue #10). Zieht per Pointer (mit Capture) oder per
   * Pfeiltasten; die Breitenberechnung liegt bei der Eltern-Komponente
   * (AppShell), hier geht es nur um die Zeiger-/Tasten-Mechanik.
   */
  interface Props {
    /** Grid-Bereichsname, in den der Trenner gehört ("div"/"div2"). */
    area: string;
    /** Barrierefrei-Beschriftung für Screenreader. */
    label: string;
    testId: string;
    /** Zeiger unten am Trenner (clientX) — Eltern merken Startposition. */
    onGrab: (clientX: number) => void;
    /** Zeiger bewegt sich (clientX) oder Pfeiltaste (+1/-1). */
    onMove: (clientX: number) => void;
    /** Zeiger losgelassen / Taste losgelassen — Eltern räumen auf. */
    onRelease: () => void;
    /** Pfeiltaste gedrückt: Richtung = +1 (rechts) oder -1 (links). */
    onKey: (direction: number) => void;
  }

  let {
    area,
    label,
    testId,
    onGrab,
    onMove,
    onRelease,
    onKey,
  }: Props = $props();

  let dragging = $state(false);
  let activePointer = -1;

  function handlePointerDown(e: PointerEvent): void {
    if (e.button !== 0) return;
    activePointer = e.pointerId;
    dragging = true;
    // Capture, damit Move/Up auch außerhalb des schmalen Trenners ankommen.
    // jsdom kennt setPointerCapture nicht — der Aufruf ist optional.
    const cap = e.currentTarget as
      | (EventTarget & { setPointerCapture?: (id: number) => void })
      | null;
    cap?.setPointerCapture?.(e.pointerId);
    onGrab(e.clientX);
    e.preventDefault();
  }

  function handlePointerMove(e: PointerEvent): void {
    if (!dragging || e.pointerId !== activePointer) return;
    onMove(e.clientX);
  }

  function handlePointerUp(e: PointerEvent): void {
    if (e.pointerId !== activePointer) return;
    dragging = false;
    activePointer = -1;
    onRelease();
  }

  function handleKeyDown(e: KeyboardEvent): void {
    let dir = 0;
    if (e.key === "ArrowRight") dir = 1;
    else if (e.key === "ArrowLeft") dir = -1;
    else return;
    e.preventDefault();
    onGrab(-1); // Signal: ohne Zeigerposition (Tastatur).
    onKey(dir);
    onRelease();
  }
</script>

<!-- Ein Trenner ist per WAI-ARIA ein `role="separator"` mit tabindex —
     bewusst fokussierbar (Pfeiltasten-Resize), obwohl kein "interaktives"
     Element im Svelte-Sinn. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class={["pane-divider", dragging && "dragging"]}
  style="grid-area: {area}"
  role="separator"
  aria-orientation="vertical"
  aria-label={label}
  data-testid={testId}
  tabindex="0"
  onpointerdown={handlePointerDown}
  onpointermove={handlePointerMove}
  onpointerup={handlePointerUp}
  onpointercancel={handlePointerUp}
  onkeydown={handleKeyDown}
></div>

<style>
  .pane-divider {
    /* Breite kommt aus der Gitterspalte (8px); hier nur Optik/Interaktion. */
    cursor: col-resize;
    background: transparent;
    display: flex;
    align-items: center;
    justify-content: center;
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
  }
  /* Feiner Griff in der Mitte — sichtbar bei Hover/Fokus/Drag. */
  .pane-divider::before {
    content: "";
    width: 2px;
    height: 44px;
    border-radius: 2px;
    background: var(--line);
    opacity: 0;
    transition: opacity 120ms ease;
  }
  .pane-divider:hover::before,
  .pane-divider:focus-visible::before,
  .pane-divider.dragging::before {
    opacity: 1;
  }
  .pane-divider:hover,
  .pane-divider.dragging {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .pane-divider:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
</style>