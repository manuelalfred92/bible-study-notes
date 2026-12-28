<script lang="ts">
  import {
    backend,
    clearAllDrafts,
    clearTagsState,
    refreshNotes,
    selectNote,
    setIsNewNote,
  } from "../lib/state.svelte";
  import { resetSettings } from "../lib/settings.svelte";
  import { appStatus, refreshAppStatus, resetAppStatus } from "../lib/status.svelte";
  import {
    backupFlow,
    startBackupExport,
    startBackupImport,
    startMarkdownExport,
    askReplaceBackup,
    cancelReplaceBackup,
    cancelBackupImport,
    confirmMergeBackup,
    confirmReplaceBackup,
    dismissBackupMessages,
    resetBackupFlow,
    formatCount,
  } from "../lib/backupFlow.svelte";

  /**
   * Gruppe „Daten & Datenschutz“ (Task 5.5/11, OpenSpec data-transfer):
   * Speicherstand, `.bnotes`-Sicherung (Export, Import mit Validierungs-
   * Zusammenfassung und Zusammenführen/Ersetzen), Markdown-Export,
   * Privacy-Zusammenfassung und das Löschen aller lokalen Daten mit
   * Bestätigung. Alle Flüsse laufen über backupFlow (Dialoge + Commit).
   */

  let confirming = $state(false);
  let deleting = $state(false);
  let doneMessage = $state("");

  // Speicherstand frisch halten (Notizen können sich seit dem App-Start
  // geändert haben; ein Abruffehler behält den letzten bekannten Stand).
  $effect(() => {
    void refreshAppStatus();
  });

  /** Datum der Sicherung/ des Exports in deutscher Form (oder „—“). */
  function formatDate(iso: string | null): string {
    if (!iso) return "—";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "—";
    return d.toLocaleString("de-DE", {
      day: "2-digit",
      month: "2-digit",
      year: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });
  }

  async function confirmDeleteAll(): Promise<void> {
    if (deleting) return;
    deleting = true;
    try {
      await backend.resetAll();
      resetSettings();
      resetAppStatus();
      clearAllDrafts();
      clearTagsState();
      resetBackupFlow();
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
        <div class="set-row-desc">Sichert Notizen als .bnotes; ohne Bibel-Datenbank und Original-EPUBs. Backups können persönliche Auszüge enthalten — gebe sie nicht weiter.</div>
      </div>
      <button
        type="button"
        class="btn btn-outline btn-sm"
        data-testid="backup-export"
        disabled={backupFlow.busy}
        onclick={startBackupExport}
      >
        Exportieren
      </button>
    </div>

    <div class="set-row" data-testid="setting-row-backupImport">
      <div class="set-row-main">
        <div class="set-row-title">Backup importieren</div>
        <div class="set-row-desc">Stellt Notizen aus einer .bnotes-Datei wieder her. Die Datei wird zuerst geprüft — vorhandene Daten bleiben bis zu deiner Entscheidung unverändert.</div>
      </div>
      <button
        type="button"
        class="btn btn-outline btn-sm"
        data-testid="backup-import"
        disabled={backupFlow.busy}
        onclick={startBackupImport}
      >
        Importieren
      </button>
    </div>

    {#if backupFlow.stage === "summary" && backupFlow.preview}
      <div class="confirm-panel" data-testid="backup-summary" role="group" aria-label="Backup-Zusammenfassung">
        <div class="confirm-title">Backup geprüft — {formatCount(backupFlow.preview.noteCount)} {backupFlow.preview.noteCount === 1 ? "Notiz" : "Notizen"} enthalten</div>
        <ul class="confirm-list" data-testid="backup-summary-counts">
          <li data-testid="backup-count-new">{formatCount(backupFlow.preview.newCount)} neu — werden ergänzt</li>
          <li data-testid="backup-count-existing">{formatCount(backupFlow.preview.existingCount)} bereits vorhanden</li>
          <li data-testid="backup-count-newer">davon {formatCount(backupFlow.preview.newerCount)} mit neuerer Bearbeitung im Backup</li>
        </ul>
        <div class="confirm-hint" data-testid="backup-summary-meta">
          Sicherung aus App {backupFlow.preview.appVersion} · {formatDate(backupFlow.preview.exportedAt)}
        </div>
        <div class="confirm-actions">
          <button type="button" class="btn btn-outline btn-sm" data-testid="backup-cancel" disabled={backupFlow.busy} onclick={cancelBackupImport}>
            Abbrechen
          </button>
          <button type="button" class="btn btn-outline btn-sm" data-testid="backup-replace-choice" disabled={backupFlow.busy} onclick={askReplaceBackup}>
            Ersetzen …
          </button>
          <button type="button" class="btn btn-primary btn-sm" data-testid="backup-merge" disabled={backupFlow.busy} onclick={confirmMergeBackup}>
            {backupFlow.busy ? "…" : "Zusammenführen"}
          </button>
        </div>
      </div>
    {:else if backupFlow.stage === "replace-confirm"}
      <div class="confirm-panel" data-testid="backup-replace-confirm" role="alertdialog" aria-label="Backup ersetzen">
        <div class="confirm-title">Alle lokalen Notizen durch das Backup ersetzen?</div>
        <div class="confirm-hint">
          Die {formatCount(backupFlow.preview?.noteCount ?? 0)} Notizen des Backups ersetzen deine vorhandenen Notizen, und die
          Einstellungen des Backups werden übernommen. Nur lokal gespeicherte Notizen, die nicht im
          Backup stehen, gehen verloren. Die Bibel-Datenbank bleibt erhalten. Dieser Schritt
          kann nicht rückgängig gemacht werden.
        </div>
        <div class="confirm-actions">
          <button type="button" class="btn btn-outline btn-sm" data-testid="backup-replace-cancel" disabled={backupFlow.busy} onclick={cancelReplaceBackup}>
            Abbrechen
          </button>
          <button type="button" class="btn btn-danger btn-sm" data-testid="backup-replace-confirm-btn" disabled={backupFlow.busy} onclick={confirmReplaceBackup}>
            {backupFlow.busy ? "Ersetze …" : "Ersetzen"}
          </button>
        </div>
      </div>
    {/if}

    <div class="set-row last" data-testid="setting-row-markdownExport">
      <div class="set-row-main">
        <div class="set-row-title">Notizen als Markdown exportieren</div>
        <div class="set-row-desc">Exportiert alle Notizen als Markdown-Dateien mit Titeln, Kategorien und Formatierung.</div>
      </div>
      <button
        type="button"
        class="btn btn-outline btn-sm"
        data-testid="markdown-export"
        disabled={backupFlow.busy}
        onclick={() => startMarkdownExport()}
      >
        Exportieren
      </button>
    </div>
  </div>

  {#if backupFlow.error}
    <p class="update-status err msg-row" data-testid="data-action-message" role="alert">
      <span>{backupFlow.error}</span>
      <button type="button" class="msg-close" aria-label="Meldung schließen" onclick={dismissBackupMessages}>×</button>
    </p>
  {:else if backupFlow.success}
    <p class="update-status ok msg-row" data-testid="data-action-message" role="status">
      <span>{backupFlow.success}</span>
      <button type="button" class="msg-close" aria-label="Meldung schließen" onclick={dismissBackupMessages}>×</button>
    </p>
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

<style>
  .msg-row {
    display: flex;
    align-items: flex-start;
    gap: 8px;
  }
  .msg-row span {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .msg-close {
    flex: none;
    min-width: 24px;
    min-height: 24px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: inherit;
    font-size: 15px;
    line-height: 1;
    cursor: pointer;
  }
  .msg-close:hover {
    background: var(--panel-3);
  }
</style>