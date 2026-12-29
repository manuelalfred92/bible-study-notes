<script lang="ts">
  import { setActiveArea } from "../lib/state.svelte";
  import { settings, setBool } from "../lib/settings.svelte";
  import { appStatus, refreshAppStatus } from "../lib/status.svelte";
  import { openImportDialog } from "../lib/importFlow.svelte";
  import ImportHint from "./ImportHint.svelte";

  /**
   * Gruppe „Import“ (Task 5.5/10): lokaler Inhaltsstand (NWT + Arbeitsheft)
   * und Aktionen, die in den Import-Bereich führen. „Text einfügen“ öffnet
   * den Paste-Dialog direkt, damit der Weg von den Einstellungen kurz bleibt.
   */

  $effect(() => {
    void refreshAppStatus();
  });

  function formatDate(iso: string | null): string {
    if (!iso) return "—";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return "—";
    return d.toLocaleDateString("de-DE", { day: "2-digit", month: "2-digit", year: "numeric" });
  }
</script>

<div class="settings-content" data-testid="group-import">
  <h1 class="settings-title">Import</h1>
  <p class="settings-sub">Eigene Dateien einlesen: NWT, Arbeitsheft und Text.</p>

  <div class="set-group">
    <div class="set-group-head">Lokaler Inhalt</div>

    <div class="set-row" data-testid="setting-row-nwtImport">
      <div class="set-row-main">
        <div class="set-row-title">NWT-Datenbank</div>
        <div class="set-row-desc">
          {#if appStatus.hasBible}
            Importiert am {formatDate(appStatus.bibleImportedAt)} — auf diesem Gerät gespeichert.
          {:else}
            Noch nicht importiert. Die Bibel-Datenbank wird aus der von dir selbst
            bereitgestellten NWT-Datei (EPUB) auf deinem Gerät gebaut.
            <ImportHint kind="bible" compact />
          {/if}
        </div>
      </div>
      <button
        type="button"
        class="btn btn-outline btn-sm"
        data-testid="goto-nwt-import"
        onclick={() => setActiveArea("import")}>Zum Import</button
      >
    </div>

    <div class="set-row" data-testid="setting-row-workbookImport">
      <div class="set-row-main">
        <div class="set-row-title">Arbeitsheft-Notizen</div>
        <div class="set-row-desc">
          {#if appStatus.lastWorkbookImportAt}
            Zuletzt importiert am {formatDate(appStatus.lastWorkbookImportAt)}.
          {:else}
            Noch kein Arbeitsheft importiert.
            <ImportHint kind="workbook" compact />
          {/if}
        </div>
      </div>
      <button
        type="button"
        class="btn btn-outline btn-sm"
        data-testid="goto-workbook-import"
        onclick={() => setActiveArea("import")}>Zum Import</button
      >
    </div>

    <div class="set-row last" data-testid="setting-row-pasteText">
      <div class="set-row-main">
        <div class="set-row-title">Text einfügen</div>
        <div class="set-row-desc">Fügt unformatierten Text (auch aus RTF/JWPUB) als Notiz ein.</div>
      </div>
      <button
        type="button"
        class="btn btn-outline btn-sm"
        data-testid="goto-paste-text"
        onclick={() => {
          setActiveArea("import");
          openImportDialog("paste");
        }}>Text einfügen …</button
      >
    </div>
  </div>

  <div class="set-group">
    <div class="set-group-head">Import-Verhalten</div>

    <div class="set-row last" data-testid="setting-row-importPreview">
      <div class="set-row-main">
        <div class="set-row-title">Vorschau vor jedem Import</div>
        <div class="set-row-desc">Zeigt vor dem Import eine Vorschau; ohne sie folgt eine Kompakt-Bestätigung.</div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={settings.importPreview}
        class={["toggle", settings.importPreview && "on"]}
        aria-label="Vorschau vor jedem Import"
        data-testid="toggle-importPreview"
        onclick={() => setBool("importPreview", !settings.importPreview)}
      ><i></i></button>
    </div>
  </div>
</div>