<script lang="ts">
  import { settings, setBool } from "../lib/settings.svelte";
  import { APP_VERSION } from "../lib/version";
  import { checkForUpdates, type UpdateCheckResult } from "../lib/updates";

  /**
   * Gruppe „Updates“ (Task 5.5): Versionsstand, automatischer Update-Check
   * und manuelle Prüfung mit Statusmeldung. Der echte Signatur-Check über
   * GitHub Releases folgt mit Aufgabenpaket 12.1 (tauri-plugin-updater);
   * bis dahin meldet die Prüfung ohne Adapter „aktuell“.
   */

  let checking = $state(false);
  let result = $state<UpdateCheckResult | null>(null);

  async function manualCheck(): Promise<void> {
    if (checking) return;
    checking = true;
    result = null;
    try {
      result = await checkForUpdates();
    } finally {
      checking = false;
    }
  }

  function statusText(): string {
    if (checking) return "Prüfe auf Updates …";
    if (!result) return "";
    switch (result.status) {
      case "up-to-date":
        return `Du nutzt die neueste Version (${result.version ?? APP_VERSION}).`;
      case "available":
        return `Version ${result.version} ist verfügbar.`;
      case "failed":
        return "Prüfung fehlgeschlagen — die App bleibt voll nutzbar.";
      default:
        return "";
    }
  }
</script>

<div class="settings-content" data-testid="group-updates">
  <h1 class="settings-title">Updates</h1>
  <p class="settings-sub">Update-Prüfungen laufen ausschließlich über GitHub.</p>

  <div class="set-group">
    <div class="set-group-head">App-Version</div>

    <div class="set-row" data-testid="setting-row-version">
      <div class="set-row-main">
        <div class="set-row-title">Installierte Version</div>
        <div class="set-row-desc">Bible Study Notes läuft vollständig lokal.</div>
      </div>
      <span class="mini-select" data-testid="app-version" aria-label="Installierte Version">{APP_VERSION}</span>
    </div>

    <div class="set-row" data-testid="setting-row-autoUpdateCheck">
      <div class="set-row-main">
        <div class="set-row-title">Automatisch nach Updates suchen</div>
        <div class="set-row-desc">Beim Start und regelmäßig im Hintergrund auf Updates prüfen.</div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={settings.autoUpdateCheck}
        class={["toggle", settings.autoUpdateCheck && "on"]}
        aria-label="Automatisch nach Updates suchen"
        data-testid="toggle-autoUpdateCheck"
        onclick={() => setBool("autoUpdateCheck", !settings.autoUpdateCheck)}
      ><i></i></button>
    </div>

    <div class="set-row last" data-testid="setting-row-manualUpdateCheck">
      <div class="set-row-main">
        <div class="set-row-title">Nach Updates suchen</div>
        <div class="set-row-desc">Manuelle Prüfung mit Statusmeldung (prüft, aktuell, Update verfügbar).</div>
        {#if statusText()}
          <div
            class={[
              "update-status",
              result?.status === "failed" && "err",
              result?.status === "up-to-date" && "ok",
            ]}
            data-testid="update-status"
            role="status"
          >
            {statusText()}
          </div>
        {/if}
      </div>
      <button
        type="button"
        class="btn btn-outline btn-sm"
        data-testid="check-updates"
        disabled={checking}
        onclick={manualCheck}
      >
        {checking ? "Prüfe …" : "Prüfen"}
      </button>
    </div>
  </div>
</div>