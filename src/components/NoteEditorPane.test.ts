/**
 * Notiz-Editor als Komponente (Task-Gruppe 6.2/6.3): Entwurfs-Fluss für
 * Titel und Rich-Text, explizites Speichern (Button/Strg+S), Autosave mit
 * Debounce, Kategorie-Umschalter, Lösierungs-Auslöser und die
 * Werkzeugleisten-Interaktion (Bibelstelle, Formatstatus).
 *
 * Texteingabe in ProseMirror läuft in jsdom über die Toolbar-Befehle
 * (Bibelstelle einfügen, fett …) — deterministisch und ohne Selection-
 * Simulation.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import NoteEditorPane from "./NoteEditorPane.svelte";
import {
  backend,
  cancelAutosave,
  closeCompactEditor,
  drafts,
  notes,
  refreshNotes,
  selectNote,
  setActiveArea,
  setActiveCategory,
  setSearchQuery,
  setIsNewNote,
  ui,
} from "../lib/state.svelte";
import { initSettings, resetSettings, setBool } from "../lib/settings.svelte";
import { isRichDocJSON } from "../lib/richtext";

async function seedNote(title: string, body: string): Promise<string> {
  const note = await backend.createNote({
    title,
    category: "Allgemein",
    bodyText: body,
  });
  await refreshNotes();
  return note.id;
}

/** Wartiert, bis der Rich-Text-Editor den Inhalt der Notiz zeigt. */
async function waitForBodyText(text: string): Promise<void> {
  await vi.waitFor(() => {
    const body = screen.getByTestId("editor-body");
    expect(body.textContent ?? "").toContain(text);
  });
}

beforeEach(async () => {
  setActiveArea("notizen");
  setActiveCategory(null);
  setSearchQuery("");
  selectNote(null);
  closeCompactEditor();
  for (const key of Object.keys(drafts)) delete drafts[key];
  notes.splice(0, notes.length);
  await backend.resetAll();
  resetSettings();
  localStorage.clear();
  await initSettings();
});

afterEach(() => {
  cleanup();
  cancelAutosave(); // Keine hängenden Debounce-Timer über Tests hinweg.
});

describe("Entwurfs-Zustände", () => {
  it("ohne Auswahl zeigt der Editor den Leeren-Zustand", () => {
    render(NoteEditorPane);
    expect(screen.getByTestId("editor-empty")).toBeTruthy();
    expect(screen.queryByTestId("editor-title")).toBeNull();
  });

  it("lädt den Inhalt einer bestehender Notiz in den Entwurf", async () => {
    const id = await seedNote("Bestanden", "Voriger Inhalt");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Voriger Inhalt");
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    expect(title.value).toBe("Bestanden");
    expect(drafts[id].loaded).toBe(true);
    expect(drafts[id].dirty).toBe(false);
  });
});

describe("Explizites Speichern (Autosave aus)", () => {
  beforeEach(() => {
    setBool("autosave", false);
  });

  it("Erstentwurf: Titel + Bibelstelle speichern und Entwurf migrieren", async () => {
    setIsNewNote(true);
    render(NoteEditorPane);
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Meine Notiz";
    await fireEvent.input(title);
    await fireEvent.click(screen.getByTestId("insert-bible-quote"));
    // Caption bleibt als Attribut-Text erhalten (nicht editierbarer Text).
    const body = screen.getByTestId("editor-body");
    expect(body.textContent ?? "").toContain("Neue Bibelstelle");
    expect(body.querySelector(".quote-ref")?.textContent).toBe("Neue Bibelstelle · NWT");

    await fireEvent.click(screen.getByTestId("editor-save"));
    await vi.waitFor(() => {
      expect(notes.length).toBe(1);
    });
    const id = ui.selectedNoteId;
    expect(id).toBeTruthy();
    expect(notes[0].title).toBe("Meine Notiz");
    expect(notes[0].category).toBe("Allgemein"); // Standardkategorie
    expect(drafts["neu"]).toBeUndefined();
    expect(drafts[id!].dirty).toBe(false);
    // Rich-Text landete als Dokument-JSON im Backend.
    const full = await backend.getNote(id!);
    expect(isRichDocJSON(full.bodyJson)).toBe(true);
    // Caption ist Attribut, nicht Text — der Zitatabsatz ist noch leer.
    expect(full.bodyText).toBe("");
  });

  it("Strg+S sichert den Entwurf", async () => {
    setIsNewNote(true);
    render(NoteEditorPane);
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Per Tastatur";
    await fireEvent.input(title);
    await fireEvent.keyDown(window, { key: "s", ctrlKey: true });
    await vi.waitFor(() => {
      expect(notes.length).toBe(1);
    });
    expect(notes[0].title).toBe("Per Tastatur");
  });

  it("ohne Automatisch speichern erscheint der Hinweis auf ungespeicherte Änderungen", async () => {
    const id = await seedNote("Hinweis", "Inhalt");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Inhalt");
    expect(screen.queryByTestId("editor-unsaved")).toBeNull();
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Geändert";
    await fireEvent.input(title);
    const hint = screen.getByTestId("editor-unsaved");
    expect(hint.getAttribute("role")).toBe("status");
    expect(screen.getByTestId("editor-save").hasAttribute("disabled")).toBe(false);
    await fireEvent.click(screen.getByTestId("editor-save"));
    await vi.waitFor(() => {
      expect(screen.queryByTestId("editor-unsaved")).toBeNull();
    });
    expect(drafts[id].dirty).toBe(false);
  });
});

