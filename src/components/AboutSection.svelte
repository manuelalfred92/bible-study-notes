<script lang="ts">
  import { APP_VERSION } from "../lib/version";

  /**
   * Gruppe „Über“ (Task 5.3/5.5): App-Name, Version, Lizenz, Repository-
   * Link und der Unabhängigkeits-Hinweis. Keine JW-Logos oder Marken —
   * die App ist nicht mit dem Watch Tower Bible and Tract Society oder
   * Jehovas Zeugen verbunden oder von ihnen gutgeheißen.
   */

  const REPO_URL = "https://github.com/trstnjmn/bible-study-notes";
</script>

<div class="settings-content" data-testid="group-ueber">
  <h1 class="settings-title">Über</h1>
  <p class="settings-sub">Zur App, Lizenz und Herkunft.</p>

  <div class="about-brand">
    <div class="about-mark" aria-hidden="true">
      <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
        stroke-linecap="round" stroke-linejoin="round">
        <path d="M12 6c-2-1.5-4.5-2-8-2v14c3.5 0 6 .5 8 2 2-1.5 4.5-2 8-2V4c-3.5 0-6 .5-8 2Z" />
        <path d="M12 6v14" />
      </svg>
    </div>
    <div>
      <div class="about-name">Bible Study Notes</div>
      <div class="about-sub">Lokales Notizwerk für Bible-Studien · Version {APP_VERSION}</div>
    </div>
  </div>

  <div class="set-group">
    <div class="set-group-head">App</div>

    <div class="set-row" data-testid="setting-row-version">
      <div class="set-row-main">
        <div class="set-row-title">Version</div>
        <div class="set-row-desc">Aktuelle App-Version.</div>
      </div>
      <span class="mini-select" data-testid="about-version">{APP_VERSION}</span>
    </div>

    <div class="set-row" data-testid="setting-row-license">
      <div class="set-row-main">
        <div class="set-row-title">Lizenz</div>
        <div class="set-row-desc">
          Persönliche Nutzung — keine kommerzielle Weitergabe. © 2026 trstnjmn. Der Lizenztext
          liegt dem Projekt bei (LICENSE).
        </div>
      </div>
    </div>

    <div class="set-row last" data-testid="setting-row-repository">
      <div class="set-row-main">
        <div class="set-row-title">Projekt-Repository</div>
        <div class="set-row-desc">Quellcode und Issue-Tracker auf GitHub.</div>
      </div>
      <a
        class="btn btn-outline btn-sm"
        href={REPO_URL}
        target="_blank"
        rel="noreferrer"
        data-testid="repo-link">github.com/trstnjmn/bible-study-notes</a
      >
    </div>
  </div>

  <div class="privacy-panel" data-testid="non-affiliation-notice">
    <svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
      stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <circle cx="12" cy="12" r="9" />
      <path d="M12 8h.01M11 12h1v4h1" />
    </svg>
    <div>
      <b>Unabhängige Projekt-App:</b> Bible Study Notes ist ein unabhängiges Hobbyprojekt. Die
      App ist nicht mit dem Watch Tower Bible and Tract Society oder Jehovas Zeugen verbunden
      oder von diesen gutgeheißen, und sie verwendet keine offiziellen Logos oder Marken.
      Bibeltexte werden ausschließlich aus von dir selbst bereitgestellten Dateien auf deinem
      Gerät gelesen.
    </div>
  </div>
</div>