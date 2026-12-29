/**
 * Theme- und Typografie-Zustand (Task-Gruppe 4, OpenSpec appearance).
 *
 * Modul-Pattern wie state.svelte.ts: ein `$state`-Objekt für die sechs
 * Darstellungs-Einstellungen, Setter-Funktionen, die sofort anwenden und
 * über einen austauschbaren Adapter persistieren (Tauri-Settings im
 * Betrieb, localStorage im Browser, In-Memory in Tests).
 *
 * Token-Anwendung: `applyTheme()` schreibt die berechneten CSS-Custom-
 * Properties direkt auf `document.documentElement` (überschreibt die
 * statischen `:root`-Werte aus app.css) und schaltet die Klasse `dark`.
 */
import { isTauri } from "@tauri-apps/api/core";
import { settingsGet, settingsSet } from "./api";
import {
  BASE_DARK,
  BASE_LIGHT,
  SHADOW_DARK,
  SHADOW_SOFT_DARK,
  SHADOW_LIGHT,
  SHADOW_SOFT_LIGHT,
  customSchemeTokens,
  isSchemeId,
  parseHex,
  schemeTokens,
  type SchemeId,
  type SchemeTokens,
} from "./colors";

export type ThemeMode = "system" | "light" | "dark";
export type FontFamilyId = "system" | "sans" | "serif";
export type LineSpacingId = "eng" | "normal" | "weit";
export type ColorSchemeId = SchemeId | "custom";

export interface AppearanceState {
  themeMode: ThemeMode;
  colorScheme: ColorSchemeId;
  customAccent: string | null;
  fontSize: number;
  fontFamily: FontFamilyId;
  lineSpacing: LineSpacingId;
}

export const APPEARANCE_DEFAULTS: AppearanceState = {
  themeMode: "system",
  colorScheme: "klassisch_gruen",
  customAccent: null,
  fontSize: 16,
  fontFamily: "system",
  lineSpacing: "normal",
};

export const FONT_SIZE_MIN = 14;
export const FONT_SIZE_MAX = 28;

/** Schrift-Stacks je Option (Linux-Systemschriften zuerst). */
export const FONT_STACKS: Record<FontFamilyId, string> = {
  system:
    'system-ui, "Noto Sans", "Liberation Sans", -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif',
  sans: '"Noto Sans", "Liberation Sans", "Helvetica Neue", Arial, sans-serif',
  serif: '"Noto Serif", "Liberation Serif", "DejaVu Serif", Georgia, "Times New Roman", serif',
};

/** Zeilenabstand-Faktoren: Eng / Normal / Weit. */
export const LINE_HEIGHTS: Record<LineSpacingId, number> = {
  eng: 1.45,
  normal: 1.65,
  weit: 1.9,
};

// --- Zustand ---------------------------------------------------------------

export const appearance = $state<AppearanceState>({ ...APPEARANCE_DEFAULTS });

/** System-Präferenz (dunkel); privat, gepflegt vom matchMedia-Listener. */
let systemDark = $state(false);

/** Tatsächlich aktiver Modus (System-Auflösung inklusive); modulprivat. */
const isDark = $derived(
  appearance.themeMode === "dark" ||
    (appearance.themeMode === "system" && systemDark),
);

/** Aktueller Dunkel-Modus (inkl. System-Auflösung) für Komponenten. */
export function isDarkMode(): boolean {
  return isDark;
}

// --- Adapter ---------------------------------------------------------------

export interface AppearanceAdapter {
  load(): Promise<Partial<AppearanceState>>;
  save(key: keyof AppearanceState, value: string | number | null): Promise<void>;
}

function tauriAdapter(): AppearanceAdapter {
  return {
    async load() {
      const s = await settingsGet();
      return {
        themeMode: s.themeMode,
        colorScheme: s.colorScheme,
        customAccent: s.customAccent,
        fontSize: s.fontSize,
        fontFamily: s.fontFamily,
        lineSpacing: s.lineSpacing,
      };
    },
    async save(key, value) {
      await settingsSet(key, value);
    },
  };
}

const LOCAL_KEY = "bnotes.appearance.v1";

function localAdapter(): AppearanceAdapter {
  const read = (): Partial<AppearanceState> => {
    try {
      const raw = localStorage.getItem(LOCAL_KEY);
      return raw ? (JSON.parse(raw) as Partial<AppearanceState>) : {};
    } catch {
      return {};
    }
  };
  return {
    async load() {
      return read();
    },
    async save(key, value) {
      try {
        const next = { ...read(), [key]: value };
        localStorage.setItem(LOCAL_KEY, JSON.stringify(next));
      } catch {
        // Speicher voll oder blockiert: Einstellungen bleiben für die
        // laufende Sitzung erhalten.
      }
    },
  };
}

