/**
 * Automatischer Update-Check beim Start (Task 12.2).
 *
 * Läuft feuer-und-vergessen aus App.svelte: nur wenn die Einstellung
 * „Automatisch nach Updates suchen“ (Default an) gesetzt ist. Ein Fund
 * wird still gespeichert und in der Gruppe „Updates“ angezeigt; ein
 * Fehler bleibt komplett silent (informelle Meldung gibt es nur bei der
 * manuellen Prüfung). Die manuelle Prüfung und die Installation laufen
 * lokal in UpdateSettings.svelte.
 */
import { checkForUpdates, type UpdateCheckResult } from "./updates";
import { settings } from "./settings.svelte";

export const updateFlow = $state({
  /** True, sobald der Start-Check einmal durchgelaufen ist (egal wie). */
  autoChecked: false,
  /** Ergebnis des Start-Checks, nur bei status === "available" gefüllt. */
  autoResult: null as UpdateCheckResult | null,
});

/**
 * Start-Check ausführen; respektiert die Einstellung und bleibt bei
 * Fehlern still. Nicht blockierend: Aufrufer wartet nicht (fire-and-forget).
 */
export async function runAutoUpdateCheck(): Promise<void> {
  if (!settings.autoUpdateCheck) return;
  try {
    const result = await checkForUpdates();
    if (result.status === "available") {
      updateFlow.autoResult = result;
    }
  } catch {
    // Still: ein Start-Check darf die App nie stören.
  } finally {
    updateFlow.autoChecked = true;
  }
}

/** Zustand zurücksetzen (Tests). */
export function resetUpdateFlow(): void {
  updateFlow.autoChecked = false;
  updateFlow.autoResult = null;
}