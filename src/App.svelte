<script lang="ts">
  import { onMount } from "svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { setBackend, refreshNotes } from "./lib/state.svelte";
  import { tauriBackend } from "./lib/api";
  import { initTheme } from "./lib/theme.svelte";
  import { initSettings } from "./lib/settings.svelte";
  import { refreshAppStatus } from "./lib/status.svelte";
  import { runAutoUpdateCheck } from "./lib/updateFlow.svelte";
  import { setUpdatesAdapter } from "./lib/updates";
  import { tauriUpdatesAdapter } from "./lib/updatesTauri";
  import AppShell from "./components/AppShell.svelte";

  onMount(async () => {
    // Echtes SQLite-Backend nur innerhalb von Tauri; im Browser bleibt das
    // In-Memory-Backend aktiv (Entwurf-/Testbetrieb).
    if (await isTauri()) {
      setBackend(tauriBackend);
      // Signierten Update-Check über GitHub-Releases registrieren
      // (Task 12.1); Tests injizieren einen Stub-Adapter.
      setUpdatesAdapter(tauriUpdatesAdapter());
    }
    // Darstellungslage laden und Token anwenden (Task 4.1); initTheme wählt
    // den passenden Adapter (Tauri-Store oder localStorage).
    await initTheme();
    // Einstellungen laden (Task 5.1); ungültige Werte fallen auf die
    // dokumentierten Defaults zurück.
    await initSettings();
    await refreshNotes();
    // Speicherstand für Import/Daten-Gruppen (Task 5.5).
    await refreshAppStatus();
    // Automatischer Update-Check (Task 12.2): feuer-und-vergessen, nur
    // wenn die Einstellung aktiv ist; Fehler bleiben still.
    void runAutoUpdateCheck();
  });
</script>

<AppShell />