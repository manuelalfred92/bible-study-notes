/**
 * Daten-Transfer-Flüsse (Task-Gruppe 11, OpenSpec data-transfer):
 * `.bnotes`-Sicherung (Export/Import mit Vorschau + Zusammenführen/Ersetzen),
 * Markdown-Export (alle Notizen oder eine einzelne) und der
 * Einzel-Notiz-Export mit Formatwahl (#18, OpenSpec
 * address-feedback-round-2) laufen hier gebündelt, damit Daten &
 * Datenschutz und der Notiz-Editor dieselben Dialoge auslösen können.
 *
 * Ablauf (Spec):
 * - Export: Ziel wählen → Rust schreibt das `.bnotes`-ZIP (Notizen +
 *   Einstellungen; ohne Bibel-Datenbank und Original-EPUBs).
 * - Import: Datei wählen → Rust parst und validiert (Vorschau mit Zählung,
 *   ohne Schreibvorgänge) → Zusammenfassung → „Zusammenführen“ oder
 *   „Ersetzen …“ (mit ausdrücklicher Bestätigung) → transaktionaler Commit.
 *   Abbrechen schreibt nichts.
 * - Markdown: Zielverzeichnis wählen → eine `.md`-Datei pro Notiz.
 * - Einzel-Notiz-Export (#18): Format wählen (TXT/MD/DOC/RTF/PDF) →
 *   Speicherort wählen (Desktop-Pfad oder Android-`content://`-URI) →
 *   Rust schreibt die Datei.
 *
 * Runes-Regeln: ein exportiertes `$state`-Objekt, dessen Eigenschaften
 * mutiert werden; das Objekt selbst wird nie neu zugewiesen.
 */
import { isTauri } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  backupExport,
  backupImportCommit,
  backupImportPreview,
  markdownExport,
  noteExport,
  type BackupImportPreview,
  type NoteExportFormat,
} from "./api";
import { initSettings } from "./settings.svelte";
import { refreshAppStatus } from "./status.svelte";
import { refreshNotes, refreshTags } from "./state.svelte";

/** Phase des Backup-Imports (null = keiner offen). */
export type BackupStage = "summary" | "replace-confirm";

export const backupFlow = $state({
  /** Offener Import-Schritt (null = keiner). */
  stage: null as BackupStage | null,
  /** Validierte Import-Vorschau (null, solange keine Vorschau vorliegt). */
  preview: null as BackupImportPreview | null,
  /** Wahr, während ein Export/Commit läuft (Knöpfe gesperrt). */
  busy: false,
  /** Fehlermeldung (Datei ungültig, Commit fehlgeschlagen …). */
  error: null as string | null,
  /** Erfolgsmeldung nach abgeschlossenem Aktion. */
  success: null as string | null,
});

/** Deutsche Zahlformatierung („1.189“) für Vorschau- und Statuszeilen. */
export function formatCount(n: number): string {
  return new Intl.NumberFormat("de-DE").format(n);
}

/** Öffnet den Import-Dialog frisch (frischer Fehler-/Erfolgszustand). */
function freshImportState(): void {
  backupFlow.error = null;
  backupFlow.success = null;
  backupFlow.stage = null;
  backupFlow.preview = null;
}

/** Räumt Fehler-/Erfolgsbanner ab (nach Bereichswechsel oder Neustart). */
export function dismissBackupMessages(): void {
  backupFlow.error = null;
  backupFlow.success = null;
}

/** Setzt den gesamten Fluss zurück (Tests; nach „Alle Daten löschen“). */
export function resetBackupFlow(): void {
  backupFlow.stage = null;
  backupFlow.preview = null;
  backupFlow.busy = false;
  backupFlow.error = null;
  backupFlow.success = null;
}

/** Tauri lehnt Befehle teils als reinen String ab (AppError) — beides lesen. */
function errorMessage(e: unknown): string {
  if (typeof e === "string" && e.trim()) return e;
  if (e instanceof Error && e.message.trim()) return e.message;
  return "Unbekannter Fehler beim Daten-Transfer.";
}

const BNOTES_FILTERS = [{ name: "bnotes-Sicherung", extensions: ["bnotes"] }];

// ---------------------------------------------------------------------------
// .bnotes-Export
// ---------------------------------------------------------------------------

/** Wählt den Zielpfad und exportiert alle Notizen + Einstellungen. */
export async function startBackupExport(): Promise<void> {
  if (backupFlow.busy) return;
  backupFlow.error = null;
  backupFlow.success = null;
  let path: string | null;
  try {
    path = await save({
      title: "Backup exportieren",
      defaultPath: "Notizen-Sicherung.bnotes",
      filters: BNOTES_FILTERS,
    });
  } catch {
    return; // Dateidialog nicht verfügbar oder abgebrochen.
  }
  if (!path) return; // Nutzer hat abgebrochen — nichts zu tun.
  backupFlow.busy = true;
  try {
    const result = await backupExport(path);
    const n = result.noteCount;
    backupFlow.success =
      n === 0
        ? "Leere Sicherung gespeichert — es waren keine Notizen vorhanden."
        : `Sicherung gespeichert: ${formatCount(n)} ${n === 1 ? "Notiz" : "Notizen"} in ${result.path}.`;
  } catch (e) {
    backupFlow.error = errorMessage(e);
  } finally {
    backupFlow.busy = false;
  }
}

