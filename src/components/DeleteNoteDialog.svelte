<script lang="ts">
  /**
   * Lösch-Bestätigung (Task 6.2): Notiz erst nach ausdrücklicher
   * Bestätigung entfernen. Optik nach docs/mockups (Modal-Klassen).
   */
  import { ui, notes, cancelDeleteNote, confirmDeleteNote } from "../lib/state.svelte";

  let primaryBtn = $state<HTMLButtonElement>();

  const noteTitle = $derived(
    notes.find((n) => n.id === ui.deleteConfirmId)?.title ?? "Diese Notiz",
  );

  $effect(() => {
    if (ui.deleteConfirmId) primaryBtn?.focus();
  });

  function onKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") cancelDeleteNote();
  }

  async function onDelete(): Promise<void> {
    await confirmDeleteNote(); // Bei Fehler bleibt der Dialog offen.
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if ui.deleteConfirmId}
  <div class="modal-scrim" data-testid="delete-dialog">
    <div
      class="import-modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="delete-dialog-title"
    >
      <div class="modal-head">
        <div class="modal-icon danger" aria-hidden="true">
          <svg class="ico" viewBox="0 0 24 24"><path d="M4 7h16M9 7V4h6v3M7 7l1 13h8l1-13" /><path d="M10 11v6M14 11v6" /></svg>
        </div>
        <div>
          <div class="modal-title" id="delete-dialog-title">Notiz löschen?</div>
          <div class="modal-sub" data-testid="delete-dialog-sub">
            „{noteTitle}“ wird endgültig entfernt. Das lässt sich nicht
            rückgängig machen.
          </div>
        </div>
      </div>
      <div class="modal-foot">
        <button type="button" class="btn" data-testid="delete-cancel" onclick={cancelDeleteNote}>
          Abbrechen
        </button>
        <span class="spacer"></span>
        <button
          type="button"
          class="btn btn-danger"
          bind:this={primaryBtn}
          data-testid="delete-confirm"
          onclick={onDelete}
        >
          Löschen
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-scrim {
    position: fixed;
    inset: 0;
    background: rgba(24, 31, 26, 0.46);
    z-index: 80;
    display: grid;
    place-items: center;
    padding: 16px;
  }
  .import-modal {
    width: min(440px, 100%);
    background: var(--panel);
    border-radius: 20px;
    box-shadow: 0 24px 70px rgba(15, 22, 17, 0.28);
    overflow: hidden;
  }
  .modal-head {
    padding: 20px 22px 14px;
    display: flex;
    align-items: flex-start;
    gap: 13px;
    border-bottom: 1px solid var(--line);
  }
  .modal-icon {
    width: 42px;
    height: 42px;
    border-radius: 12px;
    background: var(--accent-soft);
    color: var(--accent-dark);
    display: grid;
    place-items: center;
    flex: none;
  }
  .modal-icon.danger {
    background: color-mix(in srgb, var(--danger) 14%, var(--panel));
    color: var(--danger);
  }
  .modal-icon .ico {
    width: 21px;
    height: 21px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .modal-title {
    font-size: 18px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .modal-sub {
    font-size: 12px;
    color: var(--muted);
    margin-top: 3px;
  }
  .modal-foot {
    padding: 14px 22px 18px;
    display: flex;
    align-items: center;
    gap: 10px;
    border-top: 1px solid var(--line);
    background: var(--panel-2);
  }
  .modal-foot .spacer {
    flex: 1;
  }
  .btn {
    min-height: 44px;
    padding: 0 16px;
    border-radius: 12px;
    font-size: 13.5px;
    font-weight: 650;
    color: var(--muted);
    background: none;
    border: 0;
  }
  .btn:hover {
    background: var(--panel-3);
    color: var(--text);
  }
  .btn-danger {
    background: var(--danger);
    color: #fff;
  }
  .btn-danger:hover {
    background: color-mix(in srgb, var(--danger) 88%, #000);
    color: #fff;
  }
</style>