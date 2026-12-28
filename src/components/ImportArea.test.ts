/**
 * Import-Bereich (Task-Gruppe 10, OpenSpec content-import): NWT-Import mit
 * Vorschau (Metadaten, Umfang, Ersetzungswarnung, „unbekannt“ bei fehlenden
 * Metadaten), Kompakt-Bestätigung bei deaktivierter Vorschau-Einstellung,
 * transaktionaler Commit (Erfolg/Fehler), MWB-Auswahl mit Kontrollfeldern
 * und editierbaren Titeln sowie der Paste-Fallback (leerer Inhalt legt keine
 * Notiz an, Absatzumbrüche bleiben erhalten, neue Notiz startet ohne
 * Kategorie, `sourceKind: paste`).
 *
 * Alle Inhalte sind synthetisch (Content-Regel: keine echten Publications-
 * Texte im Test); Datei-Dialog und Import-Befehle sind gemockt. Die
 * Pseudo-Pfade in den Tests tragen bewusst KEINE Publikations-Endung —
 * die Content-Prüfung (scripts/check-content.mjs) verbietet solche
 * Verweise im Code; der Dialog-Mock liefert die Pfade ohnehin 1:1 zurück.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import ImportArea from "./ImportArea.svelte";
import { open } from "@tauri-apps/plugin-dialog";
import { backend, notes, refreshNotes, refreshTags } from "../lib/state.svelte";
import { resetSettings, setBool } from "../lib/settings.svelte";
import { resetAppStatus } from "../lib/status.svelte";
import { importFlow, resetImportFlow } from "../lib/importFlow.svelte";
import {
  genericImportCommit,
  genericImportPreview,
  mwbImportCommit,
  mwbImportPreview,
  nwtImportCommit,
  nwtImportPreview,
  type GenericPreview,
  type MwbPreview,
  type NwtPreview,
} from "../lib/api";

// Dateidialog und Import-Befehle simulieren (synthetische Daten).
vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => null),
}));
vi.mock("../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/api")>();
  return {
    ...actual,
    nwtImportPreview: vi.fn(),
    nwtImportCommit: vi.fn(),
    mwbImportPreview: vi.fn(),
    mwbImportCommit: vi.fn(),
    genericImportPreview: vi.fn(),
    genericImportCommit: vi.fn(),
  };
});

const mockedOpen = vi.mocked(open);
const nwtPreviewMock = vi.mocked(nwtImportPreview);
const nwtCommitMock = vi.mocked(nwtImportCommit);
const mwbPreviewMock = vi.mocked(mwbImportPreview);
const mwbCommitMock = vi.mocked(mwbImportCommit);
const genericPreviewMock = vi.mocked(genericImportPreview);
const genericCommitMock = vi.mocked(genericImportCommit);

/** Synthetische NWT-Vorschau (keine echten Publications-Metadaten). */
const NWT_PREVIEW: NwtPreview = {
  previewId: "prev-nwt-test",
  title: "Synthetische Test-Ausgabe",
  language: "Deutsch",
  year: "2026",
  bookCount: 66,
  chapterCount: 1189,
  verseCount: 31078,
  existingBible: false,
  existingImportedAt: null,
};

/** Synthetische MWB-Vorschau mit drei Wochen. */
const MWB_PREVIEW: MwbPreview = {
  previewId: "prev-mwb-test",
  weekCount: 3,
  weeks: [
    { weekId: 1, title: "Erster Beitrag (synthetisch)", exists: false },
    { weekId: 2, title: "Zweiter Beitrag (synthetisch)", exists: false },
    { weekId: 3, title: "Dritter Beitrag (synthetisch)", exists: false },
  ],
};

/** Synthetische MWB-Vorschau, deren Woche 2 schon importiert ist
 * (Issue #13). */
const MWB_PREVIEW_WITH_EXISTING: MwbPreview = {
  previewId: "prev-mwb-test",
  weekCount: 3,
  weeks: [
    { weekId: 1, title: "Erster Beitrag (synthetisch)", exists: false },
    { weekId: 2, title: "Zweiter Beitrag (synthetisch)", exists: true },
    { weekId: 3, title: "Dritter Beitrag (synthetisch)", exists: false },
  ],
};

