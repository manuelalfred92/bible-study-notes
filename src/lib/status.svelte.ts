/**
 * Lokaler Speicherstand (Task 5.5): Notiz-Anzahl, Vorhandensein der
 * Bibel-Datenbank und Import-Daten für die Gruppen Import sowie
 * „Daten & Datenschutz“.
 *
 * In Tauri liefert der Befehl `app_status` die Werte; im Browser
 * (Tests/Prototyp) wird die Notiz-Anzahl aus dem In-Memory-Stand abgeleitet.
 * EinAbruffehler behält den letzten bekannten Stand — Statusmeldungen
 * dürfen die UI nie kippen.
 */
import { isTauri } from "@tauri-apps/api/core";
import { appStatus as fetchAppStatus } from "./api";
import { notes } from "./state.svelte";
import { APP_VERSION } from "./version";

export const appStatus = $state({
  noteCount: 0,
  hasBible: false,
  bibleImportedAt: null as string | null,
  lastWorkbookImportAt: null as string | null,
  appVersion: APP_VERSION,
});

/** Stand neu laden (Tauri) oder aus dem In-Memory-Stand ableiten. */
export async function refreshAppStatus(): Promise<void> {
  if (!(await isTauri())) {
    appStatus.noteCount = notes.length;
    return;
  }
  try {
    const s = await fetchAppStatus();
    appStatus.noteCount = s.noteCount;
    appStatus.hasBible = s.hasBible;
    appStatus.bibleImportedAt = s.bibleImportedAt;
    appStatus.lastWorkbookImportAt = s.lastWorkbookImportAt;
    appStatus.appVersion = s.appVersion;
  } catch {
    // Letzten bekannten Stand behalten.
  }
}

/** Nach „Alle Daten löschen“ auf den frischen Zustand zurücksetzen.
 *  `keepBible` behält den Bibel-Stand, wenn die Bibel nicht gelöscht wurde
 *  (Spec: settings — Keep the Bible). */
export function resetAppStatus(keepBible = false): void {
  appStatus.noteCount = 0;
  appStatus.lastWorkbookImportAt = null;
  appStatus.appVersion = APP_VERSION;
  if (!keepBible) {
    appStatus.hasBible = false;
    appStatus.bibleImportedAt = null;
  }
}