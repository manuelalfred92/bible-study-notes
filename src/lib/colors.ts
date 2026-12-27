/**
 * Farbwerkzeuge für Task-Gruppe 4 (Darstellung und Farbschemata).
 *
 * Enthält die sechs klassischen Schemata als Hell/Dunkel-Token-Paare, die
 * deterministische Ableitung einer eigenen Akzentfarbe mit WCAG-AA-Klammern
 * (Text 4,5:1, Bedienelemente/Großtext 3:1, hell wie dunkel) sowie die
 * Srgb/XYZ/Lab/OKLCH-Rechenkette dafür.
 */

/** Ein vollständiges Set an CSS-Farbtoken für einen Modus. */
export interface SchemeTokens {
  bg: string;
  panel: string;
  panel2: string;
  panel3: string;
  line: string;
  lineStrong: string;
  text: string;
  muted: string;
  faint: string;
  accent: string;
  /** Zeichenfarbe auf weichen Akzentflächen (Pills, aktive Einträge). */
  accentDark: string;
  accentSoft: string;
  accentSoft2: string;
  gold: string;
  goldLine: string;
  goldText: string;
  danger: string;
  /** Zeichenfarbe auf vollen Akzentflächen (Buttons); gewählt, damit sie ≥ 4,5:1 erreicht. */
  onAccent: string;
  /** Kontrast von Text auf panel (muss ≥ 4,5 sein). */
  textOnPanel: number;
  /** Kontrast von muted auf panel (muss ≥ 4,5 sein). */
  mutedOnPanel: number;
  /** Kontrast von Akzent auf panel-Fläche (Bedienelemente/Großtext, muss ≥ 3 sein). */
  accentOnPanel: number;
  /** Schattierung mit Akzent-Tönung für primäre Buttons. */
  accentShadow: string;
}

/** ID eines klassischen Schemas (entspricht Rust `colorScheme`). */
export type SchemeId =
  | "klassisch_gruen"
  | "klassisch_blau"
  | "klassisch_rot"
  | "klassisch_gold"
  | "klassisch_violett"
  | "klassisch_anthrazit";

export const SCHEME_IDS: SchemeId[] = [
  "klassisch_gruen",
  "klassisch_blau",
  "klassisch_rot",
  "klassisch_gold",
  "klassisch_violett",
  "klassisch_anthrazit",
];

export function isSchemeId(value: string): value is SchemeId {
  return (SCHEME_IDS as string[]).includes(value);
}

/** Deutsche Anzeigename je Schema. */
export const SCHEME_NAMES: Record<SchemeId, string> = {
  klassisch_gruen: "Klassisch Grün",
  klassisch_blau: "Klassisch Blau",
  klassisch_rot: "Klassisch Rot",
  klassisch_gold: "Klassisch Gold",
  klassisch_violett: "Klassisch Violett",
  klassisch_anthrazit: "Klassisch Anthrazit",
};

/* ------------------------------------------------------------------ */
/* Basis-Token (neutral, schemaneutral) – Werte wie docs/mockups      */
/* ------------------------------------------------------------------ */

export interface BaseTokens {
  bg: string;
  panel: string;
  panel2: string;
  panel3: string;
  line: string;
  lineStrong: string;
  text: string;
  muted: string;
  faint: string;
  danger: string;
  gold: string;
  goldLine: string;
  goldText: string;
  onAccent: string;
}

export const BASE_LIGHT: BaseTokens = {
  bg: "#f2f1ec",
  panel: "#fffefa",
  panel2: "#f8f7f2",
  panel3: "#efeee8",
  line: "#e2dfd5",
  lineStrong: "#d6d2c6",
  text: "#1e2a24",
  muted: "#6d786f",
  faint: "#929b93",
  danger: "#b4553f",
  gold: "#fff6df",
  goldLine: "#ead8aa",
  goldText: "#8a6421",
  onAccent: "#ffffff",
};

