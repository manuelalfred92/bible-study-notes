<script lang="ts">
  import { onMount } from "svelte";
  import { ui, requestCloseCompactEditor } from "../lib/state.svelte";
  import { currentLayout, watchLayout } from "../lib/layout.svelte";
  import { initSidebar, sidebarCollapsed } from "../lib/sidebar.svelte";
  import {
    reading,
    readerSurfaceFor,
    readerSidebarWidthPx,
  } from "../lib/reading.svelte";
  import { settings } from "../lib/settings.svelte";
  import SidebarNav from "./SidebarNav.svelte";
  import TabStrip from "./TabStrip.svelte";
  import BottomNav from "./BottomNav.svelte";
  import NoteListPane from "./NoteListPane.svelte";
  import NoteEditorPane from "./NoteEditorPane.svelte";
  import BibleArea from "./BibleArea.svelte";
  import ReadingSurface from "./ReadingSurface.svelte";
  import ImportArea from "./ImportArea.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import SaveGuardDialog from "./SaveGuardDialog.svelte";
  import DeleteNoteDialog from "./DeleteNoteDialog.svelte";
  import TagManagerDialog from "./TagManagerDialog.svelte";

  // Layout wird bei Resize/Orientierung neu berechnet (Task 3.1/3.5).
  onMount(() => {
    initSidebar();
    return watchLayout();
  });

  const layout = $derived(currentLayout());
  const collapsed = $derived(layout === "expanded" && sidebarCollapsed());

  // Lesefläche (Task 8.7): Sidebar-Modus braucht eine zusätzliche
  // Raster-Spalte; die Breite hängt von der Viewport-Begrenzung ab und
  // wird bei Resize neu berechnet (Placement ändert sich, die Fläche
  // bleibt offen und der Editor behält seinen Zustand).
  let resizeTick = $state(0);
  onMount(() => {
    const bump = (): void => {
      resizeTick++;
    };
    window.addEventListener("resize", bump);
    return () => window.removeEventListener("resize", bump);
  });

  const surface = $derived(reading.open ? readerSurfaceFor(layout) : null);
  const readerWidth = $derived.by(() => {
    void resizeTick;
    return surface === "sidebar" ? readerSidebarWidthPx() : 0;
  });
</script>

<!--
  Adaptive Hülle (OpenSpec tasks 3.1–3.3):
  - compact  (<600px):   Einzelpane (Liste ODER Editor) + untere Leiste
  - medium   (600–1023): Liste + Editor, obere Navigationsleiste
  - expanded (>=1024px): Navigation + Liste + Editor (drei Pane)
-->
<div
  class={[
    "app-shell",
    `layout-${layout}`,
    collapsed && "nav-collapsed",
    surface === "sidebar"
      ? settings.readerSidebarSide === "left"
        ? "reader-left"
        : "reader-right"
      : "",
  ]}
  style={surface === "sidebar" ? `--reader-w: ${readerWidth}px` : undefined}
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
  {:else if ui.activeArea === "bibel"}
    <BibleArea />
  {:else if ui.activeArea === "import"}
    <ImportArea />
  {/if}

  <!-- Lesefläche für Bibelstellen (Task 8.7): global, damit der Zustand
       beim Bereichswechsel bleibt und die Notiz weiter bearbeitbar ist. -->
  <ReadingSurface />

  <!-- Globale Dialoge: Navigations-Guard, Lösch-Bestätigung (Task 6.2/6.3)
       und Tag-Verwaltung (address-user-feedback 2.1). -->
  <SaveGuardDialog />
  <DeleteNoteDialog />
  <TagManagerDialog />
</div>

<style>
  .app-shell {
    --nav-w: 236px;
    height: 100%;
    width: 100%;
    display: grid;
    background: var(--panel);
  }
  /* Eingeklappte Seitenleiste: schmale Icon-Spalte (nur expanded). */
  .app-shell.nav-collapsed {
    --nav-w: 60px;
  }

  /* Drei Pane (expanded) */
  .layout-expanded {
    grid-template-columns: var(--nav-w) 332px 1fr;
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
    grid-template-columns: var(--nav-w) 1fr;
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

  /* Lesefläche als Seitenleiste (Task 8.7): zusätzliche Spalte mit Breite
     --reader-w (aus readerSidebarWidthPx(), bei Resize neu berechnet).
     Die nicht-notizen-Gitter haben Vorrang (höhere Spezifität). */
  .layout-expanded.reader-right {
    grid-template-columns: var(--nav-w) 332px 1fr var(--reader-w);
    grid-template-areas: "nav list editor reader";
  }
  .layout-expanded.reader-left {
    grid-template-columns: var(--reader-w) var(--nav-w) 332px 1fr;
    grid-template-areas: "reader nav list editor";
  }
  .layout-expanded[data-area]:not([data-area="notizen"]).reader-right {
    grid-template-columns: var(--nav-w) 1fr var(--reader-w);
    grid-template-areas: "nav main reader";
  }
  .layout-expanded[data-area]:not([data-area="notizen"]).reader-left {
    grid-template-columns: var(--reader-w) var(--nav-w) 1fr;
    grid-template-areas: "reader nav main";
  }
  .layout-medium.reader-right {
    grid-template-columns: 312px 1fr var(--reader-w);
    grid-template-areas:
      "nav nav"
      "list editor reader";
  }
  .layout-medium.reader-left {
    grid-template-columns: var(--reader-w) 312px 1fr;
    grid-template-areas:
      "nav nav"
      "reader list editor";
  }
  .layout-medium[data-area]:not([data-area="notizen"]).reader-right {
    grid-template-areas:
      "nav nav"
      "main main reader";
  }
  .layout-medium[data-area]:not([data-area="notizen"]).reader-left {
    grid-template-columns: var(--reader-w) 312px 1fr;
    grid-template-areas:
      "nav nav"
      "reader main main";
  }
</style>