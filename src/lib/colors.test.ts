import { describe, expect, it } from "vitest";
import {
  BASE_DARK,
  BASE_LIGHT,
  SCHEME_IDS,
  SCHEME_NAMES,
  SCHEME_PREVIEWS,
  customSchemeTokens,
  deriveAccent,
  hexContrast,
  parseHex,
  schemePreview,
  schemeTokens,
} from "./colors";

/**
 * WCAG-Prüfungen der Schemata und der Akzent-Ableitung (Task 4.2/4.3).
 * Schwellen nach openspec …/specs/appearance/spec.md: Text ≥ 4,5:1,
 * Bedienelemente/Großtext ≥ 3:1.
 */

const TEXT_MIN = 4.5;
const CONTROL_MIN = 3;

describe("klassische Schemata (Task 4.2)", () => {
  it("deckt die sechs erwarteten Schemata mit deutschen Namen ab", () => {
    expect(SCHEME_IDS).toEqual([
      "klassisch_gruen",
      "klassisch_blau",
      "klassisch_rot",
      "klassisch_gold",
      "klassisch_violett",
      "klassisch_anthrazit",
    ]);
    for (const id of SCHEME_IDS) {
      expect(SCHEME_NAMES[id]).toMatch(/^Klassisch /);
    }
  });

  it.each(SCHEME_IDS)("%s erfüllt die Kontrastziele in beiden Modi", (id) => {
    const { light, dark } = schemeTokens(id);

    // Hell: Akzent erscheint als Text/Icon auf panel → ≥ 4,5:1.
    expect(light.textOnPanel).toBeGreaterThanOrEqual(TEXT_MIN);
    expect(light.mutedOnPanel).toBeGreaterThanOrEqual(TEXT_MIN);
    expect(light.accentOnPanel).toBeGreaterThanOrEqual(TEXT_MIN);
    // Zeichenfarbe auf weicher Akzentfläche (AA-Text, Mockup-Hierarchie ~7:1).
    expect(hexContrast(light.accentDark, light.accentSoft)).toBeGreaterThanOrEqual(TEXT_MIN);
    // Button-Beschriftung auf vollem Akzent.
    expect(hexContrast(light.onAccent, light.accent)).toBeGreaterThanOrEqual(TEXT_MIN);

    // Dunkel: Akzent als Füllung/Steuerung → ≥ 3:1 genügt für Bedienelemente.
    expect(dark.textOnPanel).toBeGreaterThanOrEqual(TEXT_MIN);
    expect(dark.mutedOnPanel).toBeGreaterThanOrEqual(TEXT_MIN);
    expect(dark.accentOnPanel).toBeGreaterThanOrEqual(CONTROL_MIN);
    expect(hexContrast(dark.accentDark, dark.accentSoft)).toBeGreaterThanOrEqual(TEXT_MIN);
    expect(hexContrast(dark.onAccent, dark.accent)).toBeGreaterThanOrEqual(TEXT_MIN);
  });

  // „Weiterlesen"-Karte (address-user-feedback 5.2): Verlauf accent →
  // accentDark, Schrift in onAccent — beide Endpunkte tragen AA-Text.
  it.each(SCHEME_IDS)("%s: Continue-Card-Gradient bleibt in beiden Modi lesbar", (id) => {
    const { light, dark } = schemeTokens(id);
    expect(hexContrast(light.onAccent, light.accentDark)).toBeGreaterThanOrEqual(TEXT_MIN);
    expect(hexContrast(dark.onAccent, dark.accentDark)).toBeGreaterThanOrEqual(TEXT_MIN);
  });

  it.each(SCHEME_IDS)("%s liefert gültige Hex-Werte in allen Token", (id) => {
    for (const tokens of [schemeTokens(id).light, schemeTokens(id).dark]) {
      for (const hex of [
        tokens.accent,
        tokens.accentDark,
        tokens.accentSoft,
        tokens.accentSoft2,
        tokens.onAccent,
      ]) {
        expect(parseHex(hex), `${hex} in ${id}`).not.toBeNull();
      }
    }
  });

  it("Mini-Vorschau: Hell entspricht den Mockup-Werten, Dunkel den Dunkel-Token", () => {
    for (const id of SCHEME_IDS) {
      const lightPreview = schemePreview(id, false);
      expect(lightPreview).toEqual(SCHEME_PREVIEWS[id]);

      const darkPreview = schemePreview(id, true);
      const dark = schemeTokens(id).dark;
      expect(darkPreview.bg).toBe(dark.panel);
      expect(darkPreview.accent).toBe(dark.accent);
      expect(darkPreview.text).toBe(dark.text);
      for (const hex of [darkPreview.bg, darkPreview.side, darkPreview.accent, darkPreview.text, darkPreview.muted]) {
        expect(parseHex(hex), `dark preview ${id}`).not.toBeNull();
      }
    }
  });
});

