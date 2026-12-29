<script lang="ts">
  import { onMount } from "svelte";
  import { ui, requestCloseCompactEditor } from "../lib/state.svelte";
  import { currentLayout, watchLayout } from "../lib/layout.svelte";
  import { initSidebar, sidebarCollapsed } from "../lib/sidebar.svelte";
  import {
    initPanes,
    listWidthPx,
    setListWidth,
  } from "../lib/panes.svelte";
  import {
    reading,
    readerSurfaceFor,
    readerSidebarWidthPx,
  } from "../lib/reading.svelte";
  import {
    settings,
    setSetting,
    SIDEBAR_WIDTH_MIN,
    SIDEBAR_WIDTH_MAX,
  } from "../lib/settings.svelte";
  import SidebarNav from "./SidebarNav.svelte";
  import TabStrip from "./TabStrip.svelte";
  import BottomNav from "./BottomNav.svelte";
  import NoteListPane from "./NoteListPane.svelte";
  import NoteEditorPane from "./NoteEditorPane.svelte";
  import PaneDivider from "./PaneDivider.svelte";
  import BibleArea from "./BibleArea.svelte";
  import ReadingSurface from "./ReadingSurface.svelte";
  import ImportArea from "./ImportArea.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import SaveGuardDialog from "./SaveGuardDialog.svelte";
  import DeleteNoteDialog from "./DeleteNoteDialog.svelte";
  import DeleteFolderDialog from "./DeleteFolderDialog.svelte";
  import TagManagerDialog from "./TagManagerDialog.svelte";

  // Layout wird bei Resize/Orientierung neu berechnet (Task 3.1/3.5).
  onMount(() => {
    initSidebar();
    initPanes();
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

  // Die Lesefläche gibt es nur im Notizen-Bereich (Task 7.2, Issue #7):
  // in Bibel/Import/Einstellungen läge sie störend über fremdem Inhalt.
  // Der Lese-Zustand bleibt global — beim Zurückwechseln in die Notizen
  // taucht die Fläche wieder auf.
  const surface = $derived(
    reading.open && ui.activeArea === "notizen"
      ? readerSurfaceFor(layout)
      : null,
  );
  const readerWidth = $derived.by(() => {
    void resizeTick;
    return surface === "sidebar" ? readerSidebarWidthPx() : 0;
  });

  // --- Resize-Trenner (Task 8.1, Issue #10) --------------------------------
  // Linker Trenner: Notizliste <-> Editor (Breite aus panes.svelte.ts,
  // sofort persistiert). Rechter Trenner: Editor <-> Leseflächen-
  // Seitenleiste (Breite aus settings.readerSidebarWidth; laufend nur
  // geklemmt, persistiert beim Loslassen). Pfeiltasten: 16-px-Schritte.
  const KEYBOARD_STEP = 16;

  let listDrag = $state<{ x0: number; w0: number } | null>(null);

  function listGrab(clientX: number): void {
    listDrag = { x0: clientX, w0: listWidthPx() };
  }
  function listMove(clientX: number): void {
    if (!listDrag) return;
    setListWidth(listDrag.w0 + (clientX - listDrag.x0));
  }
  function listRelease(): void {
    listDrag = null;
  }
  function listKey(direction: number): void {
    setListWidth(listWidthPx() + direction * KEYBOARD_STEP);
  }

  let readerDrag = $state<{ x0: number; w0: number; sign: number } | null>(
    null,
  );

  function readerGrab(clientX: number): void {
    readerDrag = {
      x0: clientX,
      w0: settings.readerSidebarWidth,
      // Links liegt die Lesefläche vor der Navigation: nach rechts ziehen
      // macht sie breiter. Rechts liegt sie nach dem Editor: nach links.
      sign: settings.readerSidebarSide === "left" ? 1 : -1,
    };
  }
  function readerMove(clientX: number): void {
    if (!readerDrag) return;
    const px = readerDrag.w0 + readerDrag.sign * (clientX - readerDrag.x0);
    settings.readerSidebarWidth = Math.max(
      SIDEBAR_WIDTH_MIN,
      Math.min(SIDEBAR_WIDTH_MAX, Math.round(px)),
    );
  }
  function readerRelease(): void {
    if (!readerDrag) return;
    // Endwert erneut klemmen und persistieren (setSetting validiert).
    setSetting("readerSidebarWidth", settings.readerSidebarWidth);
    readerDrag = null;
  }
  function readerKey(direction: number): void {
    // Rechts = Seitenleiste breiter, links = schmaler — unabhängig davon,
    // auf welcher Seite sie steht.
    settings.readerSidebarWidth = Math.max(
      SIDEBAR_WIDTH_MIN,
      Math.min(SIDEBAR_WIDTH_MAX, settings.readerSidebarWidth + direction * KEYBOARD_STEP),
    );
  }

  // Gitter-Breite(n) als CSS-Variablen: Liste immer, Lesefläche nur wenn
  // sie als Seitenleiste steht.
  const shellStyle = $derived(
    [
      `--list-w: ${listWidthPx()}px`,
      surface === "sidebar" ? `--reader-w: ${readerWidth}px` : "",
    ]
      .filter(Boolean)
      .join("; "),
  );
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
  style={shellStyle}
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

  <!-- Resize-Trenner (Task 8.1, Issue #10): nur im Desktop-Layout mit
       Notizen. Der linke trennt Liste und Editor, der rechte (nur wenn die
       Lesefläche als Seitenleiste steht) Editor und Seitenleiste. -->
  {#if layout === "expanded" && ui.activeArea === "notizen"}
    <PaneDivider
      area="div"
      label="Breite der Notizliste ändern"
      testId="pane-divider-list"
      onGrab={listGrab}
      onMove={listMove}
      onRelease={listRelease}
      onKey={listKey}
    />
    {#if surface === "sidebar"}
      <PaneDivider
        area="div2"
        label="Breite der Lese-Seitenleiste ändern"
        testId="pane-divider-reader"
        onGrab={readerGrab}
        onMove={readerMove}
        onRelease={readerRelease}
        onKey={readerKey}
      />
    {/if}
  {/if}

  <!-- Lesefläche für Bibelstellen (Task 8.7): nur im Notizen-Bereich
       (Task 7.2). Der Lese-Zustand bleibt global; die Notiz bleibt beim
       Lesen bearbeitbar, und beim Zurückwechseln in die Notizen kehrt
       die Fläche zurück. -->
  {#if ui.activeArea === "notizen"}
    <ReadingSurface />
  {/if}

  <!-- Globale Dialoge: Navigations-Guard, Lösch-Bestätigung (Task 6.2/6.3),
       Ordner-Lösch-Warnung (add-note-folders 6.1) und Tag-Verwaltung
       (address-user-feedback 2.1). -->
  <SaveGuardDialog />
  <DeleteNoteDialog />
  <DeleteFolderDialog />
  <TagManagerDialog />
</div>

<style>
  .app-shell {
    --nav-w: 236px;
    /* Fallback; live gesetzt aus panes.svelte.ts (Task 8.1). */
    --list-w: 332px;
    height: 100%;
    width: 100%;
    display: grid;
    background: var(--panel);
  }
  /* Eingeklappte Seitenleiste: schmale Icon-Spalte (nur expanded). */
  .app-shell.nav-collapsed {
    --nav-w: 60px;
  }

  /* Drei Pane (expanded). Zwischen Liste und Editor steht eine 8-px-Trenner-
     spalte ("div"), über die die Listenbreite zieht (Task 8.1). */
  .layout-expanded {
    grid-template-columns: var(--nav-w) var(--list-w) 8px 1fr;
    grid-template-rows: 1fr;
    grid-template-areas: "nav list div editor";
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
     --reader-w (aus readerSidebarWidthPx(), bei Resize neu berechnet; per
     Trenner resizeable, Task 8.1 — Trennerspalte "div2" an ihrer Kante).
     Die Fläche gibt es seit Task 7.2 nur in den Notizen — für die anderen
     Bereiche braucht es keine Raster-Varianten mehr. */
  .layout-expanded.reader-right {
    grid-template-columns: var(--nav-w) var(--list-w) 8px 1fr 8px var(--reader-w);
    grid-template-areas: "nav list div editor div2 reader";
  }
  .layout-expanded.reader-left {
    grid-template-columns: var(--reader-w) 8px var(--nav-w) var(--list-w) 8px 1fr;
    grid-template-areas: "reader div2 nav list div editor";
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
</style>