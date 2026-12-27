<script lang="ts">
  import {
    backend,
    clearAllDrafts,
    refreshNotes,
    selectNote,
    setIsNewNote,
  } from "../lib/state.svelte";
  import { resetSettings } from "../lib/settings.svelte";
  import { appStatus, refreshAppStatus, resetAppStatus } from "../lib/status.svelte";

  /**
   * Gruppe „Daten & Datenschutz“ (Task 5.5): Speicherstand, Backup-/
   * Export-Aktionen (Flüsse folgen mit Aufgabenpaket 7), Privacy-Zusammen-
   * fassung und das Löschen aller lokalen Daten mit Bestätigung.
   */

  let confirming = $state(false);
  let deleting = $state(false);
  let doneMessage = $state("");
  let actionMessage = $state("");

  // Speicherstand frisch halten (Notizen können sich seit dem App-Start
  // geändert haben; ein Abruffehler behält den letzten bekannten Stand).
  $effect(() => {
    void refreshAppStatus();
  });

  function laterAction(): void {
    actionMessage =
      "Diese Aktion folgt mit dem Aufgabenpaket „Backup & Export“ (7). Bis dahin bleiben alle Daten lokal.";
  }

  async function confirmDeleteAll(): Promise<void> {
    if (deleting) return;
    deleting = true;
    try {
      await backend.resetAll();
      resetSettings();
      resetAppStatus();
      clearAllDrafts();
      selectNote(null);
      setIsNewNote(false);
      await refreshNotes();
      await refreshAppStatus();
      confirming = false;
      doneMessage = "Alle lokalen Daten wurden gelöscht. Die App ist wieder im frischen Zustand — die Bibel-Datenbank muss neu importiert werden.";
    } finally {
      deleting = false;
    }
  }

  function cancelDeleteAll(): void {
    confirming = false;
  }
</script>

<div class="settings-content" data-testid="group-daten">
  <h1 class="settings-title">Daten &amp; Datenschutz</h1>
  <p class="settings-sub">Alles bleibt auf diesem Gerät — Sicherungen und Zurücksetzen.</p>

  <div class="set-group">
    <div class="set-group-head">Lokaler Speicher</div>

    <div class="set-row" data-testid="setting-row-storage">
      <div class="set-row-main">
        <div class="set-row-title">Notizen</div>
        <div class="set-row-desc" data-testid="storage-note-count">
          {appStatus.noteCount} {appStatus.noteCount === 1 ? "Notiz" : "Notizen"} auf diesem Gerät.
        </div>
      </div>
    </div>

    <div class="set-row last" data-testid="setting-row-bible-db">
      <div class="set-row-main">
        <div class="set-row-title">Bibel-Datenbank</div>
        <div class="set-row-desc" data-testid="storage-bible-state">
          {#if appStatus.hasBible}
            Vorhanden — auf diesem Gerät gebaut, keine gebündelten Inhalte.
          {:else}
            Nicht vorhanden — nach dem NWT-Import wird sie auf diesem Gerät gebaut.
          {/if}
        </div>
      </div>
    </div>
  </div>

  <div class="set-group">
    <div class="set-group-head">Sichern &amp; Exportieren</div>

    <div class="set-row" data-testid="setting-row-backupExport">
      <div class="set-row-main">
        <div class="set-row-title">Backup exportieren (.bnotes)</div>
        <div class="set-row-desc">Sichert Notizen als .bnotes; ohne Bibel-Datenbank und Original-EPUBs.</div>
      </div>
      <button type="button" class="btn btn-outline btn-sm" data-testid="backup-export" onclick={laterAction}>
        Exportieren
      </button>
    </div>

    <div class="set-row" data-testid="setting-row-backupImport">
      <div class="set-row-main">
        <div class="set-row-title">Backup importieren</div>
        <div class="set-row-desc">Stellt Notizen aus einer .bnotes-Datei wieder her.</div>
      </div>
      <button type="button" class="btn btn-outline btn-sm" data-testid="backup-import" onclick={laterAction}>
        Importieren
      </button>
    </div>

    <div class="set-row last" data-testid="setting-row-markdownExport">
      <div class="set-row-main">
        <div class="set-row-title">Notizen als Markdown exportieren</div>
        <div class="set-row-desc">Exportiert Notizen als Markdown-Dateien.</div>
      </div>
      <button type="button" class="btn btn-outline btn-sm" data-testid="markdown-export" onclick={laterAction}>
        Exportieren
      </button>
    </div>
  </div>

  {#if actionMessage}
    <p class="update-status" data-testid="data-action-message">{actionMessage}</p>
  {/if}

  <div class="privacy-panel">
    <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
      stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <rect x="4" y="10" width="16" height="10" rx="2" />
      <path d="M8 10V7a4 4 0 0 1 8 0v3" />
    </svg>
    <div>
      <b>Nur lokal:</b> Notizen und Einstellungen bleiben auf diesem Gerät. Es gibt keine
      Telemetrie und keine Konten. Update-Prüfungen laufen ausschließlich über GitHub; die
      externe Suche auf jw.org ist Opt-in und standardmäßig aus.
    </div>
  </div>

  <div class="set-group">
    <div class="set-group-head">Zurücksetzen</div>

    <div class="set-row last" data-testid="setting-row-deleteAll">
      <div class="set-row-main">
        <div class="set-row-title">Alle lokalen Daten löschen</div>
        <div class="set-row-desc">Entfernt Notizen, Einstellungen, Arbeitsheft-Notizen, Bibel-Datenbank und Lesestatus.</div>
        {#if confirming}
          <div class="confirm-panel" data-testid="delete-confirm-panel" role="alertdialog" aria-label="Alle lokalen Daten löschen">
            <div class="confirm-title">Wirklich alle lokalen Daten löschen?</div>
            <ul class="confirm-list">
              <li>Notizen</li>
              <li>Einstellungen</li>
              <li>Arbeitsheft-Notizen</li>
              <li>Bibel-Datenbank</li>
              <li>Lesestatus</li>
            </ul>
            <div class="confirm-hint">
              Dieser Schritt kann nicht rückgängig gemacht werden. Exportiere vorher ein Backup,
              wenn du deine Notizen behalten möchtest.
            </div>
            <div class="confirm-actions">
              <button type="button" class="btn btn-outline btn-sm" data-testid="delete-cancel" onclick={cancelDeleteAll}>
                Abbrechen
              </button>
              <button
                type="button"
                class="btn btn-danger btn-sm"
                data-testid="delete-confirm"
                disabled={deleting}
                onclick={confirmDeleteAll}
              >
                {deleting ? "Lösche …" : "Endgültig löschen"}
              </button>
            </div>
          </div>
        {:else}
          <button
            type="button"
            class="btn btn-danger btn-sm"
            data-testid="delete-all"
            onclick={() => {
              confirming = true;
              doneMessage = "";
            }}>
            Alle Daten löschen
          </button>
        {/if}
      </div>
    </div>
  </div>

  {#if doneMessage}
    <p class="update-status ok" data-testid="delete-done" role="status">{doneMessage}</p>
  {/if}
</div>