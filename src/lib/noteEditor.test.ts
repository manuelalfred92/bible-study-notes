/**
 * Einfüge-Brücke (Task 8.7, OpenSpec bible-reader §6): die drei Pfade von
 * „In Notiz einfügen" —
 * 1. gemounteter Editor (registrierte API) → direkt einfügen,
 * 2. vorhandener Entwurf → lose einfügen und zurückschreiben,
 * 3. keine Notiz offen → neue Notiz in der Standard-Kategorie anlegen.
 *
 * Ohne NWT-Import (Browser/jsdom) entsteht jeweils nur die formatierte
 * Referenz (`missingNwt`); synthetische Zielreferenz Psalm 37:10.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  insertBibleReference,
  noteEditor,
  setNoteEditorApi,
} from "./noteEditor.svelte";
import {
  backend,
  cancelAutosave,
  clearAllDrafts,
  closeCompactEditor,
  drafts,
  notes,
  refreshNotes,
  selectNote,
  startNewNote,
  ui,
} from "./state.svelte";
import { initSettings, resetSettings, settings } from "./settings.svelte";
import { resetAppStatus } from "./status.svelte";
import { bodyTextFromDocJSON } from "./richtext";
import type { InsertionOptions, InsertionResult, ReferenceTarget } from "./insertion";

/** Zielreferenz: Psalm 37, Vers 10 (synthetisch, kein Bibeltext). */
const TARGET: ReferenceTarget = {
  book: 19,
  body: { chapter: 37, chapterEnd: 37, verseSegments: [[10, 10]] },
};

beforeEach(async () => {
  ui.activeArea = "notizen";
  ui.activeCategory = null;
  ui.searchQuery = "";
  selectNote(null);
  closeCompactEditor();
  clearAllDrafts();
  notes.splice(0, notes.length);
  await backend.resetAll();
  resetSettings();
  resetAppStatus();
  localStorage.clear();
  await initSettings();
  setNoteEditorApi(null);
});

afterEach(() => {
  cancelAutosave(); // Keine hängenden Debounce-Timer über Tests hinweg.
  setNoteEditorApi(null);
  vi.restoreAllMocks();
});

describe("Pfad 1: gemounteter Editor", () => {
  it("fügt über die registrierte API ein und legt keine Notiz an", async () => {
    const calls: Array<{ target: ReferenceTarget; opts?: InsertionOptions }> = [];
    const stubResult: InsertionResult = {
      ok: true,
      quoteIncluded: false,
      missingNwt: false,
      formatted: "Ps 37:10",
    };
    setNoteEditorApi({
      insert: async (target, opts) => {
        calls.push({ target, opts });
        return stubResult;
      },
    });
    const result = await insertBibleReference(TARGET, { quoteOverride: true });
    expect(calls.length).toBe(1);
    expect(calls[0].target).toEqual(TARGET);
    expect(calls[0].opts).toEqual({ quoteOverride: true });
    expect(result).toBe(stubResult);
    expect(notes.length).toBe(0);
    expect(Object.keys(drafts).length).toBe(0);
    expect(noteEditor.api).toBeTruthy();
  });
});

describe("Pfad 2: vorhandener Entwurf", () => {
  it("schreibt die Referenz in den Entwurf zurück (ohne neue Notiz)", async () => {
    startNewNote(); // Erstentwurf „neu" ist der aktuelle Entwurfsschlüssel.
    const result = await insertBibleReference(TARGET);
    expect(result.ok).toBe(true);
    expect(result.formatted).toBe("Ps 37:10");
    // Ohne NWT wird nur die Referenz eingefügt (Import-Prompt-Fall).
    expect(result.missingNwt).toBe(true);
    expect(result.quoteIncluded).toBe(false);
    const draft = drafts["neu"];
    expect(draft).toBeTruthy();
    expect(draft.bodyJson).toBeTruthy();
    expect(bodyTextFromDocJSON(draft.bodyJson!)).toContain("Ps 37:10");
    expect(draft.dirty).toBe(true);
    // Kein Backend-Eintrag, keine Auswahl, kein createdNoteId.
    expect(notes.length).toBe(0);
    expect(ui.selectedNoteId).toBeNull();
    expect(result.createdNoteId).toBeUndefined();
  });
});

describe("Pfad 3: keine Notiz offen", () => {
  it("legt eine neue Notiz in der Standard-Kategorie an und wählt sie", async () => {
    // selectedNoteId null + isNewNote false → kein Entwurfsschlüssel.
    const result = await insertBibleReference(TARGET);
    expect(result.ok).toBe(true);
    expect(result.createdNoteId).toBeTruthy();
    await refreshNotes();
    expect(notes.length).toBe(1);
    expect(notes[0].id).toBe(result.createdNoteId);
    expect(notes[0].category).toBe(settings.defaultCategory); // „Allgemein"
    expect(ui.selectedNoteId).toBe(result.createdNoteId);
    const full = await backend.getNote(result.createdNoteId!);
    expect(full.bodyText).toContain("Ps 37:10");
    expect(full.title).toBe("");
  });

  it("nutzt die konfigurierte Standard-Kategorie", async () => {
    settings.defaultCategory = "Kongress";
    await insertBibleReference(TARGET);
    await refreshNotes();
    expect(notes[0].category).toBe("Kongress");
  });
});