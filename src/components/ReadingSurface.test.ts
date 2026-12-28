/**
 * Leseflächen (Task 8.7, OpenSpec bible-reader §7): Placement-Matrix
 * (Automatisch/Seitenleiste/Popup × compact/medium/expanded), Schließen
 * über Steuerelement/Escape/Outside-Tap mit Fokus-Rückgabe, Notiz-
 * Referenz-Position („1 von 2 Bibelstellen“) und Chips, Kapitel-
 * Navigation mit Grenzen, „Vers-Text als Zitat einfügen“, Import-
 * Aufforderung ohne NWT sowie Resize (nur Placement, kein Verlust).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import ReadingSurface from "./ReadingSurface.svelte";
import { ui, setActiveArea, setActiveCategory, setSearchQuery } from "../lib/state.svelte";
import { watchLayout } from "../lib/layout.svelte";
import { initSettings, resetSettings, setSetting } from "../lib/settings.svelte";
import { appStatus, resetAppStatus } from "../lib/status.svelte";
import {
  closeReader,
  openReference,
  reading,
  type NoteRefEntry,
} from "../lib/reading.svelte";
import { insertBibleReference } from "../lib/noteEditor.svelte";
import { bibleVerseText, readingStateSet } from "../lib/api";

vi.mock("../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/api")>();
  return {
    ...actual,
    bibleVerseText: vi.fn(async () => "Synthetischer Versentext."),
    readingStateSet: vi.fn(async () => {}),
  };
});

vi.mock("../lib/noteEditor.svelte", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/noteEditor.svelte")>();
  return {
    ...actual,
    insertBibleReference: vi.fn(async () => ({
      ok: true,
      quoteIncluded: false,
      missingNwt: false,
    })),
  };
});

const verseTextMock = vi.mocked(bibleVerseText);
const posSetMock = vi.mocked(readingStateSet);
const insertMock = vi.mocked(insertBibleReference);

/** Setzt die Viewport-Breite und stößt ein Resize-Anlassung aus. */
function setViewport(width: number): void {
  Object.defineProperty(window, "innerWidth", {
    value: width,
    configurable: true,
    writable: true,
  });
  window.dispatchEvent(new Event("resize"));
  // Ohne gemountetes AppShell lauscht kein Resize-Listener: die
  // Neuberechnung hier erzwingen (idempotent).
  watchLayout();
}

/** Zwei Notiz-Referenzen für den Chip-Test (Psalm 37:10 / Psalm 119:105). */
const TWO_REFS: NoteRefEntry[] = [
  { book: 19, body: { chapter: 37, chapterEnd: 37, verseSegments: [[10, 10]] } },
  { book: 19, body: { chapter: 119, chapterEnd: 119, verseSegments: [[105, 105]] } },
];

/** Öffnet Psalm 37:10 aus der Notiz und wartet auf die Fläche. */
async function openPsalm37(): Promise<void> {
  openReference(
    { book: 19, chapter: 37, from: 10, to: 10 },
    { source: "note", noteRefs: TWO_REFS, noteRefIndex: 0 },
  );
  // Svelte 5 flutet DOM-Updates in einem Microtask.
  await screen.findByTestId("reader-surface");
}

function surfaceKind(): string | null {
  const el = screen.queryByTestId("reader-surface");
  return el?.getAttribute("data-surface") ?? null;
}

beforeEach(async () => {
  setActiveArea("notizen");
  setActiveCategory(null);
  setSearchQuery("");
  resetSettings();
  resetAppStatus();
  appStatus.hasBible = true;
  localStorage.clear();
  await initSettings();
  closeReader();
  reading.reference = null;
  reading.body = null;
  reading.noteRefs = [];
  reading.noteRefIndex = -1;
  reading.source = "note";
  setViewport(1440);
  verseTextMock.mockResolvedValue("Synthetischer Versentext.");
  posSetMock.mockResolvedValue(undefined);
  insertMock.mockResolvedValue({ ok: true, quoteIncluded: false, missingNwt: false });
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  setViewport(1440);
});

