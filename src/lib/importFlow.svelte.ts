/**
 * Import-Flüsse (Task-Gruppe 10, OpenSpec content-import): Dateiauswahl,
 * Vorschau bzw. Kompakt-Bestätigung und Commit laufen hier gebündelt, damit
 * Import-Bereich und Einstellungen dieselben Dialoge auslösen können.
 *
 * Ablauf (Spec):
 * - NWT/MWB: Datei wählen → Rust parst und validiert (Vorschau, ohne
 *   Schreibvorgänge) → bei aktivem „Vorschau vor jedem Import" zeigt der
 *   Dialog die Vorschau, sonst eine Kompakt-Bestätigung → „Importieren"
 *   committet transaktional. Abbrechen schreibt nichts.
 *
 * - Paste: Text aus Zwischenablage/Feld + Kategorie → eine bearbeitbare
 *   Notiz (`source_kind: paste`); leerer Inhalt legt keine Notiz an.
 *
 * Runes-Regeln: ein exportiertes `$state`-Objekt, dessen Eigenschaften
 * mutiert werden; das Objekt selbst wird nie neu zugewiesen.
 */
import { open } from "@tauri-apps/plugin-dialog";
import {
  mwbImportCommit,
  mwbImportPreview,
  nwtImportCommit,
  nwtImportPreview,
  type Category,
  type MwbPreview,
  type NwtPreview,
} from "./api";
import { settings } from "./settings.svelte";
import { refreshAppStatus } from "./status.svelte";
import { backend, refreshNotes } from "./state.svelte";
import { docJSONFromText } from "./richtext";

/** Offener Import-Dialog (null = keiner). */
export type ImportDialogKind =
  | "nwt-preview"
  | "nwt-confirm"
  | "mwb-preview"
  | "mwb-confirm"
  | "paste";

/** Eine Woche der MWB-Auswahl: anwählbar, Titel im Dialog editierbar. */
export interface MwbWeekRow {
  weekId: number;
  /** Editierbarer Notiztitel (Start: erkannter Wochen-Titel). */
  title: string;
  checked: boolean;
}

export const importFlow = $state({
  dialog: null as ImportDialogKind | null,
  /** Validierte NWT-Vorschau (null, solange keine Vorschau vorliegt). */
  nwtPreview: null as NwtPreview | null,
  /** Validierte MWB-Vorschau (Enthält u. a. die Preview-ID für den Commit). */
  mwbPreview: null as MwbPreview | null,
  /** Editierbare MWB-Wochenzeilen (alle vorausgewählt). */
  mwbWeeks: [] as MwbWeekRow[],
  /** Wahr, während ein Commit/Anlegen läuft (Dialog zeigt Fortschritt). */
  busy: false,
  /** Fehlermeldung (Datei ungültig, Commit fehlgeschlagen …). */
  error: null as string | null,
  /** Erfolgsmeldung nach abgeschlossenem Import. */
  success: null as string | null,
});

/** Deutsche Zahlformatierung („31.078“) für Vorschau- und Statuszeilen. */
export function formatCount(n: number): string {
  return new Intl.NumberFormat("de-DE").format(n);
}

/** Öffnet einen Import-Dialog (frischer Fehlerzustand). */
export function openImportDialog(kind: ImportDialogKind): void {
  importFlow.error = null;
  importFlow.dialog = kind;
}

/** Schließt den offenen Dialog; ein laufender Commit wird nicht unterbrochen. */
export function closeImportDialog(): void {
  if (importFlow.busy) return;
  importFlow.dialog = null;
  // Lokale Vorschau verwerfen: „Abbrechen“ darf keinen zustandsbehafteten
  // Rest hinterlassen (die zwischengelegten Rust-Daten laufen per TTL aus).
  importFlow.nwtPreview = null;
  importFlow.mwbPreview = null;
  importFlow.mwbWeeks = [];
}

/** Räumt Fehler-/Erfolgsbanner ab (nach Bereichswechsel oder Neustart). */
export function dismissImportMessages(): void {
  importFlow.error = null;
  importFlow.success = null;
}

/** Setzt den gesamten Fluss zurück (Tests; nach „Alle Daten löschen“). */
export function resetImportFlow(): void {
  importFlow.dialog = null;
  importFlow.nwtPreview = null;
  importFlow.mwbPreview = null;
  importFlow.mwbWeeks = [];
  importFlow.busy = false;
  importFlow.error = null;
  importFlow.success = null;
}

/** Tauri lehnt Befehle teils als reinen String ab (AppError) — beides lesen. */
function errorMessage(e: unknown): string {
  if (typeof e === "string" && e.trim()) return e;
  if (e instanceof Error && e.message.trim()) return e.message;
  return "Unbekannter Fehler beim Import.";
}

const EPUB_FILTERS = [{ name: "EPUB-Datei", extensions: ["epub"] }];

// ---------------------------------------------------------------------------
// NWT (Bibel-Datenbank)
// ---------------------------------------------------------------------------

/** Wählt die NWT-EPUB-Datei, validiert sie und öffnet Vorschau oder
 * Kompakt-Bestätigung (je nach Einstellung „Vorschau vor jedem Import"). */
