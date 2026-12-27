<script lang="ts">
  import { settings, setBool, setSetting } from "../lib/settings.svelte";

  /**
   * Gruppe „Notizen & Editor“ (Task 5.4): Auswahl-Werkzeugleiste, externe
   * Suche (Opt-in, standardmäßig aus), Speichern und Standardkategorie.
   * Zeilen und Hinweise entsprechen dem Mockup search-settings-desktop.html.
   */

  const CATEGORIES = ["Allgemein", "Arbeitsheft", "Kongress"] as const;
</script>

<div class="settings-content" data-testid="group-notizen-editor">
  <h1 class="settings-title">Notizen &amp; Editor</h1>
  <p class="settings-sub">Textauswahl, externe Suche und Speichern.</p>

  <div class="set-group">
    <div class="set-group-head">Textauswahl &amp; externe Suche</div>

    <div class="set-row" data-testid="setting-row-selectionToolbar">
      <div class="set-row-main">
        <div class="set-row-title">Auswahl-Werkzeugleiste</div>
        <div class="set-row-desc">Beim Markieren von Text erscheint eine kleine Aktionsleiste über der Auswahl.</div>
      </div>
      <div class="mini-chip-list" aria-hidden="true">
        <span>Kopieren</span>
        <span class={settings.externalSearchEnabled ? "on-accent" : ""}>Auf jw.org suchen</span>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={settings.selectionToolbar}
        class={["toggle", settings.selectionToolbar && "on"]}
        aria-label="Auswahl-Werkzeugleiste"
        data-testid="toggle-selectionToolbar"
        onclick={() => setBool("selectionToolbar", !settings.selectionToolbar)}
      ><i></i></button>
    </div>

    <div
      class={["set-row", !settings.selectionToolbar && "row-disabled"]}
      data-testid="setting-row-externalSearchEnabled"
    >
      <div class="set-row-main">
        <div class="set-row-title">Auf jw.org suchen (Google)</div>
        <div class="set-row-desc">Zeigt „Auf jw.org suchen“ in der Auswahlleiste. Öffnet den Standardbrowser mit einer Google-Suche auf www.jw.org.</div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={settings.externalSearchEnabled}
        class={["toggle", settings.externalSearchEnabled && "on"]}
        aria-label="Auf jw.org suchen (Google)"
        data-testid="toggle-externalSearchEnabled"
        disabled={!settings.selectionToolbar}
        onclick={() => setBool("externalSearchEnabled", !settings.externalSearchEnabled)}
      ><i></i></button>
    </div>

    <div
      class={["set-row", !settings.selectionToolbar && "row-disabled"]}
      data-testid="setting-row-externalSearchDirectOpen"
    >
      <div class="set-row-main">
        <div class="set-row-title">Immer direkt öffnen</div>
        <div class="set-row-desc">Ohne Rückfrage. Ist dies aus, wird vor dem ersten Browserwechsel einmal bestätigt.</div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={settings.externalSearchDirectOpen}
        class={["toggle", settings.externalSearchDirectOpen && "on"]}
        aria-label="Immer direkt öffnen"
        data-testid="toggle-externalSearchDirectOpen"
        disabled={!settings.selectionToolbar}
        onclick={() => setBool("externalSearchDirectOpen", !settings.externalSearchDirectOpen)}
      ><i></i></button>
    </div>

    <div class="set-row last" data-testid="setting-row-externalSearchQuery">
      <div class="set-row-main">
        <div class="set-row-title">Suchbegriff</div>
        <div class="set-row-desc">Der markierte Text wird mit „site:jw.org“ an Google übergeben.</div>
      </div>
      <span class="query-pill" data-testid="external-search-query" aria-label="Suchbegriff: site:jw.org plus markierter Text">
        site:jw.org <b>&lt;Markierung&gt;</b>
      </span>
    </div>
  </div>

  <div class="privacy-panel">
    <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
      stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M12 3 4 7v6c0 4.4 3.2 7.3 8 8 4.8-.7 8-3.6 8-8V7l-8-4Z" />
      <path d="m9 12 2.2 2.2L15.5 10" />
    </svg>
    <div>
      <b>Nur auf ausdrücklichen Tipp aktiv:</b> Der markierte Text wird an Google gesendet und der
      Standardbrowser geöffnet. Die App ruft selbst keine Inhalte von jw.org ab, speichert keine
      Suchergebnisse und bleibt ohne diese Aktion vollständig offline.
    </div>
  </div>

  <div class="set-group">
    <div class="set-group-head">Editor</div>

    <div class="set-row" data-testid="setting-row-autosave">
      <div class="set-row-main">
        <div class="set-row-title">Automatisch speichern</div>
        <div class="set-row-desc">Nach jeder Änderung, ohne Button. Ist dies aus, erscheint ein Hinweis auf ungespeicherte Änderungen; Speichern mit Strg+S.</div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={settings.autosave}
        class={["toggle", settings.autosave && "on"]}
        aria-label="Automatisch speichern"
        data-testid="toggle-autosave"
        onclick={() => setBool("autosave", !settings.autosave)}
      ><i></i></button>
    </div>

    <div class="set-row" data-testid="setting-row-defaultCategory">
      <div class="set-row-main">
        <div class="set-row-title">Standardkategorie für neue Notizen</div>
        <div class="set-row-desc">Beim Anlegen neuer Notizen vorausgewählt.</div>
      </div>
      <span class="select-wrap">
        <select
          class="mini-select"
          aria-label="Standardkategorie für neue Notizen"
          data-testid="default-category"
          value={settings.defaultCategory}
          onchange={(e) =>
            setSetting("defaultCategory", (e.currentTarget as HTMLSelectElement).value as (typeof CATEGORIES)[number])}
        >
          {#each CATEGORIES as category (category)}
            <option value={category}>{category}</option>
          {/each}
        </select>
        <svg class="select-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none"
          stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
          aria-hidden="true">
          <path d="m6 9 6 6 6-6" />
        </svg>
      </span>
    </div>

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