describe("Placement-Matrix (readerOpenIn × Layout)", () => {
  it("Automatisch im erweiterten Layout → Seitenleiste im Layout", async () => {
    render(ReadingSurface);
    await openPsalm37();
    expect(screen.getByTestId("reader-surface").getAttribute("data-surface")).toBe("sidebar");
    expect(screen.getByTestId("reader-surface").getAttribute("data-side")).toBe("right");
  });

  it("Automatisch im Einzelpane → Popup als Bottom-Sheet", async () => {
    setViewport(390);
    render(ReadingSurface);
    await openPsalm37();
    expect(surfaceKind()).toBe("popup");
    expect(screen.getByTestId("reader-scrim")).toBeTruthy();
  });

  it("Automatisch im mittleren Layout → Popup", async () => {
    setViewport(768);
    render(ReadingSurface);
    await openPsalm37();
    expect(surfaceKind()).toBe("popup");
  });

  it("Seitenleiste erzwingen im Einzelpane → Side-Sheet-Overlay", async () => {
    setSetting("readerOpenIn", "sidebar");
    setViewport(390);
    render(ReadingSurface);
    await openPsalm37();
    expect(surfaceKind()).toBe("sidesheet");
    expect(screen.getByTestId("reader-scrim")).toBeTruthy();
  });

  it("Seitenleiste erzwingen im erweiterten Layout → Seitenleiste", async () => {
    setSetting("readerOpenIn", "sidebar");
    render(ReadingSurface);
    await openPsalm37();
    expect(surfaceKind()).toBe("sidebar");
  });

  it("Popup erzwingen bleibt auf dem Desktop eine schwebende Karte ohne Scrim", async () => {
    setSetting("readerOpenIn", "popup");
    render(ReadingSurface);
    await openPsalm37();
    expect(surfaceKind()).toBe("popup");
    expect(screen.queryByTestId("reader-scrim")).toBeNull();
  });

  it("die Seitenleiste nimmt die konfigurierte Seite ein", async () => {
    setSetting("readerSidebarSide", "left");
    render(ReadingSurface);
    await openPsalm37();
    expect(screen.getByTestId("reader-surface").getAttribute("data-side")).toBe("left");
  });

  it("geschlossen rendert keine Fläche", async () => {
    render(ReadingSurface);
    expect(screen.queryByTestId("reader-surface")).toBeNull();
  });
});

describe("Resize berechnet nur das Placement neu", () => {
  it("Layout-Wechsel bei offener Fläche verliert weder Zustand noch Referenz", async () => {
    render(ReadingSurface);
    await openPsalm37();
    expect(surfaceKind()).toBe("sidebar");
    setViewport(390);
    await vi.waitFor(() => {
      expect(surfaceKind()).toBe("popup");
    });
    expect(reading.open).toBe(true);
    expect(reading.reference).toMatchObject({ book: 19, chapter: 37, from: 10, to: 10 });
  });
});

describe("Schließen und Fokus-Rückgabe", () => {
  it("die Schließen-Kontrolle schließt die Fläche", async () => {
    render(ReadingSurface);
    await openPsalm37();
    fireEvent.click(screen.getByTestId("reader-close"));
    expect(reading.open).toBe(false);
    await vi.waitFor(() => {
      expect(screen.queryByTestId("reader-surface")).toBeNull();
    });
  });

  it("Escape schließt die Fläche", async () => {
    render(ReadingSurface);
    await openPsalm37();
    fireEvent.keyDown(window, { key: "Escape" });
    expect(reading.open).toBe(false);
  });

  it("ein Tap außerhalb (Scrim) schließt das Overlay", async () => {
    setSetting("readerOpenIn", "sidebar");
    setViewport(390);
    render(ReadingSurface);
    await openPsalm37();
    fireEvent.click(screen.getByTestId("reader-scrim"));
    expect(reading.open).toBe(false);
  });

  it("der Fokus kehrt zum Auslöser zurück", async () => {
    const trigger = document.createElement("button");
    document.body.appendChild(trigger);
    trigger.focus();
    expect(document.activeElement).toBe(trigger);
    render(ReadingSurface);
    await openPsalm37();
    await screen.findByTestId("reader-surface");
    closeReader();
    await vi.waitFor(() => {
      expect(document.activeElement).toBe(trigger);
    });
    trigger.remove();
  });
});