export const BASE_DARK: BaseTokens = {
  bg: "#0f1310",
  panel: "#181d19",
  panel2: "#1c221d",
  panel3: "#242b25",
  line: "#2b332c",
  lineStrong: "#3a443c",
  text: "#e7ece8",
  muted: "#9aa69d",
  faint: "#748078",
  danger: "#d27a62",
  gold: "#2e2817",
  goldLine: "#4d4022",
  goldText: "#d8b46b",
  onAccent: "#ffffff",
};

/** weiche Schatten je Modus (wie docs/mockups common.css / dark.css). */
export const SHADOW_LIGHT =
  "0 1px 2px rgba(25, 35, 28, .05), 0 10px 28px rgba(25, 35, 28, .07)";
export const SHADOW_SOFT_LIGHT = "0 1px 2px rgba(25, 35, 28, .05)";
export const SHADOW_DARK =
  "0 1px 2px rgba(0, 0, 0, .3), 0 10px 28px rgba(0, 0, 0, .28)";
export const SHADOW_SOFT_DARK = "0 1px 2px rgba(0, 0, 0, .25)";

/** Akzent-getönte Button-Schattierung aus einer Akzentfarbe. */
export function accentShadow(hex: string, dark = false): string {
  const rgb = parseHex(hex) ?? [47, 107, 79];
  if (dark) return "0 3px 10px rgba(0, 0, 0, .35)";
  return `0 3px 10px rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, .22)`;
}

/**
 * Mini-Vorschau-Paletten der sechs klassischen Schemata (wie die
 * `--sp-*`-Werte in docs/mockups/colors-settings.html).
 */
export interface SchemePreview {
  bg: string;
  side: string;
  accent: string;
  text: string;
  muted: string;
}

export const SCHEME_PREVIEWS: Record<SchemeId, SchemePreview> = {
  klassisch_gruen: { bg: "#fffefa", side: "#eef2ec", accent: "#2f6b4f", text: "#1e2a24", muted: "#d2dad3" },
  klassisch_blau: { bg: "#fbfcfe", side: "#edf2f8", accent: "#2f5f8f", text: "#1c2836", muted: "#d3dce6" },
  klassisch_rot: { bg: "#fffbfa", side: "#f8eded", accent: "#9a3f3f", text: "#2c1d1d", muted: "#e6d5d5" },
  klassisch_gold: { bg: "#fdf9ef", side: "#f5efe0", accent: "#8a6421", text: "#2d2618", muted: "#e5dcc4" },
  klassisch_violett: { bg: "#fbfaff", side: "#f0edf8", accent: "#5d4a86", text: "#231d31", muted: "#dcd6e9" },
  klassisch_anthrazit: { bg: "#fbfbfa", side: "#eeefed", accent: "#465049", text: "#202724", muted: "#d8dcd9" },
};

/* ------------------------------------------------------------------ */
/* Farbmathematik                                                      */
/* ------------------------------------------------------------------ */

/** #rgb oder #rrggbb (case-insensitive); sonst null. */
export function parseHex(input: string): [number, number, number] | null {
  const m = /^#?([0-9a-fA-F]{6})$/.exec(input.trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export function toHex(r: number, g: number, b: number): string {
  const c = (v: number) =>
    Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, "0");
  return `#${c(r)}${c(g)}${c(b)}`;
}

function channel(c: number): number {
  const s = c / 255;
  return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}

/** Relative Luminanz nach WCAG 2.x. */
export function luminance(r: number, g: number, b: number): number {
  return (
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
  );
}

/** WCAG-Kontrastverhältnis zweier RGB-Werte (1..21). */
export function contrastRatio(
  rgb1: [number, number, number],
  rgb2: [number, number, number],
): number {
  const l1 = luminance(...rgb1);
  const l2 = luminance(...rgb2);
  const hi = Math.max(l1, l2);
  const lo = Math.min(l1, l2);
  return (hi + 0.05) / (lo + 0.05);
}

