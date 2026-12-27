/**
 * Update-Prüfung (Task 5.5-Anbindung; der echte tauri-plugin-updater
 * folgt mit Aufgabenpaket 12.1).
 *
 * Die UI meldet vier Zustände: prüft, aktuell, Update verfügbar,
 * fehlgeschlagen. Ein Fehlschlag blockiert die App nie — Notizen und
 * Einstellungen bleiben nutzbar. Tests können einen Stub-Adapter
 * injizieren; ohne Adapter gilt bis 12.1 „aktuell“.
 */
import { APP_VERSION } from "./version";

export type UpdateCheckStatus = "checking" | "up-to-date" | "available" | "failed";

export interface UpdateCheckResult {
  status: UpdateCheckStatus;
  /** Version des verfügbaren Updates (nur bei status === "available"). */
  version?: string;
}

export interface UpdatesAdapter {
  check(): Promise<UpdateCheckResult>;
}

let adapter: UpdatesAdapter | null = null;

/** Adapter setzen (Tests) oder mit null zurücknehmen. */
export function setUpdatesAdapter(a: UpdatesAdapter | null): void {
  adapter = a;
}

/** Manuelle Prüfung; ohne Adapter (bis 12.1) gilt die App als aktuell. */
export async function checkForUpdates(): Promise<UpdateCheckResult> {
  if (!adapter) {
    return { status: "up-to-date", version: APP_VERSION };
  }
  try {
    return await adapter.check();
  } catch {
    return { status: "failed" };
  }
}