/** Synthetische generische Vorschau mit zwei Dokumenten. */
const GENERIC_PREVIEW: GenericPreview = {
  previewId: "prev-generic-test",
  docCount: 2,
  docs: [
    { docId: 1, title: "Einleitung (synthetisch)" },
    { docId: 2, title: "Hauptteil (synthetisch)" },
  ],
};

/** Simuliert, dass die Datei-Auswahl den Pfad liefert. */
function chooseFile(path: string): void {
  mockedOpen.mockResolvedValue(path);
}

/** Mountet den Import-Bereich. */
async function mountArea(): Promise<void> {
  render(ImportArea);
  await screen.findByTestId("import-area");
}

/** Text in ein Eingabefeld schreiben und das Input-Ereignis auslösen. */
async function typeInto(el: HTMLInputElement | HTMLTextAreaElement, value: string): Promise<void> {
  el.value = value;
  await fireEvent.input(el);
}

beforeEach(async () => {
  resetSettings();
  localStorage.clear();
  resetImportFlow();
  resetAppStatus();
  await backend.resetAll();
  // Notizliste an den leeren Stand angleichen (resetAll leert nur den Speicher).
  await refreshNotes();
  // Zwischenablage-Mock der vorherigen Tests zurücknehmen.
  Object.defineProperty(navigator, "clipboard", {
    configurable: true,
    value: undefined,
  });
  mockedOpen.mockReset();
  mockedOpen.mockResolvedValue(null);
  nwtPreviewMock.mockReset();
  nwtCommitMock.mockReset();
  mwbPreviewMock.mockReset();
  mwbCommitMock.mockReset();
  genericPreviewMock.mockReset();
  genericCommitMock.mockReset();
});

afterEach(() => {
  cleanup();
  resetImportFlow();
  vi.restoreAllMocks();
});