describe("Automatisches Speichern", () => {
  it("sichert nach Debounce ohne Bedienen", async () => {
    const id = await seedNote("Alt", "Inhalt");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Inhalt");
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Neu";
    await fireEvent.input(title);
    // Debounce 800 ms: der Entwurf wird von selbst gespeichert.
    await vi.waitFor(
      () => {
        expect(drafts[id].dirty).toBe(false);
      },
      { timeout: 4000 },
    );
    const full = await backend.getNote(id);
    expect(full.title).toBe("Neu");
    // Mit Automatik-Speichern erscheint der Hinweis nie.
    expect(screen.queryByTestId("editor-unsaved")).toBeNull();
  });

  it("mit Automatisch speichern erscheint der Hinweis nie", async () => {
    const id = await seedNote("Ohne Hinweis", "Inhalt");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Inhalt");
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Geändert";
    await fireEvent.input(title);
    expect(screen.queryByTestId("editor-unsaved")).toBeNull();
  });
});

describe("Kategorie und Löschen", () => {
  it("Kategorie im Editor wechseln aktualisiert Notiz und Liste", async () => {
    const id = await seedNote("Kategorisieren", "Inhalt");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Inhalt");
    const select = screen.getByTestId("editor-category") as HTMLSelectElement;
    expect(select.value).toBe("Allgemein");
    select.value = "Kongress";
    await fireEvent.change(select);
    await vi.waitFor(() => {
      expect(notes[0].category).toBe("Kongress");
    });
    const full = await backend.getNote(id);
    expect(full.category).toBe("Kongress");
    expect(drafts[id].category).toBe("Kongress");
  });

  it("Löschen löst die Bestätigungs-Anfrage aus (Dialog selbst in AppShell)", async () => {
    const id = await seedNote("Wegkandidat", "Inhalt");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Inhalt");
    await fireEvent.click(screen.getByTestId("editor-delete"));
    expect(ui.deleteConfirmId).toBe(id);
  });
});

describe("Werkzeugleiste (Task 6.1)", () => {
  it("Format-Buttons spiegeln den aktiven Zustand", async () => {
    setIsNewNote(true);
    setBool("autosave", false);
    render(NoteEditorPane);
    const bold = screen.getByTestId("fmt-bold");
    expect(bold.getAttribute("aria-pressed")).toBe("false");
    await fireEvent.click(bold);
    expect(bold.getAttribute("aria-pressed")).toBe("true");
    await fireEvent.click(bold);
    expect(bold.getAttribute("aria-pressed")).toBe("false");
  });

  it("Bibelstelle einfügen legt einen editierbaren Zitatabsatz an", async () => {
    setIsNewNote(true);
    setBool("autosave", false);
    render(NoteEditorPane);
    await fireEvent.click(screen.getByTestId("insert-bible-quote"));
    const body = screen.getByTestId("editor-body");
    const quote = body.querySelector("blockquote.quote-block");
    expect(quote).toBeTruthy();
    // Caption aus Attributen, Inhalt als editierbarer Absatz darunter.
    expect(quote?.querySelector(".quote-ref")?.textContent).toBe("Neue Bibelstelle · NWT");
    expect(quote?.querySelector("p")).toBeTruthy();
    expect(drafts["neu"].dirty).toBe(true);
  });
});