describe("Inhalt der Lesefläche", () => {
  it("zeigt Referenz, Vers-Text und Kapitel-Kontext", async () => {
    render(ReadingSurface);
    await openPsalm37();
    await vi.waitFor(() => {
      expect(screen.getByTestId("reader-verse").textContent).toContain(
        "Synthetischer Versentext.",
      );
    });
    expect(screen.getByTestId("reader-ref").textContent).toBe("Ps 37:10");
    expect(screen.getByTestId("reader-surface").textContent).toContain("NWT");
  });

  it("der Kicker unterscheidet Notiz- und Bibel-Bereich-Quelle", async () => {
    render(ReadingSurface);
    openReference(
      { book: 19, chapter: 37, from: 10, to: 10 },
      { source: "area" },
    );
    await vi.waitFor(() => {
      expect(screen.getByTestId("reader-surface").textContent).toContain(
        "Aus dem Bibel-Bereich geöffnet",
      );
    });
  });

  it("die Position in der Notiz-Referenzliste erscheint („1 von 2“)", async () => {
    render(ReadingSurface);
    await openPsalm37();
    expect(screen.getByTestId("reader-pos").textContent).toBe("1 von 2 Bibelstellen");
  });

  it("ein Chip wechselt die aktive Referenz innerhalb der Notiz", async () => {
    render(ReadingSurface);
    await openPsalm37();
    await fireEvent.click(await screen.findByTestId("note-ref-chip-1"));
    expect(reading.reference).toMatchObject({ book: 19, chapter: 119, from: 105, to: 105 });
    expect(screen.getByTestId("reader-pos").textContent).toBe("2 von 2 Bibelstellen");
  });
});

describe("Kapitel-Navigation", () => {
  it("vor/zurück ist an den Buch-Grenzen deaktiviert (Psalm 1 und 150)", async () => {
    render(ReadingSurface);
    openReference(
      { book: 19, chapter: 1, from: 1, to: 1 },
      { source: "area" },
    );
    expect((await screen.findByTestId("reader-prev")).hasAttribute("disabled")).toBe(true);
    expect(screen.getByTestId("reader-next").hasAttribute("disabled")).toBe(false);
    closeReader();
    openReference(
      { book: 19, chapter: 150, from: 1, to: 1 },
      { source: "area" },
    );
    await vi.waitFor(() => {
      expect(screen.getByTestId("reader-next").hasAttribute("disabled")).toBe(true);
    });
  });

  it("nächstes Kapitel wechselt die Referenz und persistiert die Position", async () => {
    render(ReadingSurface);
    await openPsalm37();
    await fireEvent.click(await screen.findByTestId("reader-next"));
    expect(reading.reference).toMatchObject({ book: 19, chapter: 38 });
    expect(posSetMock).toHaveBeenCalledWith(19, 38, 1);
  });
});

describe("„Vers-Text als Zitat einfügen“", () => {
  it("fügt den Vers-Text als Zitat über die Einfüge-Brücke ein", async () => {
    render(ReadingSurface);
    await openPsalm37();
    await fireEvent.click(await screen.findByTestId("reader-insert-quote"));
    await vi.waitFor(() => {
      expect(insertMock).toHaveBeenCalledWith(
        {
          book: 19,
          body: { chapter: 37, chapterEnd: 37, verseSegments: [[10, 10]] },
        },
        { quoteOverride: true },
      );
    });
    expect((await screen.findByTestId("reader-quote-feedback")).textContent).toContain(
      "Zitat in Notiz eingefügt.",
    );
  });
});

describe("Ohne NWT", () => {
  it("zeigt die Import-Aufforderung und führt dorthin", async () => {
    appStatus.hasBible = false;
    verseTextMock.mockResolvedValue(null);
    render(ReadingSurface);
    await openPsalm37();
    expect(await screen.findByTestId("reader-import-prompt")).toBeTruthy();
    await fireEvent.click(screen.getByTestId("reader-import-btn"));
    expect(ui.activeArea).toBe("import");
    expect(reading.open).toBe(false);
  });
});