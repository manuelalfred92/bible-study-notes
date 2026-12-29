<script lang="ts">
  /**
   * Einstellungsbereich „Darstellung“ (Task 4.1–4.4, Mockup
   * docs/mockups/colors-settings.html): Design-Modus (Hell/Dunkel/System),
   * sechs klassische Schemata mit Mini-Vorschau, eigene Akzentfarbe (Sheet)
   * und Schrift-Einstellungen. Alle Farben kommen aus den Token von
   * app.css/theme.svelte.ts – keine hartcodierten Komponentenfarben.
   */
  import {
    appearance,
    isDarkMode,
    FONT_SIZE_MIN,
    FONT_SIZE_MAX,
    setThemeMode,
    setColorScheme,
    setCustomAccent,
    setFontSize,
    setFontFamily,
    setLineSpacing,
  } from "../lib/theme.svelte";
  import type { FontFamilyId, LineSpacingId, ThemeMode } from "../lib/theme.svelte";
  import { SCHEME_IDS, SCHEME_NAMES, SCHEME_PREVIEWS, schemePreview } from "../lib/colors";
  import type { SchemeId } from "../lib/colors";
  import AccentPicker from "./AccentPicker.svelte";

  let pickerOpen = $state(false);

  const MODES: { id: ThemeMode; label: string }[] = [
    { id: "light", label: "Hell" },
    { id: "dark", label: "Dunkel" },
    { id: "system", label: "System" },
  ];

  const FAMILY_OPTIONS: { id: FontFamilyId; label: string }[] = [
    { id: "system", label: "System" },
    { id: "sans", label: "Sans-Serif" },
    { id: "serif", label: "Serif" },
  ];

  const SPACING_OPTIONS: { id: LineSpacingId; label: string }[] = [
    { id: "eng", label: "Eng" },
    { id: "normal", label: "Normal" },
    { id: "weit", label: "Weit" },
  ];

  /** Aktueller eigener Akzent (Fallback: Beispielwert des Mockups). */
  const customSwatch = $derived(
    (appearance.customAccent ?? "#2f7d86").toUpperCase(),
  );

  /** Füllbreite des Schriftgröße-Sliders in Prozent. */
  const sliderFill = $derived(
    ((appearance.fontSize - FONT_SIZE_MIN) / (FONT_SIZE_MAX - FONT_SIZE_MIN)) * 100,
  );

  /** `--sp-*`-Werte der Mini-Vorschau eines Schemas (je Modus). */
  function previewStyle(id: SchemeId): string {
    const p = schemePreview(id, isDarkMode());
    return [
      `--sp-bg: ${p.bg}`,
      `--sp-side: ${p.side}`,
      `--sp-accent: ${p.accent}`,
      `--sp-text: ${p.text}`,
      `--sp-muted: ${p.muted}`,
    ].join("; ");
  }

  function onFontInput(e: Event): void {
    setFontSize(Number((e.target as HTMLInputElement).value));
  }

  function onFamilyChange(e: Event): void {
    setFontFamily((e.target as HTMLSelectElement).value as FontFamilyId);
  }

  function onSpacingChange(e: Event): void {
    setLineSpacing((e.target as HTMLSelectElement).value as LineSpacingId);
  }
</script>

<section
  class="settings-content"
  aria-label="Darstellung"
  data-testid="appearance-section"
