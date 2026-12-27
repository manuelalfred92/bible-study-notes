import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import AppShell from "./AppShell.svelte";
import bottomNavSrc from "./BottomNav.svelte?raw";
import noteEditorSrc from "./NoteEditorPane.svelte?raw";
import noteListSrc from "./NoteListPane.svelte?raw";
import sidebarNavSrc from "./SidebarNav.svelte?raw";
import tabStripSrc from "./TabStrip.svelte?raw";
import {
  backend,
  closeCompactEditor,
  drafts,
  notes,
  refreshNotes,
  selectNote,
  setActiveArea,
  setActiveCategory,
  setSearchQuery,
  ui,
} from "../lib/state.svelte";

/** Setzt die Viewport-Breite und stößt ein Resize-Anlassung aus. */
function setViewport(width: number): void {
  Object.defineProperty(window, "innerWidth", {
    value: width,
    configurable: true,
    writable: true,
  });
  window.dispatchEvent(new Event("resize"));
}

// app.css wird per fs gelesen: Vites CSS-Modul-Handling stummt ?raw-Importe
// von CSS-Dateien im Test-Bundle auf leere Module ab. Vitest läuft stets vom
// Projektroot aus, daher ist process.cwd() hier deterministisch.
const appCss = readFileSync(resolve(process.cwd(), "src/app.css"), "utf-8");

/** Liest den Deklarationsblock einer CSS-Regel aus einem Komponenten-Quelltext. */
function cssRule(src: string, selector: string): string {
  const start = src.indexOf(selector);
  if (start === -1) return "";
  const open = src.indexOf("{", start);
  const close = src.indexOf("}", open);
  return src.slice(open + 1, close);
}

/** Prüft, dass eine CSS-Regel die genannten Deklarationen enthält (44×44-Ziele). */
function expectDeclarations(src: string, selector: string, decls: string[]): void {
  const block = cssRule(src, selector);
  expect(block, `CSS-Regel "${selector}" gefunden`).not.toBe("");
  for (const decl of decls) {
    expect(block, `"${selector}" enthält "${decl}"`).toContain(decl);
  }
}

async function seedNote(title: string, body: string): Promise<string> {
  const note = await backend.createNote({
    title,
    category: "Allgemein",
    bodyText: body,
  });
  await refreshNotes();
  return note.id;
}

beforeEach(() => {
  // Modul-State zwischen Tests zurücksetzen.
  setActiveArea("notizen");
  setActiveCategory(null);
  setSearchQuery("");
  ui.listScrollTop = 0;
  selectNote(null); // selectedNoteId = null, isNewNote = false
  closeCompactEditor(); // compactEditorOpen = false, isNewNote = false
  for (const key of Object.keys(drafts)) delete drafts[key];
  notes.splice(0, notes.length);
});

afterEach(() => {
  cleanup();
  setViewport(1440);
});

