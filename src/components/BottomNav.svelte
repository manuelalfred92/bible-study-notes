<script lang="ts">
  import NavItems from "./NavItems.svelte";
</script>

<!-- Untere Navigationsleiste für compact-Layout (<600px), Task 3.2.
     Zielgrößen >= 44×44 px (Task 3.4). -->
<nav class="bottom-nav" aria-label="Hauptnavigation" data-testid="bottom-nav">
  <NavItems />
</nav>

<style>
  .bottom-nav {
    grid-area: nav;
    border-top: 1px solid var(--line);
    background: var(--panel);
    display: flex;
    align-items: stretch;
    justify-content: space-around;
    gap: 6px;
    /* Kein env(safe-area-inset-bottom): MainActivity blendet die
       Systemleisten im Immersive-Modus komplett aus (Nutzer-Entscheid);
       beim Wischen erscheinen sie als Transient-Leisten über der App,
       es gibt also keinen dauerhaften Bottom-Inset zu paddern. */
    padding: 6px 4px;
    flex: none;
  }
  /* Nur Icons im Einzelpane (Nutzer-Feedback Dez 2026): die Beschriftung
     bleibt als aria-label/title erhalten (Screenreader, Tooltip), wird
     visuell aber ausgeblendet. Auf Tablets/Desktop bleibt sie erhalten. */
  .bottom-nav :global(.nav-label) {
    display: none;
  }
  :global(.nav-item) {
    min-width: 44px;
    min-height: 44px;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    padding: 4px 4px;
    border: 1px solid transparent;
    border-radius: 10px;
    color: var(--faint);
    font-size: 0.65625rem;
    font-weight: 650;
    white-space: nowrap;
  }
  :global(.nav-item:hover) {
    background: var(--panel-3);
    color: var(--text);
  }
  :global(.nav-item.active) {
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--accent-shadow);
  }
  :global(.nav-item.active:hover) {
    background: var(--accent-dark);
    color: var(--on-accent);
  }
</style>