// Modulprivat: Svelte-Runes erlauben kein exportiertes `let`, das neu
// zugewiesen wird. Externer Zugriff nur über setAppearanceAdapter/initTheme.
let appearanceAdapter: AppearanceAdapter = localAdapter();

export function setAppearanceAdapter(a: AppearanceAdapter): void {
  appearanceAdapter = a;
}

// --- Validierung -----------------------------------------------------------

/** Übernimmt nur gültige Werte; unbekannte Werte fallen auf Defaults zurück. */
function sanitize(input: Partial<AppearanceState>): Partial<AppearanceState> {
  const out: Partial<AppearanceState> = {};
  if (
    input.themeMode === "system" ||
    input.themeMode === "light" ||
    input.themeMode === "dark"
  ) {
    out.themeMode = input.themeMode;
  }
  if (
    typeof input.colorScheme === "string" &&
    (isSchemeId(input.colorScheme) || input.colorScheme === "custom")
  ) {
    out.colorScheme = input.colorScheme as ColorSchemeId;
  }
  if (input.customAccent === null || typeof input.customAccent === "string") {
    const hex = input.customAccent ? parseHex(input.customAccent) : null;
    out.customAccent = hex
      ? `#${hex.map((c) => c.toString(16).padStart(2, "0")).join("")}`
      : null;
  }
  if (
    typeof input.fontSize === "number" &&
    Number.isFinite(input.fontSize) &&
    input.fontSize >= FONT_SIZE_MIN &&
    input.fontSize <= FONT_SIZE_MAX
  ) {
    out.fontSize = Math.round(input.fontSize);
  }
  if (input.fontFamily === "system" || input.fontFamily === "sans" || input.fontFamily === "serif") {
    out.fontFamily = input.fontFamily;
  }
  if (input.lineSpacing === "eng" || input.lineSpacing === "normal" || input.lineSpacing === "weit") {
    out.lineSpacing = input.lineSpacing;
  }
  // custom ohne gültige Akzentfarbe → Klassisch Grün (Rust-Default).
  if (out.colorScheme === "custom" && !out.customAccent) {
    out.colorScheme = "klassisch_gruen";
    out.customAccent = null;
  }
  return out;
}

// --- Token-Berechnung ------------------------------------------------------

/** Hell/Dunkel-Token-Paare der aktuell gewählten Scheme-Quelle. */
export function currentTokenPair(): { light: SchemeTokens; dark: SchemeTokens } {
  if (
    appearance.colorScheme === "custom" &&
    appearance.customAccent &&
    parseHex(appearance.customAccent)
  ) {
    const custom = customSchemeTokens(appearance.customAccent);
    if (custom) return custom;
  }
  const id: SchemeId = isSchemeId(appearance.colorScheme)
    ? appearance.colorScheme
    : "klassisch_gruen";
  return schemeTokens(id);
}

// Nur Token mit Hex-Wert; die Kontrast-Zahlen (textOnPanel & Co.) sind
// Messwerte, keine CSS-Werte.
type HexTokenKey = Exclude<
  keyof SchemeTokens,
  "textOnPanel" | "mutedOnPanel" | "accentOnPanel"
>;

const TOKEN_CSS_NAMES: [HexTokenKey, string][] = [
  ["bg", "--bg"],
  ["panel", "--panel"],
  ["panel2", "--panel-2"],
  ["panel3", "--panel-3"],
  ["line", "--line"],
  ["lineStrong", "--line-strong"],
  ["text", "--text"],
  ["muted", "--muted"],
  ["faint", "--faint"],
  ["accent", "--accent"],
  ["accentDark", "--accent-dark"],
  ["accentSoft", "--accent-soft"],
  ["accentSoft2", "--accent-soft-2"],
  ["gold", "--gold"],
  ["goldLine", "--gold-line"],
  ["goldText", "--gold-text"],
  ["danger", "--danger"],
];

// --- Anwendung -------------------------------------------------------------

