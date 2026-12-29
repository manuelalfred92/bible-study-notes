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
import { open } from "@tauri-apps/plugin-dialog";
import { markdownExport } from "../lib/api";
import { resetBackupFlow } from "../lib/backupFlow.svelte";
import {
  backend,
  cancelAutosave,
  clearTagsState,
  closeCompactEditor,
  drafts,
  notes,
  refreshNotes,
  refreshTags,
  selectNote,
  setActiveArea,
  setSearchQuery,
  setIsNewNote,
  ui,
} from "../lib/state.svelte";
import { initSettings, resetSettings, setBool } from "../lib/settings.svelte";
import { appStatus, resetAppStatus } from "../lib/status.svelte";
import { closeReader, reading } from "../lib/reading.svelte";
import { isRichDocJSON } from "../lib/richtext";

/** NWT-Simulationsstatus für die Einfüge-Tests (7.x). */
function appStatusSetHasBible(v: boolean): void {
  appStatus.hasBible = v;
}

// Task 7.x: Im Test gilt die NWT als importiert — mit synthetischem
// Versentext (keine echten Publications-Inhalte, Spec-Regel).
// Task 11.5: Markdown-Export-Befehl simulieren; Dateidialog wählen.
vi.mock("../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/api")>();
  return {
    ...actual,
    bibleChapterVerseCount: vi.fn(async () => 12),
    bibleVerseText: vi.fn(async () => "Synthetischer Versentext."),
    markdownExport: vi.fn(),
  };
});
vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => null),
  save: vi.fn(async () => null),
}));
// Plattform-Kennung mockbar (add-android-build): der Markdown-Export-
// Button ist Desktop-only und unter Android unsichtbar.
const platformMocks = vi.hoisted(() => ({ kind: "desktop" as "desktop" | "android" }));
vi.mock("../lib/platform.svelte", () => ({
  platform: () => platformMocks.kind,
}));