// ---------------------------------------------------------------------------
// .bnotes-Import (Vorschau → Zusammenführen/Ersetzen)
// ---------------------------------------------------------------------------

/** Wählt die `.bnotes`-Datei, lässt sie validieren und zeigt die Zusammen-
 *fassung (Notizen, neue vs. vorhandene) vor der Auswahl. */
export async function startBackupImport(): Promise<void> {
  if (backupFlow.busy) return;
  freshImportState();
  let path: string | null;
  try {
    path = await open({
      title: "Backup-Datei wählen",
      multiple: false,
      directory: false,
      filters: BNOTES_FILTERS,
    });
  } catch {
    return;
  }
  if (!path) return; // Nutzer hat abgebrochen — nichts zu tun.
  backupFlow.busy = true;
  try {
    const preview = await backupImportPreview(path);
    backupFlow.preview = preview;
    backupFlow.stage = "summary";
  } catch (e) {
    // Ablehnung lässt die vorhandenen Daten unverändert (Spec).
    backupFlow.error = errorMessage(e);
  } finally {
    backupFlow.busy = false;
  }
}

/** „Ersetzen …“: öffnet die ausdrückliche Bestätigung (Spec). */
export function askReplaceBackup(): void {
  if (backupFlow.stage !== "summary" || backupFlow.busy) return;
  backupFlow.stage = "replace-confirm";
}

/** „Abbrechen“ in der Bestätigung: zurück zur Zusammenfassung. */
export function cancelReplaceBackup(): void {
  if (backupFlow.busy) return;
  if (backupFlow.stage === "replace-confirm") backupFlow.stage = "summary";
}

/** „Abbrechen“ in der Zusammenfassung: verwirft die Vorschau ganz. */
export function cancelBackupImport(): void {
  if (backupFlow.busy) return;
  freshImportState();
}

/** Führt das Backup zusammen (behält lokale Notizen, ergänzt/aktualisiert). */
export async function confirmMergeBackup(): Promise<void> {
  const preview = backupFlow.preview;
  if (!preview || backupFlow.busy) return;
  backupFlow.busy = true;
  backupFlow.error = null;
  try {
    const result = await backupImportCommit(preview.previewId, "merge");
    backupFlow.stage = null;
    backupFlow.preview = null;
    backupFlow.success = mergeSummary(result.inserted, result.updated);
    // Tags zuerst: ein gelöschtes Filter-Tag muss vor der Listenladung
    // aufgehoben sein, sonst bliebe die Liste leer.
    await refreshTags();
    await refreshNotes();
  } catch (e) {
    // Rollback: Zusammenfassung bleibt offen, erneuter Versuch möglich.
    backupFlow.error = errorMessage(e);
  } finally {
    backupFlow.busy = false;
  }
}

/** Bestätigtes Ersetzen: stellt Notizen + Einstellungen wieder her. */
export async function confirmReplaceBackup(): Promise<void> {
  const preview = backupFlow.preview;
  if (!preview || backupFlow.busy) return;
  backupFlow.busy = true;
  backupFlow.error = null;
  try {
    const result = await backupImportCommit(preview.previewId, "replace");
    backupFlow.stage = null;
    backupFlow.preview = null;
    backupFlow.success = replaceSummary(result.inserted, result.settingsRestored);
    // Tags vor der Liste: der Ersatz bringt eigene Tags mit und kann den
    // aktiven Filter-Tag ersetzen/aufheben.
    await refreshTags();
    await refreshNotes();
    // Wiederhergestellte Einstellungen aus dem Backend neu laden (nur in
    // der Desktop-App; im Browser/Test bleibt der lokale Zustand).
    if (await isTauri()) await initSettings();
    await refreshAppStatus();
  } catch (e) {
    // Rollback: Bestätigung bleibt offen, erneuter Versuch möglich.
    backupFlow.error = errorMessage(e);
  } finally {
    backupFlow.busy = false;
  }
}

function mergeSummary(inserted: number, updated: number): string {
  const parts: string[] = [];
  if (inserted > 0) {
    parts.push(`${formatCount(inserted)} ${inserted === 1 ? "Notiz ergänzt" : "Notizen ergänzt"}`);
  }
  if (updated > 0) {
    parts.push(
      `${formatCount(updated)} ${updated === 1 ? "Notiz aktualisiert" : "Notizen aktualisiert"}`,
    );
  }
  if (parts.length === 0) return "Backup zusammengeführt — es gab nichts zu ändern.";
  return `Backup zusammengeführt: ${parts.join(", ")}.`;
}

