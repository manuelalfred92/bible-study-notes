<script lang="ts">
  /**
   * Import-Bereich (Task 10.2/10.7, OpenSpec content-import): eigene
   * Dateien (NWT, Arbeitsheft) und Text-Einfügen als Aktionen. Der Stand
   * (Bibel importiert, letzte Arbeitsheft-Import) kommt aus `appStatus`;
   * die Dialoge laufen über importFlow, damit auch die Einstellungen den
   * Paste-Dialog öffnen können.
   */
  import {
    importFlow,
    startNwtImport,
    startMwbImport,
    startGenericImport,
    openImportDialog,
    dismissImportMessages,
  } from "../lib/importFlow.svelte";
  import { appStatus } from "../lib/status.svelte";
  import ImportHint from "./ImportHint.svelte";
  import NwtImportDialog from "./NwtImportDialog.svelte";
  import MwbImportDialog from "./MwbImportDialog.svelte";
  import GenericImportDialog from "./GenericImportDialog.svelte";
  import PasteNoteDialog from "./PasteNoteDialog.svelte";

  function formatDate(iso: string | null): string {
    if (!iso) return "—";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "—";
    return d.toLocaleDateString("de-DE", {
      day: "2-digit",
      month: "2-digit",
      year: "numeric",
    });
  }
</script>

