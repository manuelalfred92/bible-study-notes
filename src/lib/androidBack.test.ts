/**
 * Android-Zurück-Kette (add-android-build, Nutzer-Feedback).
 *
 * Die Native-Seite fragt bei jedem Zurück-Treten das Frontend; die Kette
 * muss pro Tritt genau eine Stufe weitergehen. Die Tests prüfen die
 * Reihenfolge synchron — keine DOM- und keine Backend-Bindung nötig,
 * jeder Schritt ist eine reine Status-Operation.
 */
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  handleAndroidBack,
  registerAndroidBackHandler,
  registerBackHandler,
} from "./androidBack.svelte";
import { clearAllDrafts, drafts, ui } from "./state.svelte";
import { settings } from "./settings.svelte";
import { reading } from "./reading.svelte";
import { importFlow } from "./importFlow.svelte";

/** Abmelde-Funktionen der in den Tests registrierten Handler. */
const offs: Array<() => void> = [];

function register(handler: () => boolean): void {
  offs.push(registerBackHandler(handler));
}

function resetState(): void {
  ui.activeArea = "notizen";
  ui.selectedNoteId = null;
  ui.isNewNote = false;
  ui.compactEditorOpen = false;
  ui.pendingNav = null;
  ui.deleteConfirmId = null;
  ui.tagManagerOpen = false;
  reading.open = false;
  importFlow.dialog = null;
  importFlow.busy = false;
  clearAllDrafts();
  settings.autosave = true;
}

beforeEach(resetState);
afterEach(() => {
  for (const off of offs) off();
  offs.length = 0;
  resetState();
});

describe("Android-Zurück-Kette", () => {
  it("liefert false, wenn nichts mehr zurückzuholen ist", () => {
    expect(handleAndroidBack()).toBe(false);
  });

  it("bricht den Navigations-Guard ab", () => {
    ui.pendingNav = {
      area: "bibel",
      noteId: null,
      newNote: false,
      closeEditor: false,
    };
    expect(handleAndroidBack()).toBe(true);
    expect(ui.pendingNav).toBeNull();
  });

  it("schließt die Lösch-Bestätigung", () => {
    ui.deleteConfirmId = "n-1";
    expect(handleAndroidBack()).toBe(true);
    expect(ui.deleteConfirmId).toBeNull();
  });

  it("bevorzugt den Guard vor der Lösch-Bestätigung", () => {
    ui.pendingNav = {
      area: "notizen",
      noteId: "n-1",
      newNote: false,
      closeEditor: false,
    };
    ui.deleteConfirmId = "n-1";
    handleAndroidBack();
    expect(ui.pendingNav).toBeNull();
    expect(ui.deleteConfirmId).toBe("n-1");
  });

  it("schließt den Tag-Verwaltungs-Dialog", () => {
    ui.tagManagerOpen = true;
    expect(handleAndroidBack()).toBe(true);
    expect(ui.tagManagerOpen).toBe(false);
  });

  it("schließt den Import-Dialog", () => {
    importFlow.dialog = "paste";
    expect(handleAndroidBack()).toBe(true);
    expect(importFlow.dialog).toBeNull();
  });

  it("hält den Import-Dialog während eines laufenden Commits offen", () => {
    importFlow.dialog = "nwt-confirm";
    importFlow.busy = true;
    expect(handleAndroidBack()).toBe(true);
    expect(importFlow.dialog).toBe("nwt-confirm");
  });

  it("schließt die Lesefläche im Notizen-Bereich", () => {
    reading.open = true;
    expect(handleAndroidBack()).toBe(true);
    expect(reading.open).toBe(false);
  });

  it("wechselt den Bereich statt einer unsichtbaren Lesefläche zu schließen", () => {
    reading.open = true;
    ui.activeArea = "bibel";
    expect(handleAndroidBack()).toBe(true);
    expect(ui.activeArea).toBe("notizen");
    expect(reading.open).toBe(true);
  });

  it("schließt die Lesefläche vor dem Kompakt-Editor", () => {
    reading.open = true;
    ui.compactEditorOpen = true;
    handleAndroidBack();
    expect(reading.open).toBe(false);
    expect(ui.compactEditorOpen).toBe(true);
  });

  it("schließt den Kompakt-Editor ohne offene Änderungen", () => {
    ui.compactEditorOpen = true;
    expect(handleAndroidBack()).toBe(true);
    expect(ui.compactEditorOpen).toBe(false);
  });

  it("öffnet den Guard statt einen unsauberen Kompakt-Editor zu schließen", () => {
    ui.compactEditorOpen = true;
    ui.selectedNoteId = "n-1";
    drafts["n-1"] = {
      title: "T",
      bodyText: "x",
      bodyJson: null,
      tagIds: [],
      dirty: true,
      loaded: true,
    };
    settings.autosave = false;
    expect(handleAndroidBack()).toBe(true);
    expect(ui.compactEditorOpen).toBe(true);
    expect(ui.pendingNav).not.toBeNull();
    expect(ui.pendingNav?.closeEditor).toBe(true);
  });

  it("kehrt aus jedem anderen Bereich auf die Notizen zurück", () => {
    ui.activeArea = "einstellungen";
    expect(handleAndroidBack()).toBe(true);
    expect(ui.activeArea).toBe("notizen");
  });

  it("lässt komponenteneigene Handler vor der zentralen Kette laufen", () => {
    let closed = false;
    register(() => {
      closed = true;
      return true;
    });
    reading.open = true;
    expect(handleAndroidBack()).toBe(true);
    expect(closed).toBe(true);
    // Die zentrale Kette wurde nicht angefasst.
    expect(reading.open).toBe(true);
  });

  it("fällt durch, wenn ein Handler den Tritt nicht verbraucht", () => {
    register(() => false);
    reading.open = true;
    expect(handleAndroidBack()).toBe(true);
    expect(reading.open).toBe(false);
  });

  it("läuft Handler zuletzt registriert zuerst", () => {
    const ran: string[] = [];
    register(() => {
      ran.push("erst");
      return true;
    });
    register(() => {
      ran.push("zweit");
      return false;
    });
    expect(handleAndroidBack()).toBe(true);
    // „zweit" läuft zuerst, verbraucht den Tritt nicht; „erst" greift.
    expect(ran).toEqual(["zweit", "erst"]);
  });

  it("geht pro Zurück-Tritt genau eine Stufe", () => {
    ui.compactEditorOpen = true;
    reading.open = true;
    handleAndroidBack(); // 1: Lesefläche
    expect(reading.open).toBe(false);
    expect(ui.compactEditorOpen).toBe(true);
    handleAndroidBack(); // 2: Kompakt-Editor
    expect(ui.compactEditorOpen).toBe(false);
    expect(handleAndroidBack()).toBe(false); // 3: Beenden
  });

  it("stellt die Kette als window.__androidBackPressed bereit", () => {
    registerAndroidBackHandler();
    const win = window as unknown as {
      __androidBackPressed?: () => boolean;
    };
    expect(win.__androidBackPressed).toBe(handleAndroidBack);
    expect(win.__androidBackPressed?.()).toBe(false);
    delete win.__androidBackPressed;
  });
});