export function hexContrast(hex1: string, hex2: string): number {
  const a = parseHex(hex1);
  const b = parseHex(hex2);
  if (!a || !b) throw new Error("Ungültiger Hex-Farbwert");
  return contrastRatio(a, b);
}

function linearize(c: number): number {
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}

function invertLinear(c: number): number {
  return c <= 0.0031308 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055;
}

/** sRGB → XYZ (D65). */
export function srgbToXyz(r: number, g: number, b: number): [number, number, number] {
  const R = linearize(r / 255);
  const G = linearize(g / 255);
  const B = linearize(b / 255);
  return [
    0.4124564 * R + 0.3575761 * G + 0.1804375 * B,
    0.2126729 * R + 0.7151522 * G + 0.072175 * B,
    0.0193339 * R + 0.119192 * G + 0.9503041 * B,
  ];
}

/** XYZ → sRGB (D65), Werte in 0..255. */
export function xyzToSrgb(x: number, y: number, z: number): [number, number, number] {
  const R = invertLinear(3.2404542 * x - 1.5371385 * y - 0.4985314 * z);
  const G = invertLinear(-0.969266 * x + 1.8760108 * y + 0.041556 * z);
  const B = invertLinear(0.0556434 * x - 0.2040259 * y + 1.0572252 * z);
  return [R * 255, G * 255, B * 255];
}

const XYZ_WHITE: [number, number, number] = [0.95047, 1.0, 1.08883];

function fLab(t: number): number {
  return t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116;
}

/** sRGB → CIE-Lab (D65). */
export function srgbToLab(r: number, g: number, b: number): [number, number, number] {
  const [x, y, z] = srgbToXyz(r, g, b);
  const fx = fLab(x / XYZ_WHITE[0]);
  const fy = fLab(y / XYZ_WHITE[1]);
  const fz = fLab(z / XYZ_WHITE[2]);
  return [116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz)];
}

/** CIE-Lab → sRGB (D65), Werte 0..255. */
export function labToSrgb(L: number, a: number, bb: number): [number, number, number] {
  const fy = (L + 16) / 116;
  const fx = fy + a / 500;
  const fz = fy - bb / 200;
  const inv = (t: number) => {
    const t3 = t * t * t;
    return t3 > 0.008856 ? t3 : (t - 16 / 116) / 7.787;
  };
  const x = inv(fx) * XYZ_WHITE[0];
  const y = inv(fy) * XYZ_WHITE[1];
  const z = inv(fz) * XYZ_WHITE[2];
  return xyzToSrgb(x, y, z);
}

/** Lab → OKLCH (Björn Ottosson): Lab → lineares sRGB → LMS → OKLab → Polarkoordinaten. */
export function labToOklch(L: number, a: number, b: number): [number, number, number] {
  const [r, g, bb] = labToSrgb(L, a, b);
  return srgbToOklch(r, g, bb);
}

/** sRGB (0..255) → OKLCH. */
export function srgbToOklch(r: number, g: number, b: number): [number, number, number] {
  const R = linearize(r / 255);
  const G = linearize(g / 255);
  const B = linearize(b / 255);
  const l = 0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B;
  const m = 0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B;
  const s = 0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B;
  const l_ = Math.cbrt(l);
  const m_ = Math.cbrt(m);
  const s_ = Math.cbrt(s);
  const L2 = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
  const a2 = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
  const b2 = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;
  const C = Math.hypot(a2, b2);
  let h = Math.atan2(b2, a2);
  if (h < 0) h += 2 * Math.PI;
  return [L2, C, h];
}