describe("Ableitung eigener Akzentfarben (Task 4.3)", () => {
  it.each(["#2f7d86", "#9a3f3f", "#ffcc00", "#00ff00", "#3f8f68", "#123456"])(
    "%s wird deterministisch abgeleitet und erfüllt AA in beiden Modi",
    (hex) => {
      const first = deriveAccent(hex);
      const second = deriveAccent(hex);
      expect(first).not.toBeNull();
      expect(first).toEqual(second);
      if (!first) return;
      // Hell: Akzent als Text auf hellem Panel.
      expect(hexContrast(first.light, BASE_LIGHT.panel)).toBeGreaterThanOrEqual(TEXT_MIN);
      // Dunkel: Akzent auf dunklem Panel (Spec: ≥ 4,5 für den abgeleiteten Wert).
      expect(hexContrast(first.dark, BASE_DARK.panel)).toBeGreaterThanOrEqual(TEXT_MIN);

      const custom = customSchemeTokens(hex);
      expect(custom).not.toBeNull();
      if (!custom) return;
      expect(hexContrast(custom.light.onAccent, custom.light.accent)).toBeGreaterThanOrEqual(TEXT_MIN);
      expect(hexContrast(custom.dark.onAccent, custom.dark.accent)).toBeGreaterThanOrEqual(TEXT_MIN);
      expect(hexContrast(custom.light.accentDark, custom.light.accentSoft)).toBeGreaterThanOrEqual(TEXT_MIN);
      expect(hexContrast(custom.dark.accentDark, custom.dark.accentSoft)).toBeGreaterThanOrEqual(TEXT_MIN);
    },
  );

  it("Randfarben Schwarz/Weiß erreichen ihre Ziele (Regression: Loop-Cap)", () => {
    for (const hex of ["#000000", "#ffffff"]) {
      const derived = deriveAccent(hex);
      expect(derived).not.toBeNull();
      if (!derived) continue;
      expect(hexContrast(derived.light, BASE_LIGHT.panel)).toBeGreaterThanOrEqual(TEXT_MIN);
      expect(hexContrast(derived.dark, BASE_DARK.panel)).toBeGreaterThanOrEqual(TEXT_MIN);
      const custom = customSchemeTokens(hex);
      expect(custom).not.toBeNull();
      if (!custom) continue;
      expect(hexContrast(custom.light.onAccent, custom.light.accent)).toBeGreaterThanOrEqual(TEXT_MIN);
      expect(hexContrast(custom.dark.onAccent, custom.dark.accent)).toBeGreaterThanOrEqual(TEXT_MIN);
    }
  });

  it("customSchemeTokens('@2f7d86') erreicht Panel-Kontrast ≥ 4,5 in beiden Modi", () => {
    const custom = customSchemeTokens("#2f7d86");
    expect(custom).not.toBeNull();
    if (!custom) return;
    expect(hexContrast(custom.light.accent, BASE_LIGHT.panel)).toBeGreaterThanOrEqual(TEXT_MIN);
    expect(hexContrast(custom.dark.accent, BASE_DARK.panel)).toBeGreaterThanOrEqual(TEXT_MIN);
  });

  it.each(["", "#xyz", "#12345", "#1234567", "rot", "#2f7d86x"])(
    "lehnt ungültige Eingabe %j ab",
    (input) => {
      expect(deriveAccent(input)).toBeNull();
      expect(customSchemeTokens(input)).toBeNull();
    },
  );
});