>
  <h1 class="settings-title">Darstellung</h1>
  <p class="settings-sub">Design, klassische Farben und Schrift – gilt für alle Ansichten.</p>

  <!-- Design ------------------------------------------------------------- -->
  <div class="set-group">
    <div class="set-group-head">Design</div>
    <div class="set-row" data-testid="setting-row-themeMode">
      <div class="set-row-main">
        <div class="set-row-title">Erscheinungsbild</div>
        <div class="set-row-desc">
          Hell und Dunkel verwenden dasselbe Farbschema. „System“ folgt dem Gerät.
        </div>
      </div>
      <div class="segmented" role="radiogroup" aria-label="Erscheinungsbild">
        {#each MODES as mode (mode.id)}
          <button
            type="button"
            class={["seg", appearance.themeMode === mode.id && "active"]}
            role="radio"
            aria-checked={appearance.themeMode === mode.id}
            data-testid={`theme-mode-${mode.id}`}
            onclick={() => setThemeMode(mode.id)}
          >
            {#if mode.id === "light"}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round" aria-hidden="true">
                <circle cx="12" cy="12" r="4" />
                <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
              </svg>
            {:else if mode.id === "dark"}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M20 14.5A8 8 0 0 1 9.5 4 8 8 0 1 0 20 14.5Z" />
              </svg>
            {:else}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="3" y="4" width="18" height="12" rx="2" />
                <path d="M8 20h8M12 16v4" />
              </svg>
            {/if}
            {mode.label}
          </button>
        {/each}
      </div>
    </div>
  </div>

  <!-- Klassische Farben ---------------------------------------------------- -->
  <div class="set-group">
    <div class="set-group-head">
      Klassische Farben
      <span class="group-note">Gilt für Hell und Dunkel</span>
    </div>
    <div class="scheme-pad" data-testid="setting-row-colorScheme">
      <div class="scheme-grid" data-testid="scheme-grid">
        {#each SCHEME_IDS as id (id)}
          <button
            type="button"
            class={["scheme-card", appearance.colorScheme === id && "active"]}
            aria-pressed={appearance.colorScheme === id}
            data-testid={`scheme-card-${id}`}
            onclick={() => setColorScheme(id)}
          >
            <span class="scheme-preview" style={previewStyle(id)} aria-hidden="true">
              <span class="sp-side">
                <i class="sp-a"></i>
                <i class="sp-b" style="width: 85%"></i>
                <i class="sp-b" style="width: 62%"></i>
              </span>
              <span class="sp-main">
                <i class="sp-t"></i>
                <i class="sp-b"></i>
                <i class="sp-b" style="width: 68%"></i>
              </span>
            </span>
            <span class="scheme-meta">
              <span class="scheme-dot" style={`background: ${SCHEME_PREVIEWS[id].accent}`}></span>
              <span class="scheme-name">{SCHEME_NAMES[id]}</span>
              {#if appearance.colorScheme === id}
                <span class="scheme-check" data-testid={`scheme-check-${id}`}>
                  <svg width="9" height="9" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                    stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="m5 12 4.5 4.5L19 7" />
                  </svg>
                </span>
              {/if}
            </span>
          </button>
        {/each}
      </div>
    </div>
    <div class="set-row" data-testid="setting-row-customAccent">
      <div class="set-row-main">
        <div class="set-row-title">Eigene Farbe</div>
        <div class="set-row-desc">
          Eigenen Akzent mit Farbrad, klassischer Palette oder Hex-Wert festlegen.
        </div>
      </div>
      <button
        type="button"
        class="mini-select own"
        data-testid="own-color-open"
        onclick={() => (pickerOpen = true)}
      >
        <span class="own-color-swatch" style={`background: ${customSwatch}`}></span>
        <b data-testid="own-color-hex">{customSwatch}</b>
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor"
          stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
          style="color: var(--muted)" aria-hidden="true">
          <path d="m9 18 6-6-6-6" />
        </svg>
      </button>
    </div>
  </div>

  <!-- Schrift --------------------------------------------------------------- -->
  <div class="set-group">
    <div class="set-group-head">Schrift</div>
    <div class="set-row set-row-fontsize" data-testid="setting-row-fontSize">
      <div class="set-row-main">
        <div class="set-row-title">Schriftgröße</div>
        <div class="set-row-desc">Gilt für die gesamte App sowie Notizen und Bibeltext.</div>
      </div>
      <span class="font-preview" aria-hidden="true">Aa</span>
      <button
        type="button"
        class="font-step"
        data-testid="font-size-minus"
        aria-label="Schriftgröße verkleinern"
        disabled={appearance.fontSize <= FONT_SIZE_MIN}
        onclick={() => setFontSize(appearance.fontSize - 1)}
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor"
          stroke-width="2.4" stroke-linecap="round" aria-hidden="true">
          <path d="M5 12h14" />
        </svg>
      </button>
      <input
        type="range"
        class="slider-input"
        style={`--fill: ${sliderFill}%`}
        min={FONT_SIZE_MIN}
        max={FONT_SIZE_MAX}
        step={1}
        value={appearance.fontSize}
        data-testid="font-size"
        aria-label="Schriftgröße in Pixel"
        oninput={onFontInput}
      />
      <button
        type="button"
        class="font-step"
        data-testid="font-size-plus"
        aria-label="Schriftgröße vergrößern"
        disabled={appearance.fontSize >= FONT_SIZE_MAX}
        onclick={() => setFontSize(appearance.fontSize + 1)}
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor"
          stroke-width="2.4" stroke-linecap="round" aria-hidden="true">
          <path d="M12 5v14M5 12h14" />
        </svg>
      </button>
      <span class="font-size-value" data-testid="font-size-value">{appearance.fontSize}</span>
    </div>
    <div class="set-row" data-testid="setting-row-fontFamily">
      <div class="set-row-main">
        <div class="set-row-title">Schriftart</div>
      </div>
      <span class="select-wrap">
        <select
          class="mini-select"
          data-testid="font-family"
          aria-label="Schriftart"
          value={appearance.fontFamily}
          onchange={onFamilyChange}
        >
          {#each FAMILY_OPTIONS as option (option.id)}
            <option value={option.id}>{option.label}</option>
          {/each}
        </select>
        <svg class="select-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none"
          stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
          aria-hidden="true">
          <path d="m9 18 6-6-6-6" />
        </svg>
      </span>
    </div>
    <div class="set-row" data-testid="setting-row-lineSpacing">
      <div class="set-row-main">
        <div class="set-row-title">Zeilenabstand</div>
      </div>
      <span class="select-wrap">
        <select
          class="mini-select"
          data-testid="line-spacing"
          aria-label="Zeilenabstand"
          value={appearance.lineSpacing}
          onchange={onSpacingChange}
        >
          {#each SPACING_OPTIONS as option (option.id)}
            <option value={option.id}>{option.label}</option>
          {/each}
        </select>
        <svg class="select-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none"
          stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"
          aria-hidden="true">
          <path d="m9 18 6-6-6-6" />
        </svg>
      </span>
    </div>
  </div>
</section>

{#if pickerOpen}
  <AccentPicker
    initial={appearance.customAccent}
    onApply={(hex) => {
      setCustomAccent(hex);
      pickerOpen = false;
    }}
    onCancel={() => (pickerOpen = false)}
  />
{/if}

<style>
  .settings-content {
    grid-area: main;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    background: var(--panel);
    padding: 22px 30px 20px;
  }

  .settings-title {
    margin: 0 0 4px;
    font-size: 1.5625rem;
    font-weight: 800;
    letter-spacing: -0.035em;
    color: var(--text);
  }

  .settings-sub {
    margin: 0 0 20px;
    font-size: 0.78125rem;
    color: var(--muted);
  }

  /* --- Gruppen --- */
  .set-group {
    background: var(--panel-2);
    border: 1px solid var(--line);
    border-radius: 15px;
    overflow: hidden;
    margin-bottom: 14px;
  }

  .set-group-head {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 11px 16px 8px;
    font-size: 0.625rem;
    font-weight: 800;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--faint);
  }

  .group-note {
    margin-left: auto;
    font-size: 0.59375rem;
    font-weight: 650;
    letter-spacing: 0;
    text-transform: none;
    color: var(--faint);
  }

  .set-row {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 11px 16px;
    border-top: 1px solid var(--line);
    min-height: 52px;
  }

  .set-row-main {
    flex: 1;
    min-width: 0;
  }

  .set-row-title {
    font-size: 0.8125rem;
    font-weight: 650;
    color: var(--text);
  }

  .set-row-desc {
    margin-top: 2px;
    font-size: 0.6875rem;
    line-height: 1.35;
    color: var(--muted);
  }

  /* --- Segmentierte Steuergruppe (Design) --- */
  .segmented {
    display: inline-flex;
    padding: 3px;
    border-radius: 10px;
    background: var(--panel-3);
    border: 1px solid var(--line);
    flex: none;
  }

  .seg {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-height: 28px;
    padding: 0 11px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    font-family: inherit;
    font-size: 0.71875rem;
    font-weight: 650;
    color: var(--muted);
    white-space: nowrap;
    cursor: pointer;
  }

  .seg.active {
    background: var(--panel);
    color: var(--accent-dark);
    box-shadow: var(--shadow-soft);
    font-weight: 750;
  }

  /* Dunkel: aktive Segmente heller als die Spur (dark.css-Mockup). */
  :global(.dark) .seg.active {
    background: var(--line);
    box-shadow: none;
  }

  /* --- Schemakarten --- */
  .scheme-pad {
    padding: 4px 14px 11px;
  }

  .scheme-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 9px;
  }

  @media (min-width: 1024px) {
    .scheme-grid {
      grid-template-columns: repeat(3, 1fr);
      gap: 8px;
    }
  }

  .scheme-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
    padding: 8px;
    border: 1.5px solid var(--line);
    border-radius: 15px;
    background: var(--panel);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
  }

  .scheme-card.active {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .scheme-preview {
    display: flex;
    height: 44px;
    border-radius: 10px;
    overflow: hidden;
    background: var(--sp-bg);
    border: 1px solid var(--line);
  }

  .scheme-preview .sp-side {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 4px;
    width: 27%;
    padding: 6px 5px;
    background: var(--sp-side);
    border-right: 1px solid var(--line);
  }

  .scheme-preview i {
    display: block;
    border-radius: 99px;
  }

  .scheme-preview .sp-a {
    height: 4px;
    width: 78%;
    background: var(--sp-accent);
  }

  .scheme-preview .sp-b {
    height: 3px;
    width: 100%;
    background: var(--sp-muted);
  }

  .scheme-preview .sp-main {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 4px;
    min-width: 0;
    padding: 6px 7px;
  }

  .scheme-preview .sp-t {
    height: 4px;
    width: 58%;
    background: var(--sp-text);
  }

  .scheme-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .scheme-dot {
    width: 15px;
    height: 15px;
    border-radius: 50%;
    flex: none;
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.08);
  }

  .scheme-name {
    flex: 1;
    min-width: 0;
    font-size: 0.71875rem;
    font-weight: 750;
    line-height: 1.2;
    letter-spacing: -0.01em;
    color: var(--text);
  }

  .scheme-check {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent);
    flex: none;
  }

  /* --- Mini-Auswahl (Eigene Farbe, Schriftart, Zeilenabstand) --- */
  .mini-select {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 32px;
    padding: 0 10px;
    border: 1px solid var(--line-strong);
    border-radius: 9px;
    background: var(--panel);
    font-family: inherit;
    font-size: 0.71875rem;
    font-weight: 650;
    color: var(--text);
    flex: none;
    cursor: pointer;
  }

  :global(.dark) .mini-select {
    background: var(--panel-2);
  }

  .mini-select.own b {
    font-weight: 750;
  }

  .own-color-swatch {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.1);
    flex: none;
  }

  .select-wrap {
    position: relative;
    display: inline-flex;
    flex: none;
  }

  select.mini-select {
    -webkit-appearance: none;
    appearance: none;
    padding-right: 26px;
  }

  .select-chevron {
    position: absolute;
    right: 9px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--muted);
    pointer-events: none;
  }

  /* --- Schrift --- */
  .font-preview {
    padding: 2px 7px;
    border-radius: 8px;
    background: var(--panel-3);
    color: var(--muted);
    font-size: 0.6875rem;
  }

  .font-size-value {
    width: 28px;
    text-align: right;
    font-size: 0.71875rem;
    font-weight: 700;
    color: var(--muted);
  }

  /* Minus/Plus neben dem Slider (Issue #25): 32px-Fläche in der
     44px-Höhe der Slider-Zeile; am Phone volle 44px-Touch-Ziele. */
  .font-step {
    display: inline-grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 1px solid var(--line-strong);
    border-radius: 9px;
    background: var(--panel);
    color: var(--text);
    flex: none;
    cursor: pointer;
  }

  .font-step:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent-dark);
  }

  .font-step:disabled {
    opacity: 0.45;
    cursor: default;
  }

  :global(.dark) .font-step {
    background: var(--panel-2);
  }

  /* Nativer Range-Input im Mockup-Look: 6px-Spur, 16px-Knopf,
     44px-Touch-Zone über die Höhe des Inputs. */
  .slider-input {
    -webkit-appearance: none;
    appearance: none;
    width: 150px;
    height: 44px;
    margin: 0;
    background: transparent;
    flex: none;
    cursor: pointer;
  }

  .slider-input::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: 99px;
    background: linear-gradient(
      to right,
      var(--accent) var(--fill),
      var(--panel-3) var(--fill)
    );
  }

  .slider-input::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 16px;
    height: 16px;
    margin-top: -5px;
    border-radius: 50%;
    background: var(--panel);
    border: 1.5px solid var(--accent);
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.14);
  }

  .slider-input::-moz-range-track {
    height: 6px;
    border-radius: 99px;
    background: var(--panel-3);
  }

  .slider-input::-moz-range-progress {
    height: 6px;
    border-radius: 99px;
    background: var(--accent);
  }

  .slider-input::-moz-range-thumb {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--panel);
    border: 1.5px solid var(--accent);
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.14);
  }

  /* Dunkel: Knopfkontur in accent-dark (dark.css .slider b). */
  :global(.dark) .slider-input::-webkit-slider-thumb {
    border-color: var(--accent-dark);
  }

  :global(.dark) .slider-input::-moz-range-thumb {
    border-color: var(--accent-dark);
  }

  /* --- Fokus-Sichtbarkeit --- */
  .seg:focus-visible,
  .scheme-card:focus-visible,
  .mini-select:focus-visible,
  .slider-input:focus-visible,
  .font-step:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  /* --- Schmal (Phone) wie Mockup-Variante „compact“ --- */
  @media (max-width: 699px) {
    .settings-content {
      padding: 14px 14px 12px;
    }
    .settings-title {
      font-size: 1.4375rem;
    }
    .settings-sub {
      margin-bottom: 10px;
    }
    .set-group {
      margin-bottom: 10px;
    }
    .set-group-head {
      padding: 7px 15px 4px;
    }
    .set-row {
      min-height: 39px;
      padding: 6px 15px;
      flex-wrap: wrap;
      gap: 10px;
    }
    .set-row-title {
      font-size: 0.78125rem;
    }
    .set-row-desc {
      font-size: 0.65625rem;
      margin-top: 1px;
    }
    /* Touch-Ziele der Schriftgröße-Schrittbuttons (Issue #25). Die
       dekorative „Aa“-Vorschau entfällt am Phone; der Platz geht an den
       Slider, damit Zeile (Buttons + Wert) in 287px Inhaltsbreite passt. */
    .font-step {
      width: 44px;
      height: 44px;
    }
    .font-preview {
      display: none;
    }
    /* Der Slider der Schriftgröße-Zeile bleibt fest auf 130px: die globale
       Stapel-Regel (.set-row .slider-input in settings-controls.css) hätte
       mit gleicher Specificity den großen Basiswert erben lassen; über den
       Komponenten-Selektor (höhere Specificity, unabhängig von der
       Reihenfolge) bleibt die Zeile „− Slider + Wert“ einzeilig (Issue #25). */
    .set-row-fontsize .slider-input {
      flex: none;
      width: 130px;
    }
    /* Titel + Beschreibung bekommen am Phone ihre eigene Zeile, sonst
       quetschen die Bedienelemente den Text auf eine Spalte. */
    .set-row-fontsize .set-row-main {
      flex-basis: 100%;
    }
    .scheme-pad {
      padding: 4px 12px 10px;
    }
    .scheme-preview {
      height: 40px;
    }
  }
</style>