<section class="import-area" data-testid="import-area">
  <h1 class="import-title">Import</h1>
  <p class="import-sub">
    Eigene Dateien einlesen – alles bleibt lokal auf deinem Gerät. Die App
    liest nur die von dir gewählte Datei und durchsucht keine Ordner.
  </p>

  <!-- banners -->
  {#if importFlow.success && !importFlow.dialog}
    <div class="banner ok" data-testid="import-success" role="status">
      <span>{importFlow.success}</span>
      <button
        type="button"
        class="banner-close"
        aria-label="Meldung schließen"
        onclick={dismissImportMessages}>×</button
      >
    </div>
  {/if}
  {#if importFlow.error && !importFlow.dialog}
    <div class="banner err" data-testid="import-error" role="alert">
      <span>{importFlow.error}</span>
      <button
        type="button"
        class="banner-close"
        aria-label="Fehlermeldung schließen"
        onclick={dismissImportMessages}>×</button
      >
    </div>
  {/if}

  <!-- lokaler Stand -->
  <div class="status-card" data-testid="import-status">
    <div class="status-row" data-testid="import-status-nwt">
      <div class="status-main">
        <div class="status-label">NWT-Datenbank</div>
        <div class="status-desc">
          {#if appStatus.hasBible}
            Importiert am {formatDate(appStatus.bibleImportedAt)} — offline
            auf diesem Gerät gespeichert.
          {:else}
            Noch nicht importiert.
            <ImportHint kind="bible" compact />
          {/if}
        </div>
      </div>
    </div>
    <div class="status-row" data-testid="import-status-mwb">
      <div class="status-main">
        <div class="status-label">Arbeitsheft-Notizen</div>
        <div class="status-desc">
          {#if appStatus.lastWorkbookImportAt}
            Zuletzt importiert am {formatDate(appStatus.lastWorkbookImportAt)}.
          {:else}
            Noch kein Arbeitsheft importiert.
            <ImportHint kind="workbook" compact />
          {/if}
        </div>
      </div>
    </div>
  </div>

  <!-- Aktionen -->
  <div class="action-card" data-testid="import-card-nwt">
    <div class="action-head">Neue Bibel-Datei (NWT)</div>
    <p class="action-desc">
      Wähle deine NWT-Datei (EPUB). Die App prüft genau 66 Bücher und 1.189
      Kapitel, bevor sie die Bibel-Datenbank schreibt. Eine vorhandene
      Datenbank wird erst nach erfolgreicher Prüfung ersetzt.
    </p>
    <button
      type="button"
      class="btn btn-primary action-btn"
      data-testid="import-nwt-btn"
      onclick={startNwtImport}>Datei wählen …</button
    >
  </div>

  <div class="action-card" data-testid="import-card-mwb">
    <div class="action-head">Arbeitsheft (MWB)</div>
    <p class="action-desc">
      Wähle ein EPUB mit Wochenbeiträgen. In der Vorschau bestimmst du,
      welche Wochen als bearbeitbare Notizen der Kategorie „Arbeitsheft"
      angelegt werden.
    </p>
    <button
      type="button"
      class="btn btn-primary action-btn"
      data-testid="import-mwb-btn"
      onclick={startMwbImport}>Datei wählen …</button
    >
  </div>

  <div class="action-card" data-testid="import-card-generic">
    <div class="action-head">Eigene EPUB- oder RTF-Datei</div>
    <p class="action-desc">
      Wähle ein beliebiges EPUB oder eine RTF-Datei. Die App wandelt jedes
      Inhaltsdokument (bei RTF: die Datei) in eine bearbeitbare Notiz um —
      Überschriften, Listen, fett/kursiv und Zitate bleiben erhalten. In der
      Vorschau bestimmst du die Dokumente und kannst eine Kategorie zuweisen.
    </p>
    <button
      type="button"
      class="btn btn-primary action-btn"
      data-testid="import-generic-btn"
      onclick={startGenericImport}>Datei wählen …</button
    >
  </div>

  <div class="action-card" data-testid="import-card-paste">
    <div class="action-head">Text einfügen</div>
    <p class="action-desc">
      Fügt unformatierten Text – auch aus RTF/JWPUB – als bearbeitbare
      Notiz ein. Bibelstellen im Text werden erkannt und sind anklickbar.
    </p>
    <button
      type="button"
      class="btn btn-primary action-btn"
      data-testid="import-paste-btn"
      onclick={() => openImportDialog("paste")}>Text einfügen …</button
    >
  </div>

  <!-- Import-Dialoge (geteilter Zustand über importFlow) -->
  <NwtImportDialog />
  <MwbImportDialog />
  <GenericImportDialog />
  <PasteNoteDialog />
</section>

<style>
  .import-area {
    grid-area: main;
    padding: 20px 22px 32px;
    overflow-y: auto;
    display: grid;
    gap: 14px;
    align-content: start;
    max-width: 760px;
  }
  .import-title {
    margin: 0;
    font-size: 1.375rem;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .import-sub {
    margin: 0;
    font-size: 0.8125rem;
    color: var(--muted);
  }
  .banner {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 12px;
    font-size: 0.8125rem;
    font-weight: 600;
  }
  .banner span {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .banner.ok {
    background: var(--accent-soft);
    color: var(--accent-dark);
  }
  .banner.err {
    background: color-mix(in srgb, var(--danger) 12%, var(--panel));
    color: var(--danger);
  }
  .banner-close {
    flex: none;
    min-width: 28px;
    min-height: 28px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: inherit;
    font-size: 1rem;
    line-height: 1;
    cursor: pointer;
  }
  .banner-close:hover {
    background: var(--panel-3);
  }
  .status-card {
    display: grid;
    gap: 10px;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: 16px;
    background: var(--panel-2);
  }
  .status-row {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }
  .status-label {
    flex: none;
    font-size: 0.75rem;
    font-weight: 750;
    color: var(--muted);
    width: 150px;
  }
  .status-desc {
    font-size: 0.8125rem;
    color: var(--text);
  }
  .action-card {
    display: grid;
    gap: 8px;
    padding: 16px;
    border: 1px solid var(--line);
    border-radius: 16px;
    background: var(--panel);
    box-shadow: var(--shadow-soft);
  }
  .action-head {
    font-size: 0.9375rem;
    font-weight: 800;
    letter-spacing: -0.01em;
  }
  .action-desc {
    margin: 0;
    font-size: 0.8125rem;
    color: var(--muted);
    line-height: 1.5;
  }
  .action-btn {
    justify-self: start;
    min-height: 44px;
    padding: 0 18px;
    border-radius: 12px;
  }
</style>