describe("Auswahl-Werkzeugleiste (Task 6.5)", () => {
  /** Erzeugt eine DOM-Auswahl im Rich-Text-Editor und meldet sie an. */
  function selectEditorText(from: number, to: number): void {
    const body = screen.getByTestId("editor-body");
    const textNode = body.querySelector("p")?.firstChild;
    expect(textNode, "Absetz mit Textknoten").toBeTruthy();
    const range = document.createRange();
    range.setStart(textNode!, from);
    range.setEnd(textNode!, to);
    const sel = window.getSelection();
    sel?.removeAllRanges();
    sel?.addRange(range);
    document.dispatchEvent(new Event("selectionchange"));
  }

  /** Auswahl auf ein Element außerhalb des Editors legen (Tap außerhalb). */
  function selectOutside(): void {
    const outside = document.querySelector(".note-meta") ?? document.body;
    const range = document.createRange();
    range.selectNodeContents(outside);
    const sel = window.getSelection();
    sel?.removeAllRanges();
    sel?.addRange(range);
    document.dispatchEvent(new Event("selectionchange"));
  }

  beforeEach(() => {
    setBool("autosave", false);
  });

  it("erscheint bei Textauswahl mit Kopieren-Aktion", async () => {
    const id = await seedNote("Auswahl", "Verlass dich auf Jehova");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Verlass dich");
    expect(screen.queryByTestId("selection-toolbar")).toBeNull();

    selectEditorText(0, 7); // „Verlass“
    // Svelte-5-Update nach der Auswahlmeldung ist asynchron.
    const bar = await screen.findByTestId("selection-toolbar");
    expect(bar.getAttribute("role")).toBe("toolbar");
    expect(screen.getByTestId("sel-copy").textContent).toContain("Kopieren");
  });

  it("Kopieren legt den Auswahltext in die Zwischenablage", async () => {
    const writeText = vi.fn(async (_text: string) => {});
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
    const id = await seedNote("Auswahl", "Verlass dich auf Jehova");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Verlass dich");

    selectEditorText(0, 7);
    await screen.findByTestId("sel-copy");
    await fireEvent.click(screen.getByTestId("sel-copy"));
    expect(writeText).toHaveBeenCalledWith("Verlass");
    // Rückmeldung „Kopiert“ erscheint asynchron.
    await vi.waitFor(() => {
      expect(screen.getByTestId("sel-copy").textContent).toContain("Kopiert");
    });
  });

  it("verschwindet bei gelehrter Auswahl und Auswahl außerhalb des Editors", async () => {
    const id = await seedNote("Auswahl", "Verlass dich auf Jehova");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Verlass dich");

    selectEditorText(0, 7);
    await screen.findByTestId("selection-toolbar");

    // Gelehrt: keine Auswahl mehr → Leiste weg.
    const sel = window.getSelection();
    sel?.removeAllRanges();
    document.dispatchEvent(new Event("selectionchange"));
    await vi.waitFor(() => {
      expect(screen.queryByTestId("selection-toolbar")).toBeNull();
    });

    // Auswahl außerhalb des Editors → Leiste bleibt weg.
    selectOutside();
    expect(screen.queryByTestId("selection-toolbar")).toBeNull();
  });

  it("bleibt vollständig verborgen, wenn „Auswahl-Werkzeugleiste“ aus ist", async () => {
    setBool("selectionToolbar", false);
    const id = await seedNote("Auswahl", "Verlass dich auf Jehova");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Verlass dich");

    selectEditorText(0, 7);
    expect(screen.queryByTestId("selection-toolbar")).toBeNull();
  });

  it("zeigt den Extern-Slot nur bei aktivierter externer Suche", async () => {
    const id = await seedNote("Auswahl", "Verlass dich auf Jehova");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Verlass dich");

    // Default (externe Suche aus): Slot fehlt.
    selectEditorText(0, 7);
    expect(screen.queryByTestId("sel-external-search")).toBeNull();

    setBool("externalSearchEnabled", true);
    // Bei erneuter Auswahlmeldung erscheint der Slot mit „Auf jw.org suchen“.
    document.dispatchEvent(new Event("selectionchange"));
    const slot = await screen.findByTestId("sel-external-slot");
    expect(slot).toBeTruthy();
    expect(screen.getByTestId("sel-external-search").textContent).toBe(
      "Auf jw.org suchen",
    );
  });
});