describe("NWT-Import (10.1/10.3)", () => {
  it("Datei wählen öffnet den Dateidialog und zeigt die validierte Vorschau", async () => {
    chooseFile("/tmp/synthetisch");
    nwtPreviewMock.mockResolvedValue(NWT_PREVIEW);
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    expect(mockedOpen).toHaveBeenCalledWith(
      expect.objectContaining({
        filters: [{ name: "EPUB-Datei", extensions: ["epub"] }],
      }),
    );
    expect(nwtPreviewMock).toHaveBeenCalledWith("/tmp/synthetisch");

    const dialog = await screen.findByTestId("nwt-dialog");
    expect(dialog).toBeTruthy();
    expect(screen.getByTestId("nwt-meta-title").textContent).toBe(
      "Synthetische Test-Ausgabe",
    );
    expect(screen.getByTestId("nwt-meta-language").textContent).toBe("Deutsch");
    expect(screen.getByTestId("nwt-meta-year").textContent).toBe("2026");
    // Umfangszeile: „66 Bücher · 1.189 Kapitel · 31.078 Verse“.
    expect(screen.getByTestId("nwt-scope").textContent).toBe(
      "66 Bücher · 1.189 Kapitel · 31.078 Verse",
    );
    // Ohne vorhandene Bibel: keine Ersetzungswarnung.
    expect(screen.queryByTestId("nwt-replace-warning")).toBeNull();
    // Bis zur Bestätigung wird nichts geschrieben.
    expect(nwtCommitMock).not.toHaveBeenCalled();
  });

  it("fehlende Metadaten erscheinen als „unbekannt“", async () => {
    chooseFile("/tmp/synthetisch");
    nwtPreviewMock.mockResolvedValue({
      ...NWT_PREVIEW,
      title: null,
      language: null,
      year: null,
    });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    await screen.findByTestId("nwt-dialog");
    expect(screen.getAllByText("unbekannt")).toHaveLength(3);
  });

  it("vorhandene Bibel-Datenbank löst die Ersetzungswarnung aus", async () => {
    chooseFile("/tmp/synthetisch");
    nwtPreviewMock.mockResolvedValue({
      ...NWT_PREVIEW,
      existingBible: true,
      existingImportedAt: "2026-01-02T10:00:00.000Z",
    });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    const warning = await screen.findByTestId("nwt-replace-warning");
    expect(warning.textContent).toContain("ersetzt");
    // Erst nach Bestätigung wird ersetzt.
    expect(nwtCommitMock).not.toHaveBeenCalled();
  });

  it("Abbrechen schließt den Dialog, ohne zu schreiben", async () => {
    chooseFile("/tmp/synthetisch");
    nwtPreviewMock.mockResolvedValue(NWT_PREVIEW);
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    await screen.findByTestId("nwt-dialog");
    await fireEvent.click(screen.getByTestId("nwt-cancel"));

    expect(screen.queryByTestId("nwt-dialog")).toBeNull();
    expect(nwtCommitMock).not.toHaveBeenCalled();
    expect(importFlow.nwtPreview).toBeNull();
  });

  it("ungültige Datei zeigt den Fehler im Bereich, ohne Dialog und Schreibvorgang", async () => {
    chooseFile("/tmp/kaputt");
    nwtPreviewMock.mockRejectedValue(
      new Error("Die Datei erfüllt nicht die Erwartungen einer NWT-EPUB."),
    );
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    const banner = await screen.findByTestId("import-error");
    expect(banner.textContent).toContain(
      "Die Datei erfüllt nicht die Erwartungen einer NWT-EPUB.",
    );
    expect(screen.queryByTestId("nwt-dialog")).toBeNull();
    expect(nwtCommitMock).not.toHaveBeenCalled();
  });

  it("„Importieren“ committet transaktional und meldet den Erfolg", async () => {
    chooseFile("/tmp/synthetisch");
    nwtPreviewMock.mockResolvedValue(NWT_PREVIEW);
    nwtCommitMock.mockResolvedValue({
      previewId: "prev-nwt-test",
      verseCount: 31078,
    });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    await screen.findByTestId("nwt-dialog");
    await fireEvent.click(screen.getByTestId("nwt-import-confirm"));

    expect(nwtCommitMock).toHaveBeenCalledWith("prev-nwt-test");
    await vi.waitFor(() =>
      expect(screen.queryByTestId("nwt-dialog")).toBeNull(),
    );
    const success = screen.getByTestId("import-success");
    expect(success.textContent).toContain("31.078 Verse");
  });

  it("gescheiterter Commit hält den Dialog offen und zeigt den Fehler", async () => {
    chooseFile("/tmp/synthetisch");
    nwtPreviewMock.mockResolvedValue(NWT_PREVIEW);
    nwtCommitMock.mockRejectedValue(new Error("Der Commit ist fehlgeschlagen."));
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    await screen.findByTestId("nwt-dialog");
    await fireEvent.click(screen.getByTestId("nwt-import-confirm"));

    const error = await screen.findByTestId("dialog-error");
    expect(error.textContent).toContain("Der Commit ist fehlgeschlagen.");
    // Rollback-Verhalten: Dialog bleibt für erneuten Versuch offen.
    expect(screen.getByTestId("nwt-dialog")).toBeTruthy();
  });

  it("mit deaktivierter Vorschau folgt die Kompakt-Bestätigung", async () => {
    setBool("importPreview", false);
    chooseFile("/tmp/synthetisch");
    nwtPreviewMock.mockResolvedValue(NWT_PREVIEW);
    nwtCommitMock.mockResolvedValue({
      previewId: "prev-nwt-test",
      verseCount: 31078,
    });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-nwt-btn"));
    const dialog = await screen.findByTestId("nwt-dialog");
    expect(dialog).toBeTruthy();
    // Kompakt: Dateityp + Umfang, keine Metadaten-Liste.
    expect(screen.getByTestId("nwt-compact-summary").textContent).toBe(
      "NWT-EPUB · 66 Bücher · 1.189 Kapitel · 31.078 Verse",
    );
    expect(screen.queryByTestId("nwt-meta")).toBeNull();
    // Bestätigung bleibt ausdrücklich erforderlich.
    await fireEvent.click(screen.getByTestId("nwt-import-confirm"));
    expect(nwtCommitMock).toHaveBeenCalledWith("prev-nwt-test");
  });
});