export async function startNwtImport(): Promise<void> {
  importFlow.error = null;
  importFlow.success = null;
  let path: string | null;
  try {
    path = await open({
      title: "NWT-Datei wählen",
      multiple: false,
      directory: false,
      filters: EPUB_FILTERS,
    });
  } catch {
    return; // Dateidialog nicht verfügbar oder abgebrochen.
  }
  if (!path) return; // Nutzer hat abgebrochen — nichts zu tun.
  try {
    const preview = await nwtImportPreview(path);
    importFlow.nwtPreview = preview;
    importFlow.dialog = settings.importPreview ? "nwt-preview" : "nwt-confirm";
  } catch (e) {
    // Ablehnung erhält die bisherige Bibel unverändert (Spec).
    importFlow.error = errorMessage(e);
  }
}

/** Committet die zwischengelegte NWT transaktional (ersetzt vorhandene). */
export async function confirmNwtImport(): Promise<void> {
  const preview = importFlow.nwtPreview;
  if (!preview || importFlow.busy) return;
  importFlow.busy = true;
  importFlow.error = null;
  try {
    const result = await nwtImportCommit(preview.previewId);
    importFlow.dialog = null;
    importFlow.nwtPreview = null;
    importFlow.success = `Bibel-Datenbank importiert: ${formatCount(
      result.verseCount,
    )} Verse. Nachschlagen und Bibel-Bereich sind bereit.`;
    await refreshAppStatus();
  } catch (e) {
    // Rollback: Dialog bleibt offen, erneuter Versuch oder Abbrechen möglich.
    importFlow.error = errorMessage(e);
  } finally {
    importFlow.busy = false;
  }
}

// ---------------------------------------------------------------------------
// MWB (Arbeitsheft-Notizen)
// ---------------------------------------------------------------------------

/** Wählt die MWB-EPUB-Datei, erkennt die Wochen und öffnet die Auswahl. */
export async function startMwbImport(): Promise<void> {
  importFlow.error = null;
  importFlow.success = null;
  let path: string | null;
  try {
    path = await open({
      title: "Arbeitsheft-Datei wählen",
      multiple: false,
      directory: false,
      filters: EPUB_FILTERS,
    });
  } catch {
    return;
  }
  if (!path) return;
  try {
    const preview = await mwbImportPreview(path);
    importFlow.mwbPreview = preview;
    importFlow.mwbWeeks = preview.weeks.map((w) => ({
      weekId: w.weekId,
      title: w.title,
      checked: true,
    }));
    importFlow.dialog = settings.importPreview ? "mwb-preview" : "mwb-confirm";
  } catch (e) {
    importFlow.error = errorMessage(e);
  }
}

/**
 * Legt für jede ausgewählte Woche eine bearbeitbare „Arbeitsheft"-Notiz an
 * (ein Transakt; Titel fallen auf den erkannten Wochen-Titel zurück).
 */
export async function confirmMwbImport(): Promise<void> {
  const preview = importFlow.mwbPreview;
  if (!preview || importFlow.busy) return;
  const weeks = importFlow.mwbWeeks
    .filter((w) => w.checked)
    .map((w) => ({
      weekId: w.weekId,
      title: w.title.trim() ||
        preview.weeks.find((o) => o.weekId === w.weekId)?.title ||
        w.title,
    }));
  importFlow.busy = true;
  importFlow.error = null;
  try {
    const result = await mwbImportCommit(preview.previewId, weeks);
    importFlow.dialog = null;
    importFlow.mwbPreview = null;
    importFlow.mwbWeeks = [];
    importFlow.success =
      result.noteCount === 1
        ? "1 Arbeitsheft-Notiz importiert."
        : `${result.noteCount} Arbeitsheft-Notizen importiert.`;
    await refreshAppStatus();
    await refreshNotes();
  } catch (e) {
    importFlow.error = errorMessage(e);
  } finally {
    importFlow.busy = false;
  }
}

// ---------------------------------------------------------------------------
// Text einfügen (Paste-Fallback für RTF/JWPUB und Kopiertes)
// ---------------------------------------------------------------------------

/**
 * Legt den eingefügten Text als normale, bearbeitbare Notiz an
 * (`sourceKind: "paste"`). Absatzumbrüche bleiben als Absätze erhalten;
 * leerer Inhalt legt keine Notiz an (Spec). Gibt true bei Erfolg zurück.
 */
export async function createPastedNote(
  text: string,
  category: Category,
): Promise<boolean> {
  if (!text.trim() || importFlow.busy) return false;
  const bodyJson = docJSONFromText(text);
  const firstLine =
    text
      .split("\n")
      .map((line) => line.trim())
      .find((line) => line) ?? "";
  const title =
    (firstLine.length > 80 ? `${firstLine.slice(0, 80).trimEnd()}…` : firstLine) ||
    "Ohne Titel";
  importFlow.busy = true;
  importFlow.error = null;
  try {
    await backend.createNote({
      title,
      category,
      bodyText: text,
      bodyJson,
      sourceKind: "paste",
    });
    importFlow.dialog = null;
    importFlow.success = "Notiz aus eingefügtem Text angelegt.";
    await refreshNotes();
    return true;
  } catch (e) {
    importFlow.error = errorMessage(e);
    return false;
  } finally {
    importFlow.busy = false;
  }
}