/** Rechnet die Tokens der aktuellen Einstellung aus und schreibt sie ins DOM. */
export function applyTheme(): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  const dark = isDark;
  const tokens = dark ? currentTokenPair().dark : currentTokenPair().light;
  for (const [key, cssName] of TOKEN_CSS_NAMES) {
    root.style.setProperty(cssName, tokens[key]);
  }
  root.style.setProperty("--on-accent", tokens.onAccent);
  root.style.setProperty("--accent-shadow", tokens.accentShadow);
  root.style.setProperty("--shadow", dark ? SHADOW_DARK : SHADOW_LIGHT);
  root.style.setProperty("--shadow-soft", dark ? SHADOW_SOFT_DARK : SHADOW_SOFT_LIGHT);
  root.classList.toggle("dark", dark);
  // Typografie (Task 4.4): sofort auf Notiz- und Bibeltext.
  root.style.setProperty("--content-font-size", `${appearance.fontSize}px`);
  // App-weite Schriftgröße (Issue #25): der Slider steuert die Root-Größe,
  // an der alle `rem`-Werte der App-Oberfläche skalieren.
  root.style.setProperty("--font-size", `${appearance.fontSize}px`);
  root.style.setProperty("--content-font-family", FONT_STACKS[appearance.fontFamily]);
  root.style.setProperty(
    "--content-line-height",
    String(LINE_HEIGHTS[appearance.lineSpacing]),
  );
}

// --- System-Präferenz (live) ----------------------------------------------

let watcherInstalled = false;

/** Vom matchMedia-Listener und Tests aufgerufen; aktualisiert live. */
export function applySystemPreference(matchesDark: boolean): void {
  systemDark = matchesDark;
  if (appearance.themeMode === "system") applyTheme();
}

function installSystemWatcher(): void {
  if (watcherInstalled) return;
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") return;
  watcherInstalled = true;
  const mq = window.matchMedia("(prefers-color-scheme: dark)");
  systemDark = mq.matches;
  mq.addEventListener("change", (e) => applySystemPreference(e.matches));
}

// --- Initialisierung -------------------------------------------------------

/**
 * Lädt gespeicherte Einstellungen (über den Adapter), wendet sie an und
 * verdrahtet den System-Listener. Ohne Adapter wird Tauri erkannt; im
 * Browser gilt localStorage als Persistenzquelle.
 */
export async function initTheme(adapter?: AppearanceAdapter): Promise<void> {
  if (adapter) {
    appearanceAdapter = adapter;
  } else if (await isTauri()) {
    appearanceAdapter = tauriAdapter();
  } else {
    appearanceAdapter = localAdapter();
  }
  try {
    const stored = sanitize(await appearanceAdapter.load());
    Object.assign(appearance, APPEARANCE_DEFAULTS, stored);
  } catch {
    Object.assign(appearance, APPEARANCE_DEFAULTS);
  }
  installSystemWatcher();
  applyTheme();
}

// --- Setter ----------------------------------------------------------------

function persist(key: keyof AppearanceState, value: string | number | null): void {
  void appearanceAdapter.save(key, value).catch(() => {
    // Persistenzfehler soll die laufenden Einstellungen nicht kippen.
  });
}

export function setThemeMode(mode: ThemeMode): void {
  appearance.themeMode = mode;
  applyTheme();
  persist("themeMode", mode);
}

export function setColorScheme(scheme: ColorSchemeId): void {
  appearance.colorScheme = scheme;
  applyTheme();
  persist("colorScheme", scheme);
}

/** Setzt die eigene Akzentfarbe und schaltet damit auf `custom`. */
export function setCustomAccent(hex: string | null): void {
  const parsed = hex ? parseHex(hex) : null;
  if (hex !== null && !parsed) return; // ungültige Eingaben verwerfen
  appearance.customAccent = parsed
    ? `#${parsed.map((c) => c.toString(16).padStart(2, "0")).join("")}`
    : null;
  appearance.colorScheme = "custom";
  applyTheme();
  persist("customAccent", appearance.customAccent);
  persist("colorScheme", "custom");
}

export function setFontSize(px: number): void {
  const clamped = Math.max(
    FONT_SIZE_MIN,
    Math.min(FONT_SIZE_MAX, Math.round(px)),
  );
  appearance.fontSize = clamped;
  applyTheme();
  persist("fontSize", clamped);
}

export function setFontFamily(family: FontFamilyId): void {
  appearance.fontFamily = family;
  applyTheme();
  persist("fontFamily", family);
}

export function setLineSpacing(spacing: LineSpacingId): void {
  appearance.lineSpacing = spacing;
  applyTheme();
  persist("lineSpacing", spacing);
}

/** Token des aktuell wirksamen Modus (für Tests und Vorschauen). */
export function activeTokens(): SchemeTokens {
  return isDark ? currentTokenPair().dark : currentTokenPair().light;
}

export { BASE_LIGHT, BASE_DARK };