/** OKLCH → sRGB, Werte 0..255 (kanalweise geklammert). */
export function oklchToSrgb(L: number, C: number, h: number): [number, number, number] {
  const a = C * Math.cos(h);
  const b = C * Math.sin(h);
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = L - 0.0894841775 * a - 1.291485548 * b;
  const Lms = l_ * l_ * l_;
  const Mms = m_ * m_ * m_;
  const Sms = s_ * s_ * s_;
  const r = 4.0767416621 * Lms - 3.3077115913 * Mms + 0.2309699292 * Sms;
  const g = -1.2684380046 * Lms + 2.6097574011 * Mms - 0.3413193965 * Sms;
  const b2 = -0.0041960863 * Lms - 0.7034186147 * Mms + 1.707614701 * Sms;
  return [
    Math.max(0, Math.min(255, invertLinear(r) * 255)),
    Math.max(0, Math.min(255, invertLinear(g) * 255)),
    Math.max(0, Math.min(255, invertLinear(b2) * 255)),
  ];
}

/* ------------------------------------------------------------------ */
/* HSV (Farbraum des Pickers)                                         */
/* ------------------------------------------------------------------ */

/** HSV (h 0–360, s/v 0–1) → Hex. */
export function hsvToHex(h: number, s: number, v: number): string {
  const c = v * s;
  const hp = ((h % 360) + 360) % 360 / 60;
  const x = c * (1 - Math.abs((hp % 2) - 1));
  const m = v - c;
  let r = 0, g = 0, b = 0;
  if (hp < 1) [r, g, b] = [c, x, 0];
  else if (hp < 2) [r, g, b] = [x, c, 0];
  else if (hp < 3) [r, g, b] = [0, c, x];
  else if (hp < 4) [r, g, b] = [0, x, c];
  else if (hp < 5) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return toHex((r + m) * 255, (g + m) * 255, (b + m) * 255);
}

/** Hex → HSV (h 0–360, s/v 0–1); ungültiger Wert → null. */
export function hexToHsv(input: string): { h: number; s: number; v: number } | null {
  const rgb = parseHex(input);
  if (!rgb) return null;
  const [r, g, b] = rgb.map((c) => c / 255) as [number, number, number];
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const d = max - min;
  const v = max;
  const s = max === 0 ? 0 : d / max;
  let h = 0;
  if (d !== 0) {
    if (max === r) h = ((g - b) / d) % 6;
    else if (max === g) h = (b - r) / d + 2;
    else h = (r - g) / d + 4;
    h *= 60;
    if (h < 0) h += 360;
  }
  return { h, s, v };
}

/* ------------------------------------------------------------------ */
/* Schemata: Akzent-Zahlen pro Schema, Rest aus Basis + Abgeleitetem   */
/* ------------------------------------------------------------------ */

/** Akzentfarbe (Hell) und Akzent-Zeichenfarbe (Dunkel) je klassischem Schema. */
export const SCHEME_ACCENTS: Record<
  SchemeId,
  { light: string; darkAccent: string; darkSoft: string; darkSoft2: string }
> = {
  klassisch_gruen: {
    light: "#2f6b4f",
    darkAccent: "#3f8f68",
    darkSoft: "#21382b",
    darkSoft2: "#294635",
  },
  klassisch_blau: {
    light: "#2f5f8f",
    darkAccent: "#4a86bd",
    darkSoft: "#1e2c3c",
    darkSoft2: "#263a50",
  },
  klassisch_rot: {
    light: "#9a3f3f",
    darkAccent: "#c05f5f",
    darkSoft: "#3a2323",
    darkSoft2: "#4a2d2d",
  },
  klassisch_gold: {
    light: "#8a6421",
    darkAccent: "#b98a3a",
    darkSoft: "#332a17",
    darkSoft2: "#42371f",
  },
  klassisch_violett: {
    light: "#5d4a86",
    darkAccent: "#8a72b8",
    darkSoft: "#2a2438",
    darkSoft2: "#352e48",
  },
  klassisch_anthrazit: {
    light: "#465049",
    darkAccent: "#7d8a80",
    darkSoft: "#252b27",
    darkSoft2: "#2f3731",
  },
};

/**
 * Wählt die Beschriftungsfarbe für volle Akzentflächen (Buttons) und zieht
 * den Akzent notfalls nach, damit sie ≥ 4,5:1 erreicht: hellere Akzente
 * bekommen fast schwarze, dunklere weiße Beschriftung. Für die aktuellen
 * Werte greift die Nachjustierung nur bei Dunkel-Rot (#c05f5f).
 */
