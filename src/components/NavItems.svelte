<script lang="ts">
  import { ui, setActiveArea, requestNavUp, type Area } from "../lib/state.svelte";

  /** Gemeinsame Navigationsziele für alle Layouts (Task 3.2). */
  export const items: { id: Area; label: string; icon: string }[] = [
    { id: "notizen", label: "Notizen", icon: "note" },
    { id: "bibel", label: "Bibel", icon: "book" },
    { id: "import", label: "Import", icon: "import" },
    { id: "einstellungen", label: "Einstellungen", icon: "settings" },
  ];

  /** Nav-Knopf im bereits aktiven Bereich: eine Ebene nach oben statt
   *  Bereichswechsel (Nutzer-Feedback Dez 2026); ein anderer Knopf wechselt
   *  den Bereich, der Zustand (offener Editor/Entwurf) bleibt erhalten. */
  function handleNav(id: Area): void {
    if (ui.activeArea === id) requestNavUp();
    else setActiveArea(id);
  }
</script>

{#each items as item (item.id)}
  <button
    type="button"
    class={["nav-item", ui.activeArea === item.id && "active"]}
    aria-label={item.label}
    title={item.label}
    aria-current={ui.activeArea === item.id ? "page" : undefined}
    data-nav={item.id}
    onclick={() => handleNav(item.id)}
  >
    <svg class="ico" viewBox="0 0 24 24" aria-hidden="true">
      {#if item.icon === "note"}
        <path d="M12 20h9" /><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />
      {:else if item.icon === "book"}
        <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" /><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z" />
      {:else if item.icon === "import"}
        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" /><polyline points="7 10 12 15 17 10" /><line x1="12" y1="15" x2="12" y2="3" />
      {:else}
        <circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
      {/if}
    </svg>
    <span class="nav-label">{item.label}</span>
  </button>
{/each}