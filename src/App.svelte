<script lang="ts">
  import { onMount } from "svelte";
  import { isTauri } from "@tauri-apps/api/core";
  import { setBackend, refreshNotes } from "./lib/state.svelte";
  import { tauriBackend } from "./lib/api";
  import AppShell from "./components/AppShell.svelte";

  onMount(async () => {
    // Echtes SQLite-Backend nur innerhalb von Tauri; im Browser bleibt das
    // In-Memory-Backend aktiv (Entwurf-/Testbetrieb).
    if (await isTauri()) {
      setBackend(tauriBackend);
    }
    await refreshNotes();
  });
</script>

<AppShell />