function accentWithLabel(accentHex: string): { accent: string; onAccent: string } {
  const cWhite = hexContrast("#ffffff", accentHex);
  const cDark = hexContrast("#0f1310", accentHex);
  if (cDark >= cWhite) {
    return cDark >= 4.5
      ? { accent: accentHex, onAccent: "#0f1310" }
      : { accent: lightenToContrast(accentHex, "#0f1310", 4.5), onAccent: "#0f1310" };
  }
  return cWhite >= 4.5
    ? { accent: accentHex, onAccent: "#ffffff" }
    : { accent: darkenToContrast(accentHex, "#ffffff", 4.5), onAccent: "#ffffff" };
}

/** Hell-Modus-Token eines Schemas: Basis + abgeleiteter Akzent. */
function lightScheme(inputAccent: string): SchemeTokens {
  const { accent, onAccent } = accentWithLabel(inputAccent);
  const accentSoft = mixHex(accent, BASE_LIGHT.panel, 0.12);
  return {
    ...BASE_LIGHT,
    onAccent,
    accent,
    // Zeichenfarbe auf weichen hellen Flächen (Pills, aktive Einträge):
    // gedunkelt, bis sie auf der Soft-Fläche ≥ 7:1 erreicht. Das entspricht
    // der Mockup-Hierarchie (#24533d auf #e4efe7 ≈ 7,5:1) und liegt weit
    // über der AA-Anforderung von 4,5:1.
    accentDark: darkenToContrast(accent, accentSoft, 7),
    accentSoft,
    accentSoft2: mixHex(accent, BASE_LIGHT.panel, 0.2),
    textOnPanel: hexContrast(BASE_LIGHT.text, BASE_LIGHT.panel),
    mutedOnPanel: hexContrast(BASE_LIGHT.muted, BASE_LIGHT.panel),
    accentOnPanel: hexContrast(accent, BASE_LIGHT.panel),
    accentShadow: accentShadow(accent),
  };
}

/**
 * Lightened-Variante einer Farbe: hebt L in OKLCH an, bis der Kontrast
 * gegen `refHex` das Ziel erreicht (für Zeichenfarben auf weichen Flächen).
 */
function lightenToContrast(hex: string, refHex: string, target: number): string {
  const rgb = parseHex(hex)!;
  const ref = parseHex(refHex)!;
  const [L, C, h] = labToOklch(...srgbToLab(...rgb));
  let l = L;
  for (let s = 0; s < 400; s++) {
    if (contrastRatio(parseHex(toHex(...oklchToSrgb(l, C, h)))!, ref) >= target) {
      return toHex(...oklchToSrgb(l, C, h));
    }
    l += 0.0025;
    if (l >= 1) return toHex(...oklchToSrgb(1, C, h));
  }
  return hex;
}

/** Dunkel-Modus-Token eines Schemas. */
function darkScheme(
  darkAccentInput: string,
  darkSoft: string,
  darkSoft2: string,
): SchemeTokens {
  const { accent: darkAccent, onAccent } = accentWithLabel(darkAccentInput);
  // Zeichenfarbe auf weichen Flächen (Pills): aufgehellt, bis sie auf der
  // dunklen Soft-Fläche ≥ 7:1 erreicht (Mockup dark.css: #93d2b0 auf
  // #21382b ≈ 7,3:1). Gegen das noch dunklere Panel ist der Kontrast
  // dann automatisch höher.
  const accentText = lightenToContrast(darkAccent, darkSoft, 7);
  return {
    ...BASE_DARK,
    accent: darkAccent,
    accentDark: accentText,
    accentSoft: darkSoft,
    accentSoft2: darkSoft2,
    onAccent,
    textOnPanel: hexContrast(BASE_DARK.text, BASE_DARK.panel),
    mutedOnPanel: hexContrast(BASE_DARK.muted, BASE_DARK.panel),
    accentOnPanel: hexContrast(darkAccent, BASE_DARK.panel),
    accentShadow: accentShadow(darkAccent, true),
  };
}