function replaceSummary(inserted: number, settingsRestored: number): string {
  const notes =
    inserted === 1 ? "1 Notiz wiederhergestellt" : `${formatCount(inserted)} Notizen wiederhergestellt`;
  const settings =
    settingsRestored > 0
      ? ` und ${settingsRestored} ${settingsRestored === 1 ? "Einstellung" : "Einstellungen"} übernommen`
      : "";
  return `Backup wiederhergestellt: ${notes}${settings}. Die Bibel-Datenbank bleibt erhalten.`;
}

// ---------------------------------------------------------------------------
// Markdown-Export
// ---------------------------------------------------------------------------

/** Wählt das Zielverzeichnis und exportiert eine oder alle Notizen als
 * Markdown-Dateien. Gibt die Erfolgs-/Fehlermeldung zurück (leer bei
 * Abbruch); Details stehen zusätzlich in backupFlow.error/success. */
export async function startMarkdownExport(
  noteId?: string | null,
): Promise<string> {
  if (backupFlow.busy) return "";
  backupFlow.error = null;
  backupFlow.success = null;
  let dir: string | null;
  try {
    dir = await open({
      title: noteId ? "Zielverzeichnis wählen" : "Zielverzeichnis für den Export wählen",
      multiple: false,
      directory: true,
    });
  } catch {
    return "";
  }
  if (!dir) return ""; // Nutzer hat abgebrochen — nichts zu tun.
  backupFlow.busy = true;
  try {
    const result = await markdownExport(dir, noteId ?? null);
    const n = result.fileCount;
    const message =
      n === 0
        ? "Keine Notizen zum Exportieren vorhanden."
        : `${formatCount(n)} ${n === 1 ? "Markdown-Datei" : "Markdown-Dateien"} nach ${result.dir} exportiert.`;
    backupFlow.success = message;
    return message;
  } catch (e) {
    backupFlow.error = errorMessage(e);
    return backupFlow.error;
  } finally {
    backupFlow.busy = false;
  }
}

// ---------------------------------------------------------------------------
// Einzel-Notiz-Export (#18, OpenSpec address-feedback-round-2)
// ---------------------------------------------------------------------------

/** Anzeigename je Exportformat (Filter im Speichern-Dialog + Meldung). */
const NOTE_EXPORT_LABELS: Record<NoteExportFormat, string> = {
  txt: "Klartext",
  md: "Markdown",
  doc: "Word-Dokument",
  rtf: "Rich Text",
  pdf: "PDF",
};

/** Titel → sicherer Datei-Basisname (spiegelt Rust
 *  `sanitize_filename_base`: unsichere Zeichen und Steuerzeichen werden
 *  durch `-` ersetzt, führende/nachfolgende Punkte abgeschnitten, 60
 *  Zeichen Begrenzung, Leer → „notiz“). */
function safeFilenameBase(title: string): string {
  const replaced = title.replace(/[\\/:*?"<>|\u0000-\u001f]/g, "-");
  const trimmed = replaced.trim().replace(/\.+$/, "").trim();
  const capped = Array.from(trimmed).slice(0, 60).join("");
  return capped.trim() === "" ? "notiz" : capped;
}

/** Vorgeschlagener Dateiname für den Export-Dialog: Titel + Format-
 *  Endung (ohne Punkt in der Endung — Filter-Konvention). */
export function noteExportFilename(
  title: string,
  format: NoteExportFormat,
): string {
  return `${safeFilenameBase(title)}.${format}`;
}

/** Exportiert eine einzelne Notiz in das gewählte Format. Der
 *  Speichern-Dialog liefert einen Pfad (Desktop) oder eine
 *  `content://`-URI (Android, Rust schreibt über die URI-Brücke). Gibt
 *  die Erfolgs-/Fehlermeldung zurück (leer bei Abbruch). */
export async function startNoteExport(
  noteId: string,
  format: NoteExportFormat,
  defaultName: string,
): Promise<string> {
  if (backupFlow.busy) return "";
  backupFlow.error = null;
  backupFlow.success = null;
  let path: string | null;
  try {
    path = await save({
      title: "Notiz exportieren",
      defaultPath: defaultName,
      filters: [{ name: NOTE_EXPORT_LABELS[format], extensions: [format] }],
    });
  } catch {
    return ""; // Dateidialog nicht verfügbar oder abgebrochen.
  }
  if (!path) return ""; // Nutzer hat abgebrochen — nichts zu tun.
  backupFlow.busy = true;
  try {
    const result = await noteExport(noteId, format, path);
    const message = `Notiz als ${NOTE_EXPORT_LABELS[format]} exportiert: ${result.path}.`;
    backupFlow.success = message;
    return message;
  } catch (e) {
    backupFlow.error = errorMessage(e);
    return backupFlow.error;
  } finally {
    backupFlow.busy = false;
  }
}