describe("AppShell Layouts (Tasks 3.1–3.3)", () => {
  it("zeigt bei 390px compact: untere Leiste, ein Pane, keine Sidebar", () => {
    setViewport(390);
    render(AppShell);
    const shell = document.querySelector(".app-shell")!;
    expect(shell.getAttribute("data-layout")).toBe("compact");
    expect(screen.getByTestId("bottom-nav")).toBeTruthy();
    expect(screen.queryByTestId("sidebar-nav")).toBeNull();
    expect(screen.queryByTestId("tab-nav")).toBeNull();
    // Einzelpane: nur die Liste, kein Editor gleichzeitig.
    expect(screen.getByTestId("note-list")).toBeTruthy();
    expect(screen.queryByTestId("note-editor")).toBeNull();
  });

  it("zeigt bei 768px medium: obere Leiste, zwei Pane", () => {
    setViewport(768);
    render(AppShell);
    const shell = document.querySelector(".app-shell")!;
    expect(shell.getAttribute("data-layout")).toBe("medium");
    expect(screen.getByTestId("tab-nav")).toBeTruthy();
    expect(screen.queryByTestId("bottom-nav")).toBeNull();
    expect(screen.getByTestId("note-list")).toBeTruthy();
    expect(screen.getByTestId("note-editor")).toBeTruthy();
  });

  it("zeigt bei 1440px expanded: Sidebar, drei Pane", () => {
    setViewport(1440);
    render(AppShell);
    const shell = document.querySelector(".app-shell")!;
    expect(shell.getAttribute("data-layout")).toBe("expanded");
    expect(screen.getByTestId("sidebar-nav")).toBeTruthy();
    expect(screen.getByTestId("note-list")).toBeTruthy();
    expect(screen.getByTestId("note-editor")).toBeTruthy();
  });

  it("schaltet Bereiche über die Navigation und markiert das aktive Element (Task 3.2)", async () => {
    setViewport(1440);
    render(AppShell);
    const einstellungen = screen.getByLabelText("Einstellungen");
    await fireEvent.click(einstellungen);
    expect(ui.activeArea).toBe("einstellungen");
    expect(einstellungen.getAttribute("aria-current")).toBe("page");
    // Notiz-Pane weichen dem Darstellungsbereich (Task 4).
    expect(screen.queryByTestId("note-list")).toBeNull();
    expect(screen.getByTestId("appearance-section")).toBeTruthy();
  });

  it("öffnet im compact-Layout den Editor mit Zurück-Steuerung (Task 3.3)", async () => {
    setViewport(390);
    const id = await seedNote("Testnotiz", "Inhalt");
    render(AppShell);
    await fireEvent.click(screen.getByTestId(`note-card-${id}`));
    // Editor ist jetzt sichtbar, Liste verdeckt.
    expect(screen.getByTestId("note-editor").getAttribute("data-note-id")).toBe(id);
    expect(screen.queryByTestId("note-list")).toBeNull();
    const back = screen.getByTestId("editor-back");
    await fireEvent.click(back);
    expect(screen.getByTestId("note-list")).toBeTruthy();
    expect(screen.queryByTestId("note-editor")).toBeNull();
  });

  it("öffnet im compact-Layout einen neuen Notizen-Entwurf (Task 3.3)", async () => {
    setViewport(390);
    render(AppShell);
    await fireEvent.click(screen.getByTestId("new-note"));
    // Der Editor übernimmt den Einzelpane, die Liste weicht.
    expect(screen.getByTestId("note-editor")).toBeTruthy();
    expect(screen.queryByTestId("note-list")).toBeNull();
    expect(screen.queryByTestId("editor-empty")).toBeNull();
    expect(screen.getByLabelText("Zurück zur Liste")).toBeTruthy();
  });

  it("legt eine neue Notiz an und migriert den Entwurf nach dem Speichern (Task 3.3)", async () => {
    setViewport(1440);
    render(AppShell);
    await fireEvent.click(screen.getByTestId("new-note"));
    expect(ui.isNewNote).toBe(true);
    expect(screen.queryByTestId("editor-empty")).toBeNull();

    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Erstentwurf";
    await fireEvent.input(title);
    const body = screen.getByTestId("editor-body") as HTMLTextAreaElement;
    body.value = "Inhalt der neuen Notiz";
    await fireEvent.input(body);
    await fireEvent.click(screen.getByTestId("editor-save"));

    // save() ist async: auf das Erscheinen in der Liste warten.
    expect(await screen.findByText("Erstentwurf")).toBeTruthy();
    expect(ui.isNewNote).toBe(false);
    const id = ui.selectedNoteId;
    expect(id).toBeTruthy();
    expect(drafts[id!]).toEqual({
      title: "Erstentwurf",
      bodyText: "Inhalt der neuen Notiz",
    });
    expect(drafts["neu"]).toBeUndefined();
  });
});

