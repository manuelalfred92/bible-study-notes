<script lang="ts">
  import NavItems from "./NavItems.svelte";
</script>

<!-- Obere Navigationsleiste für medium-Layout (600–1023px), Task 3.2. -->
<nav class="tab-strip" aria-label="Hauptnavigation" data-testid="tab-nav">
  <NavItems />
</nav>

<style>
  .tab-strip {
    grid-area: nav;
    min-height: 56px;
    background: var(--panel-2);
    border-bottom: 1px solid var(--line);
    display: flex;
    align-items: stretch;
    justify-content: center;
    gap: 8px;
    padding: 0 12px;
    flex: none;
  }
  :global(.nav-item) {
    min-height: 44px;
    min-width: 44px;
    padding: 0 14px;
    border: 1px solid transparent;
    border-radius: 9px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--muted);
    font-size: 0.8125rem;
    font-weight: 600;
  }
  :global(.nav-item:hover) {
    background: var(--panel-3);
    color: var(--text);
  }
  :global(.nav-item.active) {
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--accent-shadow);
    font-weight: 700;
  }
  :global(.nav-item.active:hover) {
    background: var(--accent-dark);
    color: var(--on-accent);
  }
</style>