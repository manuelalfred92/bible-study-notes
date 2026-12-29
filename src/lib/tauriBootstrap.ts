/**
 * Tauri-Bootstrapping (add-android-build Task 2.3).
 *
 * Kapselt das, was App.svelte beim Start innerhalb von Tauri einmalig tut:
 * das SQLite-Backend aktivieren und — nur unter Desktop — den Update-Adapter
 * registrieren. Auf Android sind `tauri-plugin-updater` und
 * `tauri-plugin-process` nicht registriert (Support „none"); die App
 * installiert APKs von Hand, ein Update-Check würde ins Leere laufen.
 *
 * Als eigenes Modul, damit die Registrierung per Test prüfbar ist
 * (gemocktes `platform_kind`, kein Mount der ganzen App).
 */
import { setBackend } from "./state.svelte";
import { tauriBackend } from "./api";
import { initPlatform, platform } from "./platform.svelte";
import { setUpdatesAdapter } from "./updates";
import { tauriUpdatesAdapter } from "./updatesTauri";

export async function bootstrapTauri(): Promise<void> {
  // Echtes SQLite-Backend nur innerhalb von Tauri; im Browser bleibt das
  // In-Memory-Backend aktiv (Entwurf-/Testbetrieb).
  setBackend(tauriBackend);
  await initPlatform();
  // Signierten Update-Check über GitHub-Releases registrieren (Task 12.1);
  // Tests injizieren einen Stub-Adapter. Unter Android gibt es keinen
  // Update-Adapter — die Einstellungsseite blendet den Bereich aus.
  if (platform() === "desktop") {
    setUpdatesAdapter(tauriUpdatesAdapter());
  }
}