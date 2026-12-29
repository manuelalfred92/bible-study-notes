<script lang="ts">
  /**
   * Hinweis mit Download-Link, wenn NWT oder Arbeitsheft noch nicht importiert
   * sind (Issue #22). Der Link öffnet im Systembrowser, die App lädt nichts.
   */
  import {
    NWT_DOWNLOAD_URL,
    WORKBOOK_DOWNLOAD_URL,
    openImportLink,
  } from "../lib/importLinks";

  let {
    kind = "bible" as "bible" | "workbook",
    compact = false,
  } = $props();

  const url = $derived(
    kind === "bible" ? NWT_DOWNLOAD_URL : WORKBOOK_DOWNLOAD_URL,
  );
  const label = $derived(
    kind === "bible"
      ? "NWT-EPUB herunterladen und importieren"
      : "Arbeitsheft-EPUB herunterladen und importieren",
  );
</script>

<div
  class={["import-hint", compact && "compact"]}
  data-testid={`import-hint-${kind}`}
>
  <span>
    {kind === "bible"
      ? "Die Bibel-Datenbank entsteht erst durch Import einer selbst heruntergeladenen NWT-EPUB-Datei."
      : "Arbeitsheft-Notizen entstehen durch Import einer selbst heruntergeladenen EPUB-Datei."}
  </span>
  <button
    type="button"
    class="hint-link"
    data-testid={`import-link-${kind}`}
    onclick={() => void openImportLink(url)}
  >
    {label} ↗
  </button>
</div>

<style>
  .import-hint {
    display: grid;
    gap: 6px;
    margin-top: 8px;
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--panel-2);
    border: 1px solid var(--line);
    font-size: 0.78125rem;
    line-height: 1.45;
    color: var(--muted);
  }
  .import-hint.compact {
    padding: 8px 10px;
    font-size: 0.75rem;
  }
  .hint-link {
    justify-self: start;
    min-height: 32px;
    padding: 2px 0;
    border: 0;
    background: none;
    color: var(--accent-dark);
    font: inherit;
    font-weight: 700;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .hint-link:hover {
    color: var(--accent);
  }
</style>