async function seedNote(title: string, body: string): Promise<string> {
  const note = await backend.createNote({
    title,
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

const mockedOpen = vi.mocked(open);
const markdownMock = vi.mocked(markdownExport);

beforeEach(async () => {
  platformMocks.kind = "desktop";
  setActiveArea("notizen");
  ui.activeTagId = null;
  clearTagsState();
  setSearchQuery("");
  selectNote(null);
  closeCompactEditor();
  for (const key of Object.keys(drafts)) delete drafts[key];
  notes.splice(0, notes.length);
  await backend.resetAll();
  resetSettings();
  resetAppStatus();
  resetBackupFlow();
  localStorage.clear();
  await initSettings();
  // Lese-Store zurücksetzen (modul-globaler Zustand, Task 8.x).
  closeReader();
  reading.reference = null;
  reading.body = null;
  reading.noteRefs = [];
  reading.noteRefIndex = -1;
  reading.source = "note";
  // Dialog- und Export-Mocks zurücksetzen (Task 11.5).
  mockedOpen.mockReset();
  mockedOpen.mockResolvedValue(null);
  markdownMock.mockReset();
});

afterEach(() => {
  cleanup();
  cancelAutosave(); // Keine hängenden Debounce-Timer über Tests hinweg.
  closeReader();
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
    appStatusSetHasBible(true);
    render(NoteEditorPane);
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Meine Notiz";
    await fireEvent.input(title);
    await fireEvent.click(screen.getByTestId("insert-bible-quote"));
    // Picker (Toolbar-Modus): Psalm → Kapitel 37 → Vers 10 bestätigen.
    await fireEvent.click(await screen.findByTestId("picker-book-19"));
    await fireEvent.click(await screen.findByTestId("picker-chapter-37"));
    await fireEvent.click(await screen.findByTestId("picker-verse-10"));
    expect(screen.getByTestId("picker-summary").textContent).toContain(
      "Psalm 37:10 · 1 Vers",
    );
    await fireEvent.click(screen.getByTestId("picker-confirm"));
    const body = screen.getByTestId("editor-body");
    // Referenz im Kurz-Format („Ps 37:10"), Zitat mit synthetischem Text.
    await vi.waitFor(() => {
      expect(body.textContent ?? "").toContain("Ps 37:10");
    });
    expect(body.querySelector(".quote-ref")?.textContent).toBe("Ps 37:10 · NWT");
    expect(body.textContent).toContain("Synthetischer Versentext.");

    await fireEvent.click(screen.getByTestId("editor-save"));
    await vi.waitFor(() => {
      expect(notes.length).toBe(1);
    });
    const id = ui.selectedNoteId;
    expect(id).toBeTruthy();
    expect(notes[0].title).toBe("Meine Notiz");
    expect(notes[0].tags).toHaveLength(0); // Neue Notiz startet ohne Kategorie.
    expect(drafts["neu"]).toBeUndefined();
    expect(drafts[id!].dirty).toBe(false);
    // Rich-Text landete als Dokument-JSON im Backend.
    const full = await backend.getNote(id!);
    expect(isRichDocJSON(full.bodyJson)).toBe(true);
    // Caption ist Attribut (nicht editierbarer Text); der Zitatabsatz
    // enthält den Vers-Text der (simulierten) NWT.
    expect(full.bodyText).toContain("Synthetischer Versentext.");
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
  it("Kategorie über die Tag-Zeile zuweisen aktualisiert Notiz und Liste", async () => {
    const tag = await backend.createTag("Kongress");
    await refreshTags();
    const id = await seedNote("Kategorisieren", "Inhalt");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Inhalt");
    const pick = screen.getByTestId(`editor-tag-${tag.id}`);
    expect(pick.getAttribute("aria-pressed")).toBe("false");
    await fireEvent.click(pick);
    await vi.waitFor(() => {
      expect(notes[0].tags.map((t) => t.id)).toEqual([tag.id]);
    });
    const full = await backend.getNote(id);
    expect(full.tags.map((t) => t.id)).toEqual([tag.id]);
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

  it("Bibelstelle einfügen: Picker führt von Buch über Kapitel zum Vers", async () => {
    setIsNewNote(true);
    appStatusSetHasBible(true);
    setBool("autosave", false);
    render(NoteEditorPane);
    await fireEvent.click(screen.getByTestId("insert-bible-quote"));
    // Toolbar-Modus ohne Trigger: volle Buchliste (Test-ID 1 = 1. Mose).
    await screen.findByTestId("picker-book-1");
    await fireEvent.click(screen.getByTestId("picker-book-19"));
    await fireEvent.click(await screen.findByTestId("picker-chapter-37"));
    await fireEvent.click(await screen.findByTestId("picker-verse-10"));
    await fireEvent.click(screen.getByTestId("picker-confirm"));
    const body = screen.getByTestId("editor-body");
    await vi.waitFor(() => {
      expect(body.querySelector("blockquote.quote-block")).toBeTruthy();
    });
    const quote = body.querySelector("blockquote.quote-block");
    // Caption aus Attributen, editierbarer Zitatabsatz mit Vers-Text.
    expect(quote?.querySelector(".quote-ref")?.textContent).toBe("Ps 37:10 · NWT");
    expect(quote?.querySelector("p")?.textContent).toContain("Synthetischer Versentext.");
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

describe("Statuszeile und Referenz-Aktivierung (Task 8.x)", () => {
  it("zählt Wörter, Lesezeit und erkannte Bibelstellen", async () => {
    const id = await seedNote("Referenzen", "Ich lese heute Ps 37:10 und Ps 119:105.");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Ps 37:10");
    const status = screen.getByTestId("editor-status");
    expect(status.textContent).toContain("8 Wörter");
    expect(status.textContent).toContain("ca. 1 Min. Lesezeit");
    expect(screen.getByTestId("editor-ref-count").textContent).toBe(
      "2 Bibelstellen erkannt · 0 geöffnet",
    );
  });

  it("ein Klick auf eine Inline-Bibelstelle öffnet die Lesefläche mit Notiz-Kontext", async () => {
    const id = await seedNote("Zwei Stellen", "Erstens Ps 37:10, zweitens Ps 119:105.");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Ps 37:10");
    const refs = screen.getByTestId("editor-body").querySelectorAll(".bible-ref");
    expect(refs.length).toBe(2);
    await fireEvent.click(refs[0]);
    await vi.waitFor(() => {
      expect(reading.open).toBe(true);
    });
    expect(reading.source).toBe("note");
    expect(reading.reference).toMatchObject({ book: 19, chapter: 37, from: 10, to: 10 });
    expect(reading.noteRefs.length).toBe(2);
    expect(reading.noteRefIndex).toBe(0);
    // Statuszeile zählt die geöffnete Stelle.
    expect(screen.getByTestId("editor-ref-count").textContent).toContain("1 geöffnet");
  });

  it("die zweite Stelle öffnet mit Index 1 in der Referenzliste", async () => {
    const id = await seedNote("Reihenfolge", "Erstens Ps 37:10, zweitens Ps 119:105.");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Ps 37:10");
    const refs = screen.getByTestId("editor-body").querySelectorAll(".bible-ref");
    expect(refs.length).toBe(2);
    await fireEvent.click(refs[1]);
    await vi.waitFor(() => {
      expect(reading.open).toBe(true);
    });
    expect(reading.reference).toMatchObject({ book: 19, chapter: 119, from: 105, to: 105 });
    expect(reading.noteRefIndex).toBe(1);
  });
});

describe("Markdown-Export der einzelnen Notiz (11.5)", () => {
  it("exportiert die gewählte Notiz in das gewählte Verzeichnis", async () => {
    const id = await seedNote("Export-test", "Inhalt der Notiz.");
    selectNote(id);
    markdownMock.mockResolvedValue({ fileCount: 1, dir: "/tmp/md" });
    render(NoteEditorPane);
    await waitForBodyText("Inhalt der Notiz.");
    mockedOpen.mockResolvedValue("/tmp/md");

    await fireEvent.click(screen.getByTestId("editor-markdown-export"));
    expect(mockedOpen).toHaveBeenCalledWith(
      expect.objectContaining({ directory: true }),
    );
    expect(markdownMock).toHaveBeenCalledWith("/tmp/md", id);

    const message = await screen.findByTestId("editor-export-message");
    expect(message.textContent).toContain("1 Markdown-Datei");
  });

  it("sichert zuerst ungespeicherte Entwurfsänderungen", async () => {
    const id = await seedNote("Alt-Titel", "Inhalt.");
    selectNote(id);
    markdownMock.mockResolvedValue({ fileCount: 1, dir: "/tmp/md" });
    mockedOpen.mockResolvedValue("/tmp/md");
    render(NoteEditorPane);
    await waitForBodyText("Inhalt.");

    // Titel ändern (Entwurf wird damit „dirty", aber nicht gespeichert).
    const title = screen.getByTestId("editor-title") as HTMLInputElement;
    title.value = "Neu-Titel";
    await fireEvent.input(title);
    expect(drafts[id]?.dirty).toBe(true);

    await fireEvent.click(screen.getByTestId("editor-markdown-export"));
    // Export läuft über mehrere Asynchron-Schritte (Speichern → Dialog →
    // Befehl); auf die Meldung warten, dann prüfen.
    const message = await screen.findByTestId("editor-export-message");
    expect(message.textContent).toContain("1 Markdown-Datei");
    expect(markdownMock).toHaveBeenCalledWith("/tmp/md", id);
    // Der gespeicherte Stand enthält den neuen Titel.
    const stored = notes.find((n) => n.id === id);
    expect(stored?.title).toBe("Neu-Titel");
  });

  it("Fehler beim Export erscheinen als Fehlermeldung", async () => {
    const id = await seedNote("Fehler-Export", "Inhalt.");
    selectNote(id);
    markdownMock.mockRejectedValue("Das Zielverzeichnis wurde nicht gefunden.");
    mockedOpen.mockResolvedValue("/tmp/verwehrt");
    render(NoteEditorPane);
    await waitForBodyText("Inhalt.");

    await fireEvent.click(screen.getByTestId("editor-markdown-export"));
    const message = await screen.findByTestId("editor-export-message");
    expect(message.textContent).toContain(
      "Das Zielverzeichnis wurde nicht gefunden.",
    );
    expect(message.getAttribute("role")).toBe("alert");
  });

  it("blendet den Export-Button unter Android aus (kein Ordner-Dialog)", async () => {
    platformMocks.kind = "android";
    const id = await seedNote("Android-Test", "Inhalt.");
    selectNote(id);
    render(NoteEditorPane);
    await waitForBodyText("Inhalt.");

    // Export-Button fehlt unter Android; Löschen bleibt erhalten.
    expect(screen.queryByTestId("editor-markdown-export")).toBeNull();
    expect(screen.getByTestId("editor-delete")).toBeTruthy();
  });
});