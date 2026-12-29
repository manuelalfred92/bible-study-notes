<script lang="ts">
  import NavItems from "./NavItems.svelte";
  import { sidebarCollapsed, toggleSidebar } from "../lib/sidebar.svelte";

  const collapsed = $derived(sidebarCollapsed());
</script>

<!-- Seitenleiste für expanded-Layout (>=1024px), Task 3.2;
     einklappbar als schmale Icon-Leiste (60 px). -->
<nav
  class={["sidebar", collapsed && "collapsed"]}
  aria-label="Hauptnavigation"
  data-testid="sidebar-nav"
  data-collapsed={collapsed ? "true" : "false"}
>
  <div class="brand-row">
    <div class="brand-mark" aria-hidden="true">
      <svg class="ico" viewBox="0 0 24 24"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" /><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z" /></svg>
    </div>
    <div class="brand-text">
      <div class="brand-name">Bible Study Notes</div>
      <div class="brand-sub">Lokal &amp; offline</div>
    </div>
  </div>

  <div class="side-list">
    <NavItems />
  </div>

  <button
    type="button"
    class="toggle-btn"
    aria-label={collapsed ? "Navigation ausklappen" : "Navigation einklappen"}
    aria-expanded={!collapsed}
    title={collapsed ? "Navigation ausklappen" : "Navigation einklappen"}
    data-testid="sidebar-toggle"
    onclick={toggleSidebar}
  >
    <svg class="ico" viewBox="0 0 24 24" aria-hidden="true">
      {#if collapsed}
        <polyline points="9 18 15 12 9 6" />
      {:else}
        <polyline points="15 18 9 12 15 6" />
      {/if}
    </svg>
    <span class="toggle-label">Einklappen</span>
  </button>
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
  .brand-text {
    min-width: 0;
  }
  .brand-name {
    font-weight: 800;
    font-size: 0.9375rem;
    letter-spacing: -0.02em;
    white-space: nowrap;
  }
  .brand-sub {
    font-size: 0.6875rem;
    color: var(--muted);
    margin-top: 1px;
    white-space: nowrap;
  }
  .side-list {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  :global(.nav-item) {
    min-height: 44px;
    border: 1px solid transparent;
    border-radius: 10px;
    padding: 0 12px;
    display: flex;
    align-items: center;
    gap: 10px;
    background: transparent;
    color: var(--muted);
    font-size: 0.84375rem;
    font-weight: 600;
    width: 100%;
    text-align: left;
  }
  :global(.nav-item .ico) {
    width: 18px;
    height: 18px;
  }
  :global(.nav-item:hover) {
    background: var(--panel-3);
    color: var(--text);
  }
  /* Aktiv: wie .btn-primary — Akzentfläche mit Kontrasttext (statt heller
     Karte und farbigem Text). */
  :global(.nav-item.active) {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
    box-shadow: var(--accent-shadow);
  }
  :global(.nav-item.active:hover) {
    background: var(--accent-dark);
    color: var(--on-accent);
  }

  .toggle-btn {
    margin-top: auto;
    height: 32px;
    width: 100%;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: 8px;
    display: flex;
    align-items: center;
    gap: 8px;
    background: transparent;
    color: var(--muted);
    font-family: inherit;
    font-size: 0.75rem;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .toggle-btn:hover {
    background: var(--panel-3);
    color: var(--text);
  }
  .toggle-btn .ico {
    width: 16px;
    height: 16px;
  }

  /* Eingeklappt: nur Marken-Icon und Navigations-Icons (60 px Spalte). */
  .sidebar.collapsed {
    padding: 18px 8px;
    align-items: center;
  }
  .sidebar.collapsed .brand-row {
    justify-content: center;
    padding: 2px 0 18px;
  }
  .sidebar.collapsed .brand-text,
  .sidebar.collapsed :global(.nav-label),
  .sidebar.collapsed .toggle-label {
    display: none;
  }
  .sidebar.collapsed :global(.nav-item) {
    width: 44px;
    padding: 0;
    justify-content: center;
  }
  .sidebar.collapsed .toggle-btn {
    width: 44px;
    padding: 0;
    justify-content: center;
  }
</style>