/** Mischen zweier Hex-Farben (t = Anteil der ersten Farbe). */
export function mixHex(a: string, b: string, t: number): string {
  const pa = parseHex(a)!;
  const pb = parseHex(b)!;
  return toHex(
    pa[0] * t + pb[0] * (1 - t),
    pa[1] * t + pb[1] * (1 - t),
    pa[2] * t + pb[2] * (1 - t),
  );
}

/** Hell/Dunkel-Token eines klassischen Schemas. */
export function schemeTokens(id: SchemeId): { light: SchemeTokens; dark: SchemeTokens } {
  const a = SCHEME_ACCENTS[id];
  return { light: lightScheme(a.light), dark: darkScheme(a.darkAccent, a.darkSoft, a.darkSoft2) };
}

/**
 * Mini-Vorschau-Palette eines Schemas je Modus (Settings-Karten, Task 4.2).
 * Hell sind die exakten Mockup-Werte (`--sp-*` aus colors-settings.html);
 * Dunkel wird aus den Dunkel-Token abgeleitet: Panel-Grund, akzentgetönte
 * Streifen und der Dunkle-Akzent selbst.
 */
export function schemePreview(id: SchemeId, dark: boolean): SchemePreview {
  if (!dark) return SCHEME_PREVIEWS[id];
  const t = schemeTokens(id).dark;
  return {
    bg: t.panel,
    side: mixHex(t.panel, t.accent, 0.1),
    accent: t.accent,
    text: t.text,
    muted: mixHex(t.panel, t.accent, 0.24),
  };
}

/* ------------------------------------------------------------------ */
/* Eigene Akzentfarbe: Hell + Dunkel deterministisch ableiten          */
/* ------------------------------------------------------------------ */

export interface DerivedAccent {
  /** Akzent im Hell-Modus (≥ 4,5:1 auf panelHell). */
  light: string;
  /** Akzent im Dunkel-Modus (≥ 4,5:1 auf panelDunkel). */
  dark: string;
  /** Soft-Flächen Hell/Dunkel. */
  lightSoft: string;
  lightSoft2: string;
  darkSoft: string;
  darkSoft2: string;
}

/**
 * Leitet aus einer Wunsch-Akzentfarbe (beliebiger Wert, z. B. #2F7D86) die
 * Hell- und Dunkel-Varianten ab. Die Ableitung ist deterministisch und
 * klammert auf WCAG AA: Hell erreicht ≥ 4,5:1 gegen die helle Panel-Fläche
 * (der Akzent erscheint als Text/Icon auf panel), Dunkel ≥ 4,5:1 gegen die
 * dunkle Panel-Fläche. Die Button-Beschriftung wählt customSchemeTokens
 * passend (weiß oder fast schwarz), deshalb wird für den dunklen Akzent keine
 * feste Beschriftungsfarbe verlangt – beides gleichzeitig ist unmöglich.
 */