describe("MWB-Import (10.4)", () => {
  it("zeigt alle Wochen vorausgewählt und legt nur ausgewählte Notizen an", async () => {
    chooseFile("/tmp/arbeitsheft");
    mwbPreviewMock.mockResolvedValue(MWB_PREVIEW);
    mwbCommitMock.mockResolvedValue({ noteCount: 2 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    const dialog = await screen.findByTestId("mwb-dialog");
    expect(dialog).toBeTruthy();
    expect(screen.getByTestId("mwb-selected-count").textContent).toBe(
      "3 von 3 Wochen ausgewählt",
    );

    // Woche 2 abwählen; Titel von Woche 1 editieren.
    const check2 = screen.getByTestId("mwb-week-check-2") as HTMLInputElement;
    expect(check2.checked).toBe(true);
    await fireEvent.click(check2);
    const title1 = screen.getByTestId("mwb-week-title-1") as HTMLInputElement;
    await typeInto(title1, "Mein Wochen-Titel");
    expect(screen.getByTestId("mwb-selected-count").textContent).toBe(
      "2 von 3 Wochen ausgewählt",
    );
    expect(mwbCommitMock).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByTestId("mwb-import-confirm"));
    expect(mwbCommitMock).toHaveBeenCalledWith("prev-mwb-test", [
      { weekId: 1, title: "Mein Wochen-Titel" },
      { weekId: 3, title: "Dritter Beitrag (synthetisch)" },
    ]);
    await vi.waitFor(() =>
      expect(screen.queryByTestId("mwb-dialog")).toBeNull(),
    );
    expect(screen.getByTestId("import-success").textContent).toContain(
      "2 Arbeitsheft-Notizen importiert.",
    );
  });

  it("„Alle abwählen“ wählt nichts, Einzelauswahl hält den Zähler synchron (6.1)", async () => {
    chooseFile("/tmp/arbeitsheft");
    mwbPreviewMock.mockResolvedValue(MWB_PREVIEW);
    mwbCommitMock.mockResolvedValue({ noteCount: 1 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    await screen.findByTestId("mwb-dialog");
    const toggle = await screen.findByTestId("mwb-toggle-all");
    // Alle vorausgewählt → Knopf bietet „Alle abwählen“ an.
    expect(toggle.textContent?.trim()).toBe("Alle abwählen");

    await fireEvent.click(toggle);
    expect(screen.getByTestId("mwb-selected-count").textContent).toBe(
      "0 von 3 Wochen ausgewählt",
    );
    expect(
      (screen.getByTestId("mwb-week-check-1") as HTMLInputElement).checked,
    ).toBe(false);
    expect(screen.getByTestId("mwb-toggle-all").textContent?.trim()).toBe(
      "Alle auswählen",
    );

    // Genau eine Woche wieder anwählen → Zähler „1 von Y“.
    await fireEvent.click(
      screen.getByTestId("mwb-week-check-2") as HTMLInputElement,
    );
    expect(screen.getByTestId("mwb-selected-count").textContent).toBe(
      "1 von 3 Wochen ausgewählt",
    );

    await fireEvent.click(screen.getByTestId("mwb-import-confirm"));
    expect(mwbCommitMock).toHaveBeenCalledWith("prev-mwb-test", [
      { weekId: 2, title: "Zweiter Beitrag (synthetisch)" },
    ]);
  });

  it("leerer editierter Titel fällt auf den erkannten Wochen-Titel zurück", async () => {
    chooseFile("/tmp/arbeitsheft");
    mwbPreviewMock.mockResolvedValue(MWB_PREVIEW);
    mwbCommitMock.mockResolvedValue({ noteCount: 1 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    await screen.findByTestId("mwb-dialog");

    // Woche 1 und 3 abwählen, Titel von Woche 1 löschen (nur Leerzeichen).
    await fireEvent.click(screen.getByTestId("mwb-week-check-2") as HTMLInputElement);
    await fireEvent.click(screen.getByTestId("mwb-week-check-3") as HTMLInputElement);
    const title1 = screen.getByTestId("mwb-week-title-1") as HTMLInputElement;
    await typeInto(title1, "   ");

    await fireEvent.click(screen.getByTestId("mwb-import-confirm"));
    expect(mwbCommitMock).toHaveBeenCalledWith("prev-mwb-test", [
      { weekId: 1, title: "Erster Beitrag (synthetisch)" },
    ]);
  });

  it("ohne Auswahl bleibt „Importieren“ deaktiviert", async () => {
    chooseFile("/tmp/arbeitsheft");
    mwbPreviewMock.mockResolvedValue(MWB_PREVIEW);
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    await screen.findByTestId("mwb-dialog");
    for (const id of [1, 2, 3]) {
      await fireEvent.click(
        screen.getByTestId(`mwb-week-check-${id}`) as HTMLInputElement,
      );
    }
    const confirm = screen.getByTestId(
      "mwb-import-confirm",
    ) as HTMLButtonElement;
    expect(confirm.disabled).toBe(true);
    expect(mwbCommitMock).not.toHaveBeenCalled();
  });

  it("mit deaktivierter Vorschau folgt die Kompakt-Bestätigung", async () => {
    setBool("importPreview", false);
    chooseFile("/tmp/arbeitsheft");
    mwbPreviewMock.mockResolvedValue(MWB_PREVIEW);
    mwbCommitMock.mockResolvedValue({ noteCount: 3 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    await screen.findByTestId("mwb-dialog");
    expect(screen.getByTestId("mwb-compact-summary").textContent).toBe(
      "Arbeitsheft-EPUB · 3 Wochen",
    );
    expect(screen.queryByTestId("mwb-week-list")).toBeNull();

    await fireEvent.click(screen.getByTestId("mwb-import-confirm"));
    expect(mwbCommitMock).toHaveBeenCalledWith("prev-mwb-test", [
      { weekId: 1, title: "Erster Beitrag (synthetisch)" },
      { weekId: 2, title: "Zweiter Beitrag (synthetisch)" },
      { weekId: 3, title: "Dritter Beitrag (synthetisch)" },
    ]);
  });

  it("bereits importierte Wochen: Hinweis, abgewählt und deaktiviert (13)", async () => {
    chooseFile("/tmp/arbeitsheft");
    mwbPreviewMock.mockResolvedValue(MWB_PREVIEW_WITH_EXISTING);
    mwbCommitMock.mockResolvedValue({ noteCount: 3 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    await screen.findByTestId("mwb-dialog");

    // Woche 2 ist bereits importiert: abgewählt, deaktiviert und mit
    // Hinweis am jeweiligen Datum; die anderen Wochen ohne Hinweis.
    const check2 = screen.getByTestId("mwb-week-check-2") as HTMLInputElement;
    expect(check2.checked).toBe(false);
    expect(check2.disabled).toBe(true);
    expect(screen.getByTestId("mwb-week-existing-2").textContent).toContain(
      "Bereits importiert",
    );
    expect(screen.queryByTestId("mwb-week-existing-1")).toBeNull();
    expect(screen.queryByTestId("mwb-week-existing-3")).toBeNull();
    expect(screen.getByTestId("mwb-existing-hint").textContent).toContain(
      "1 Woche ist bereits importiert",
    );

    // Zähler ignoriert die vorhandene Woche; „Alle abwählen“ lässt sie
    // abgewählt, „Alle auswählen“ wählt nur die beiden anderen.
    expect(screen.getByTestId("mwb-selected-count").textContent).toBe(
      "2 von 3 Wochen ausgewählt",
    );
    const toggle = screen.getByTestId("mwb-toggle-all");
    await fireEvent.click(toggle);
    expect(screen.getByTestId("mwb-selected-count").textContent).toBe(
      "0 von 3 Wochen ausgewählt",
    );
    expect(check2.checked).toBe(false);
    await fireEvent.click(toggle);
    expect(screen.getByTestId("mwb-selected-count").textContent).toBe(
      "2 von 3 Wochen ausgewählt",
    );
    expect(check2.checked).toBe(false);

    // Titel-Editierung hebt die Markierung auf: Woche 2 wird wieder
    // anwählbar und landet mit dem neuen Titel im Commit.
    const title2 = screen.getByTestId("mwb-week-title-2") as HTMLInputElement;
    await typeInto(title2, "Zweiter Beitrag (überarbeitet)");
    expect(check2.disabled).toBe(false);
    await fireEvent.click(check2);
    expect(check2.checked).toBe(true);

    await fireEvent.click(screen.getByTestId("mwb-import-confirm"));
    expect(mwbCommitMock).toHaveBeenCalledWith("prev-mwb-test", [
      { weekId: 1, title: "Erster Beitrag (synthetisch)" },
      { weekId: 2, title: "Zweiter Beitrag (überarbeitet)" },
      { weekId: 3, title: "Dritter Beitrag (synthetisch)" },
    ]);
  });

  it("Kompakt-Bestätigung zählt bereits importierte Wochen ab (13)", async () => {
    setBool("importPreview", false);
    chooseFile("/tmp/arbeitsheft");
    mwbPreviewMock.mockResolvedValue(MWB_PREVIEW_WITH_EXISTING);
    mwbCommitMock.mockResolvedValue({ noteCount: 2 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    await screen.findByTestId("mwb-dialog");
    expect(screen.getByTestId("mwb-compact-summary").textContent).toBe(
      "Arbeitsheft-EPUB · 2 Wochen",
    );
    expect(screen.getByTestId("mwb-existing-hint").textContent).toContain(
      "1 Woche ist bereits importiert",
    );

    await fireEvent.click(screen.getByTestId("mwb-import-confirm"));
    expect(mwbCommitMock).toHaveBeenCalledWith("prev-mwb-test", [
      { weekId: 1, title: "Erster Beitrag (synthetisch)" },
      { weekId: 3, title: "Dritter Beitrag (synthetisch)" },
    ]);
  });

  it("ungültige Datei zeigt den Fehler ohne Dialog", async () => {
    chooseFile("/tmp/kaputt");
    mwbPreviewMock.mockRejectedValue(
      new Error("In der Datei wurden keine Wochen erkannt."),
    );
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-mwb-btn"));
    const banner = await screen.findByTestId("import-error");
    expect(banner.textContent).toContain("keine Wochen erkannt");
    expect(screen.queryByTestId("mwb-dialog")).toBeNull();
    expect(mwbCommitMock).not.toHaveBeenCalled();
  });
});

describe("Generischer EPUB-Import (6.2/6.3)", () => {
  it("zeigt alle Dokumente vorausgewählt und editiert Titel", async () => {
    chooseFile("/tmp/eigene-epub");
    genericPreviewMock.mockResolvedValue(GENERIC_PREVIEW);
    genericCommitMock.mockResolvedValue({ noteCount: 1 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-generic-btn"));
    const dialog = await screen.findByTestId("generic-dialog");
    expect(dialog).toBeTruthy();
    expect(screen.getByTestId("generic-selected-count").textContent).toBe(
      "2 von 2 Dokumente ausgewählt",
    );

    // Dokument 2 abwählen; Titel von Dokument 1 editieren.
    const check2 = screen.getByTestId("generic-doc-check-2") as HTMLInputElement;
    expect(check2.checked).toBe(true);
    await fireEvent.click(check2);
    const title1 = screen.getByTestId("generic-doc-title-1") as HTMLInputElement;
    await typeInto(title1, "Mein Kapitel");
    expect(screen.getByTestId("generic-selected-count").textContent).toBe(
      "1 von 2 Dokumente ausgewählt",
    );
    expect(genericCommitMock).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByTestId("generic-import-confirm"));
    expect(genericCommitMock).toHaveBeenCalledWith("prev-generic-test", [
      { docId: 1, title: "Mein Kapitel" },
    ], []);
    await vi.waitFor(() =>
      expect(screen.queryByTestId("generic-dialog")).toBeNull(),
    );
    expect(screen.getByTestId("import-success").textContent).toContain(
      "1 Notiz importiert.",
    );
  });

  it("wählt eine Kategorie und die Notizen tragen sie (6.3)", async () => {
    // Kategorie über das In-Memory-Backend anlegen und in den State laden.
    const tag = await backend.createTag("Bibliothek");
    await refreshTags();

    chooseFile("/tmp/eigene-epub");
    genericPreviewMock.mockResolvedValue(GENERIC_PREVIEW);
    genericCommitMock.mockResolvedValue({ noteCount: 2 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-generic-btn"));
    await screen.findByTestId("generic-dialog");

    // Kategorie-Knopf wählen; er wird als aktiv markiert.
    const tagBtn = screen.getByTestId(`generic-tag-${tag.id}`);
    expect(tagBtn.getAttribute("aria-pressed")).toBe("false");
    await fireEvent.click(tagBtn);
    expect(tagBtn.getAttribute("aria-pressed")).toBe("true");
    expect(genericCommitMock).not.toHaveBeenCalled();

    // Erneuter Klick hebt die Auswahl wieder auf.
    await fireEvent.click(tagBtn);
    expect(tagBtn.getAttribute("aria-pressed")).toBe("false");
    await fireEvent.click(tagBtn);

    await fireEvent.click(screen.getByTestId("generic-import-confirm"));
    // Beide Dokumente (alle vorausgewählt) mit der gewählten Kategorie-ID.
    expect(genericCommitMock).toHaveBeenCalledWith("prev-generic-test", [
      { docId: 1, title: "Einleitung (synthetisch)" },
      { docId: 2, title: "Hauptteil (synthetisch)" },
    ], [tag.id]);
    await vi.waitFor(() =>
      expect(screen.queryByTestId("generic-dialog")).toBeNull(),
    );
    expect(screen.getByTestId("import-success").textContent).toContain(
      "2 Notizen importiert.",
    );
  });

  it("ohne Auswahl bleibt „Importieren“ deaktiviert", async () => {
    chooseFile("/tmp/eigene-epub");
    genericPreviewMock.mockResolvedValue(GENERIC_PREVIEW);
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-generic-btn"));
    await screen.findByTestId("generic-dialog");

    await fireEvent.click(
      screen.getByTestId("generic-doc-check-1") as HTMLInputElement,
    );
    await fireEvent.click(
      screen.getByTestId("generic-doc-check-2") as HTMLInputElement,
    );
    const confirm = screen.getByTestId(
      "generic-import-confirm",
    ) as HTMLButtonElement;
    expect(confirm.disabled).toBe(true);
    expect(genericCommitMock).not.toHaveBeenCalled();
  });

  it("leerer editierter Titel fällt auf den erkannten Dokument-Titel zurück", async () => {
    chooseFile("/tmp/eigene-epub");
    genericPreviewMock.mockResolvedValue(GENERIC_PREVIEW);
    genericCommitMock.mockResolvedValue({ noteCount: 1 });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-generic-btn"));
    await screen.findByTestId("generic-dialog");

    await fireEvent.click(
      screen.getByTestId("generic-doc-check-2") as HTMLInputElement,
    );
    const title1 = screen.getByTestId("generic-doc-title-1") as HTMLInputElement;
    await typeInto(title1, "   ");

    await fireEvent.click(screen.getByTestId("generic-import-confirm"));
    expect(genericCommitMock).toHaveBeenCalledWith("prev-generic-test", [
      { docId: 1, title: "Einleitung (synthetisch)" },
    ], []);
  });
});

describe("Text einfügen (10.7)", () => {
  it("ohne Text bleibt „Notiz anlegen“ deaktiviert — es entsteht keine Notiz", async () => {
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-paste-btn"));
    await screen.findByTestId("paste-dialog");
    const confirm = screen.getByTestId("paste-confirm") as HTMLButtonElement;
    expect(confirm.disabled).toBe(true);
    expect(notes).toHaveLength(0);
  });

  it("legt die Notiz ohne Kategorie und mit sourceKind „paste“ an", async () => {
    const createSpy = vi.spyOn(backend, "createNote");
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-paste-btn"));
    const dialog = await screen.findByTestId("paste-dialog");
    expect(dialog).toBeTruthy();

    const textarea = screen.getByTestId("paste-textarea") as HTMLTextAreaElement;
    await typeInto(textarea, "Gedanke zum Studienabend");
    expect(
      (screen.getByTestId("paste-confirm") as HTMLButtonElement).disabled,
    ).toBe(false);

    await fireEvent.click(screen.getByTestId("paste-confirm"));
    await vi.waitFor(() =>
      expect(screen.queryByTestId("paste-dialog")).toBeNull(),
    );

    expect(createSpy).toHaveBeenCalledTimes(1);
    const input = createSpy.mock.calls[0][0];
    expect(input.title).toBe("Gedanke zum Studienabend");
    expect(input.tagIds).toBeUndefined();
    expect(input.sourceKind).toBe("paste");

    // Die Notiz ist im Bereich sichtbar (bearbeitbare Notiz), ohne Kategorien.
    expect(notes).toHaveLength(1);
    expect(notes[0].title).toBe("Gedanke zum Studienabend");
    expect(notes[0].tags).toHaveLength(0);
    expect(screen.getByTestId("import-success").textContent).toContain(
      "angelegt",
    );
  });

  it("Absatzumbrüche bleiben als Absätze erhalten", async () => {
    const createSpy = vi.spyOn(backend, "createNote");
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-paste-btn"));
    await screen.findByTestId("paste-dialog");
    const textarea = screen.getByTestId("paste-textarea") as HTMLTextAreaElement;
    await typeInto(textarea, "Erster Absatz\nZweiter Absatz");
    await fireEvent.click(screen.getByTestId("paste-confirm"));
    await vi.waitFor(() =>
      expect(screen.queryByTestId("paste-dialog")).toBeNull(),
    );

    const input = createSpy.mock.calls[0][0];
    const content = (input.bodyJson as { content: unknown[] }).content;
    expect(content).toHaveLength(2);
    expect(input.bodyText).toBe("Erster Absatz\nZweiter Absatz");
  });

  it("Abbrechen wirft den Text weg, ohne eine Notiz anzulegen", async () => {
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-paste-btn"));
    await screen.findByTestId("paste-dialog");
    const textarea = screen.getByTestId("paste-textarea") as HTMLTextAreaElement;
    await typeInto(textarea, "Wird nicht gespeichert");
    await fireEvent.click(screen.getByTestId("paste-cancel"));

    expect(screen.queryByTestId("paste-dialog")).toBeNull();
    expect(notes).toHaveLength(0);
  });

  it("füllt das Feld aus der Zwischenablage vor, sofern erlaubt", async () => {
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: { readText: async () => "Text aus der Zwischenablage" },
    });
    await mountArea();

    await fireEvent.click(screen.getByTestId("import-paste-btn"));
    await screen.findByTestId("paste-dialog");
    const textarea = screen.getByTestId("paste-textarea") as HTMLTextAreaElement;
    await vi.waitFor(() =>
      expect(textarea.value).toBe("Text aus der Zwischenablage"),
    );
    // Vorbefüllter Text kann sofort gespeichert werden.
    expect(
      (screen.getByTestId("paste-confirm") as HTMLButtonElement).disabled,
    ).toBe(false);
  });

  it("ohne Zwischenablage-Zugriff bleibt das Feld leer und speicherbar erst mit Text", async () => {
    // jsdom von Haus aus ohne Clipboard: optionales Lesen darf nicht werfen.
    await mountArea();
    await fireEvent.click(screen.getByTestId("import-paste-btn"));
    await screen.findByTestId("paste-dialog");
    const textarea = screen.getByTestId("paste-textarea") as HTMLTextAreaElement;
    expect(textarea.value).toBe("");
    expect(
      (screen.getByTestId("paste-confirm") as HTMLButtonElement).disabled,
    ).toBe(true);
  });
});