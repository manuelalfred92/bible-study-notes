<script lang="ts">
  import NavItems from "./NavItems.svelte";
</script>

<!-- Seitenleiste für expanded-Layout (>=1024px), Task 3.2. -->
<nav class="sidebar" aria-label="Hauptnavigation" data-testid="sidebar-nav">
  <div class="brand-row">
    <div class="brand-mark" aria-hidden="true">
      <svg class="ico" viewBox="0 0 24 24"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" /><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z" /></svg>
    </div>
    <div>
      <div class="brand-name">Bible Study Notes</div>
      <div class="brand-sub">Lokal &amp; offline</div>
    </div>
  </div>
  <div class="side-list">
    <NavItems />
  </div>
</nav>

<style>
  .sidebar {
    grid-area: nav;
    background: var(--panel-2);
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    padding: 18px 12px;
    min-width: 0;
  }
  .brand-row {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 2px 8px 18px;
  }
  .brand-mark {
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: var(--accent);
    color: var(--on-accent);
    display: grid;
    place-items: center;
    flex: none;
  }
  .brand-name {
    font-weight: 800;
    font-size: 15px;
    letter-spacing: -0.02em;
    white-space: nowrap;
  }
  .brand-sub {
    font-size: 11px;
    color: var(--muted);
    margin-top: 1px;
  }
  .side-list {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  :global(.nav-item) {
    height: 44px;
    border-radius: 10px;
    padding: 0 10px;
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--muted);
    font-size: 13.5px;
    font-weight: 550;
    width: 100%;
    text-align: left;
  }
  :global(.nav-item:hover) {
    background: var(--panel-3);
  }
  :global(.nav-item.active) {
    background: var(--panel);
    color: var(--accent-dark);
    font-weight: 700;
    box-shadow: var(--shadow-soft, 0 1px 2px rgba(25, 35, 28, 0.05));
  }
</style>