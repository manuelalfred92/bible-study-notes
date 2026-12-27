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
    height: 56px;
    background: var(--panel-2);
    border-bottom: 1px solid var(--line);
    display: flex;
    align-items: stretch;
    justify-content: center;
    gap: 6px;
    padding: 0 12px;
    flex: none;
  }
  :global(.nav-item) {
    height: 100%;
    min-width: 44px;
    padding: 0 14px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--muted);
    font-size: 13px;
    font-weight: 600;
    border-bottom: 3px solid transparent;
  }
  :global(.nav-item:hover) {
    background: var(--panel-3);
  }
  :global(.nav-item.active) {
    color: var(--accent-dark);
    border-bottom-color: var(--accent);
    font-weight: 750;
  }
</style>