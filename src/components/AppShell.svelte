<script lang="ts">
  import { onMount } from "svelte";
  import { ui, requestCloseCompactEditor } from "../lib/state.svelte";
  import { currentLayout, watchLayout } from "../lib/layout.svelte";
  import SidebarNav from "./SidebarNav.svelte";
  import TabStrip from "./TabStrip.svelte";
  import BottomNav from "./BottomNav.svelte";
  import NoteListPane from "./NoteListPane.svelte";
  import NoteEditorPane from "./NoteEditorPane.svelte";
  import AreaPlaceholder from "./AreaPlaceholder.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import SaveGuardDialog from "./SaveGuardDialog.svelte";
  import DeleteNoteDialog from "./DeleteNoteDialog.svelte";

  // Layout wird bei Resize/Orientierung neu berechnet (Task 3.1/3.5).
  onMount(() => watchLayout());

  const layout = $derived(currentLayout());

  const areaHints: Record<string, string> = {
    bibel: "Die lokale Bibel-Datenbank entsteht durch Import einer selbst bereitgestellten Datei.",
    import: "Import von Arbeitsheft-Dateien und Text-Einfügen folgen hier.",
  };
</script>

<!--
  Adaptive Hülle (OpenSpec tasks 3.1–3.3):
  - compact  (<600px):   Einzelpane (Liste ODER Editor) + untere Leiste
  - medium   (600–1023): Liste + Editor, obere Navigationsleiste
  - expanded (>=1024px): Navigation + Liste + Editor (drei Pane)
-->
<div
  class={["app-shell", `layout-${layout}`]}
  data-layout={layout}
  data-area={ui.activeArea}
  data-compact-view={layout === "compact" && ui.activeArea === "notizen" && ui.compactEditorOpen ? "editor" : "list"}
>
  {#if layout === "expanded"}
    <SidebarNav />
  {:else if layout === "medium"}
    <TabStrip />
  {:else}
    <BottomNav />
  {/if}

  {#if ui.activeArea === "notizen"}
    {#if layout === "compact"}
      {#if ui.compactEditorOpen}
        <NoteEditorPane compact={true} onBack={requestCloseCompactEditor} />
      {:else}
        <NoteListPane />
      {/if}
    {:else}
      <NoteListPane />
      <NoteEditorPane />
    {/if}
  {:else if ui.activeArea === "einstellungen"}
    <SettingsSection />
  {:else}
    <AreaPlaceholder title={ui.activeArea} hint={areaHints[ui.activeArea] ?? ""} />
  {/if}

  <!-- Globale Dialoge: Navigations-Guard und Lösch-Bestätigung (Task 6.2/6.3). -->
  <SaveGuardDialog />
  <DeleteNoteDialog />
</div>

<style>
  .app-shell {
    height: 100%;
    width: 100%;
    display: grid;
    background: var(--panel);
  }

  /* Drei Pane (expanded) */
  .layout-expanded {
    grid-template-columns: 236px 332px 1fr;
    grid-template-rows: 1fr;
    grid-template-areas: "nav list editor";
  }

  /* Zwei Pane + obere Leiste (medium) */
  .layout-medium {
    grid-template-columns: 312px 1fr;
    grid-template-rows: 56px 1fr;
    grid-template-areas:
      "nav nav"
      "list editor";
  }

  /* Einzelpane + untere Leiste (compact) */
  .layout-compact {
    grid-template-columns: 1fr;
    grid-template-rows: 1fr auto;
    grid-template-areas:
      "list"
      "nav";
  }
  /* Der Editor ersetzt die Liste, sobald er im Einzelpane offen ist.
     Attribut statt :has(), weil Svelte :has()-Selektoren auf den
     Komponenten-Scope begrenzt — über Komponentengrenzen hinweg hätte
     der Selektor nie gegriffen. */
  .layout-compact[data-compact-view="editor"] {
    grid-template-areas:
      "editor"
      "nav";
  }

  /* Bereiche ohne Notiz-Pane (Bibel, Import, Einstellungen) nutzen das
     "main"-Gebiet; die Notizen-Gitter bleiben unverändert. */
  .layout-expanded[data-area]:not([data-area="notizen"]) {
    grid-template-columns: 236px 1fr;
    grid-template-areas: "nav main";
  }
  .layout-medium[data-area]:not([data-area="notizen"]) {
    grid-template-areas:
      "nav nav"
      "main main";
  }
  .layout-compact[data-area]:not([data-area="notizen"]) {
    grid-template-areas:
      "main"
      "nav";
  }
</style>