describe("Zustandserhalt über Layoutwechsel (Task 3.5)", () => {
  it("behält ausgewählte Notiz und Entwurf beim Wechsel von expanded nach compact", async () => {
    const id = await seedNote("Behalt mich", "Erster Inhalt");
    setViewport(1440);
    const { unmount } = render(AppShell);
    await fireEvent.click(screen.getByTestId(`note-card-${id}`));

    // Entwurf tippen.
    const body = screen.getByTestId("editor-body") as HTMLTextAreaElement;
    body.value = "Mein Entwurf";
    await fireEvent.input(body);

    // Auf Phone-Breite verkleinern — Komponente bleibt gemountet.
    setViewport(390);
    const shell = document.querySelector(".app-shell")!;
    // Der Layout-Wechsel wird asynchron (Mikrotask) ins DOM gespiegelt.
    await vi.waitFor(() => {
      expect(shell.getAttribute("data-layout")).toBe("compact");
    });
    // compactEditorOpen wurde durch die Auswahl gesetzt → Editor bleibt offen.
    const editor = screen.getByTestId("note-editor");
    expect(editor.getAttribute("data-note-id")).toBe(id);
    const bodyAfter = screen.getByTestId("editor-body") as HTMLTextAreaElement;
    expect(bodyAfter.value).toBe("Mein Entwurf");

    unmount();
  });

  it("behält aktive Kategorie beim Wechsel der Pane-Anordnung", async () => {
    setViewport(1440);
    render(AppShell);
    const kongress = screen.getByRole("button", { name: "Kongress" });
    await fireEvent.click(kongress);
    setViewport(768);
    const chips = screen.getByTestId("cat-chips");
    const active = chips.querySelector(".chip.active");
    expect(active?.textContent).toBe("Kongress");
  });

  it("merkt und stellt die Listen-Scrollposition beim Pane-Wechsel wieder her", async () => {
    setViewport(390);
    const id = await seedNote("Scroll", "Inhalt");
    render(AppShell);
    const scroller = screen.getByTestId("list-scroll") as HTMLDivElement;
    scroller.scrollTop = 120;
    await fireEvent.scroll(scroller);
    expect(ui.listScrollTop).toBe(120);

    // Im Einzelpane ersetzt der Editor die Liste — sie wird abgebaut.
    await fireEvent.click(screen.getByTestId(`note-card-${id}`));
    expect(screen.queryByTestId("note-list")).toBeNull();

    // Zurück zur Liste: frisches DOM, aber gemerkte Position.
    await fireEvent.click(screen.getByLabelText("Zurück zur Liste"));
    await vi.waitFor(() => {
      const after = screen.getByTestId("list-scroll") as HTMLDivElement;
      expect(after.scrollTop).toBe(120);
    });
  });
});

describe("Touch- und Typografie-Regeln (Task 3.4)", () => {
  it("beschriftet Icon-Only-Steuerungen auf Deutsch", async () => {
    setViewport(390);
    const id = await seedNote("Ziel", "Inhalt");
    render(AppShell);
    expect(screen.getByLabelText("Neue Notiz")).toBeTruthy();
    expect(screen.getByLabelText("Notizen durchsuchen")).toBeTruthy();
    for (const label of ["Notizen", "Bibel", "Import", "Einstellungen"]) {
      expect(screen.getByLabelText(label)).toBeTruthy();
    }
    await fireEvent.click(screen.getByTestId(`note-card-${id}`));
    expect(screen.getByLabelText("Zurück zur Liste")).toBeTruthy();
  });

  it("deklariert 44×44-Ziele und Typografie-Regeln in der CSS-Quelle", () => {
    // jsdom wertet Svelte-Scoped-Styles nicht aus (Probe: kein einziger
    // <style>-Tag im Dokument), die Größenangaben werden deshalb direkt an
    // der CSS-Quelle geprüft — deterministisch und ohne Layout-Engine.
    expectDeclarations(noteListSrc, ".icon-btn", ["width: 44px", "height: 44px"]);
    expectDeclarations(noteListSrc, ".search-box", ["height: 44px"]);
    expectDeclarations(noteListSrc, ".chip", ["min-height: 44px"]);
    expectDeclarations(noteEditorSrc, ".icon-btn", ["width: 44px", "height: 44px"]);
    expectDeclarations(noteEditorSrc, ".btn-save", ["height: 44px"]);
    expectDeclarations(bottomNavSrc, ".nav-item", ["min-width: 44px", "min-height: 44px"]);
    expectDeclarations(tabStripSrc, ".nav-item", ["min-width: 44px"]);
    expectDeclarations(sidebarNavSrc, ".nav-item", ["height: 44px"]);
    // Typografie (Task 3.4): Basistext ≥ 16px, saubere Umbruchregeln,
    // sichtbare Fokus-Ringe für Tastaturbedienung.
    expect(appCss).toContain("--font-size: 16px");
    expect(appCss).toContain("overflow-wrap: anywhere");
    expect(appCss).toMatch(/:focus-visible\s*\{[^}]*outline/);
    // Task 4.4: Im Kompaktmodus bleibt der Notiztext niemals unter 16px.
    expect(noteEditorSrc).toContain("max(16px, var(--content-font-size))");
  });
});