export function deriveAccent(input: string): DerivedAccent | null {
  const rgb = parseHex(input);
  if (!rgb) return null;
  const [L, C, h] = labToOklch(...srgbToLab(...rgb));

  // Hell: Akzent wird gedunkelt, bis er auf der hellen Panel-Fläche
  // ≥ 4,5:1 erreicht. (Gegen dunklen Text zu dunkeln würde den Kontrast
  // nur senken, daher Ziel panel und nicht text.)
  const lightPanel = parseHex(BASE_LIGHT.panel)!;
  let lightL = L;
  let lightHex = toHex(...oklchToSrgb(lightL, C, h));
  // 400 Schritte × 0,0025 decken den kompletten L-Bereich 0..1 ab.
  for (let s = 0; s < 400; s++) {
    if (contrastRatio(parseHex(lightHex)!, lightPanel) >= 4.5) break;
    lightL -= 0.0025;
    if (lightL <= 0) { lightL = 0; break; }
    lightHex = toHex(...oklchToSrgb(lightL, C, h));
  }

  // Dunkel: Akzent wird aufgehellt, bis er auf der dunklen Panel-Fläche
  // ≥ 4,5:1 erreicht.
  const darkPanel = parseHex(BASE_DARK.panel)!;
  let darkL = L;
  let darkHex = toHex(...oklchToSrgb(darkL, C, h));
  for (let s = 0; s < 400; s++) {
    if (contrastRatio(parseHex(darkHex)!, darkPanel) >= 4.5) break;
    darkL += 0.0025;
    if (darkL >= 1) { darkL = 1; break; }
    darkHex = toHex(...oklchToSrgb(darkL, C, h));
  }

  return {
    light: lightHex,
    dark: darkHex,
    lightSoft: mixHex(lightHex, BASE_LIGHT.panel, 0.12),
    lightSoft2: mixHex(lightHex, BASE_LIGHT.panel, 0.2),
    darkSoft: mixHex(darkHex, BASE_DARK.panel, 0.14),
    darkSoft2: mixHex(darkHex, BASE_DARK.panel, 0.24),
  };
}

/**
 * Gedunkelte Variante: senkt L in OKLCH ab, bis der Kontrast gegen `refHex`
 * das Ziel erreicht (Zeichenfarben auf hellen weichen Flächen).
 */
function darkenToContrast(hex: string, refHex: string, target: number): string {
  const rgb = parseHex(hex)!;
  const ref = parseHex(refHex)!;
  const [L, C, h] = labToOklch(...srgbToLab(...rgb));
  let l = L;
  for (let s = 0; s < 400; s++) {
    if (contrastRatio(parseHex(toHex(...oklchToSrgb(l, C, h)))!, ref) >= target) {
      return toHex(...oklchToSrgb(l, C, h));
    }
    l -= 0.0025;
    if (l <= 0) return toHex(...oklchToSrgb(0, C, h));
  }
  return hex;
}

/** Vollständige Token-Paare für `custom`-Schema mit eigener Akzentfarbe. */
export function customSchemeTokens(accentHex: string): {
  light: SchemeTokens;
  dark: SchemeTokens;
} | null {
  const derived = deriveAccent(accentHex);
  if (!derived) return null;
  const light: SchemeTokens = {
    ...BASE_LIGHT,
    accent: derived.light,
    // Zeichenfarbe auf weichen hellen Flächen: gedunkelt bis ≥ 7:1 auf der
    // Soft-Fläche (wie lightScheme für die klassischen Schemata).
    accentDark: darkenToContrast(derived.light, derived.lightSoft, 7),
    accentSoft: derived.lightSoft,
    accentSoft2: derived.lightSoft2,
    textOnPanel: hexContrast(BASE_LIGHT.text, BASE_LIGHT.panel),
    mutedOnPanel: hexContrast(BASE_LIGHT.muted, BASE_LIGHT.panel),
    accentOnPanel: hexContrast(derived.light, BASE_LIGHT.panel),
    accentShadow: accentShadow(derived.light),
  };
  const { accent: darkAcc, onAccent } = accentWithLabel(derived.dark);
  const dark: SchemeTokens = {
    ...BASE_DARK,
    accent: darkAcc,
    accentDark: lightenToContrast(darkAcc, derived.darkSoft, 7),
    accentSoft: derived.darkSoft,
    accentSoft2: derived.darkSoft2,
    onAccent,
    textOnPanel: hexContrast(BASE_DARK.text, BASE_DARK.panel),
    mutedOnPanel: hexContrast(BASE_DARK.muted, BASE_DARK.panel),
    accentOnPanel: hexContrast(darkAcc, BASE_DARK.panel),
    accentShadow: accentShadow(darkAcc, true),
  };
  return { light, dark };
}