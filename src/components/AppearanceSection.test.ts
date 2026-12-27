import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import AppearanceSection from "./AppearanceSection.svelte";
import appearanceSrc from "./AppearanceSection.svelte?raw";
import {
  appearance,
  initTheme,
  type AppearanceAdapter,
  type AppearanceState,
} from "../lib/theme.svelte";
import { customSchemeTokens, schemeTokens } from "../lib/colors";

/**
 * Darstellungseinstellungen (Task 4.1–4.4): Design-Modus, Schemata,
 * eigener Akzent und Schrift werden bedient, angewendet und persistiert.
 * Die Zustandsprüfung erfolgt am modulglobalen `appearance` plus DOM-Token.
 */

function memAdapter(
  initial: Partial<AppearanceState> = {},
): AppearanceAdapter & { store: Record<string, unknown> } {
  const store: Record<string, unknown> = { ...initial };
  return {
    store,
    async load() {
      return { ...store } as Partial<AppearanceState>;
    },
    async save(key, value) {
      store[key] = value;
    },
  };
}

const root = document.documentElement;

/** Wartet einen Makrotask, damit fire-and-forget-Saves abgeschlossen sind. */
function flush(): Promise<void> {
  return new Promise((r) => setTimeout(r, 0));
}

let adapter: ReturnType<typeof memAdapter>;

beforeEach(async () => {
  adapter = memAdapter();
  await initTheme(adapter);
});

afterEach(() => {
  cleanup();
  root.removeAttribute("style");
  root.classList.remove("dark");
});

describe("AppearanceSection", () => {
  it("zeigt die drei Gruppen im Standardzustand", () => {
    render(AppearanceSection);
    expect(screen.getByText("Darstellung")).toBeTruthy();
    expect(screen.getByText("Erscheinungsbild")).toBeTruthy();
    expect(screen.getByText("Klassische Farben")).toBeTruthy();
    expect(screen.getByText("Schrift")).toBeTruthy();
    // Default: System-Modus, Klassisch Grün aktiv.
    expect(
      screen.getByTestId("theme-mode-system").getAttribute("aria-checked"),
    ).toBe("true");
    expect(
      screen.getByTestId("scheme-card-klassisch_gruen").getAttribute("aria-pressed"),
    ).toBe("true");
    expect(screen.getByTestId("scheme-check-klassisch_gruen")).toBeTruthy();
    // Ohne eigene Farbe zeigt der Eintrag den Beispielwert des Mockups.
    expect(screen.getByTestId("own-color-hex").textContent).toBe("#2F7D86");
  });

  it("deckt sechs klassische Schemata mit Mini-Vorschau ab", () => {
    render(AppearanceSection);
    const grid = screen.getByTestId("scheme-grid");
    expect(grid.querySelectorAll("button")).toHaveLength(6);
    for (const id of [
      "klassisch_gruen",
      "klassisch_blau",
      "klassisch_rot",
      "klassisch_gold",
      "klassisch_violett",
      "klassisch_anthrazit",
    ]) {
      expect(screen.getByTestId(`scheme-card-${id}`)).toBeTruthy();
    }
  });

  it("Dunkel-Modus schaltet Token und dark-Klasse sofort um", async () => {
    render(AppearanceSection);
    await fireEvent.click(screen.getByTestId("theme-mode-dark"));
    expect(appearance.themeMode).toBe("dark");
    expect(root.classList.contains("dark")).toBe(true);
    expect(root.style.getPropertyValue("--accent")).toBe(
      schemeTokens("klassisch_gruen").dark.accent,
    );
    expect(
      screen.getByTestId("theme-mode-dark").getAttribute("aria-checked"),
    ).toBe("true");
    expect(
      screen.getByTestId("theme-mode-system").getAttribute("aria-checked"),
    ).toBe("false");
    await flush();
    expect(adapter.store.themeMode).toBe("dark");
  });

  it("Schemakarte wählt das Schema, markiert es und persistiert", async () => {
    render(AppearanceSection);
    await fireEvent.click(screen.getByTestId("scheme-card-klassisch_blau"));
    expect(appearance.colorScheme).toBe("klassisch_blau");
    expect(root.style.getPropertyValue("--accent")).toBe(
      schemeTokens("klassisch_blau").light.accent,
    );
    expect(screen.getByTestId("scheme-check-klassisch_blau")).toBeTruthy();
    expect(screen.queryByTestId("scheme-check-klassisch_gruen")).toBeNull();
    await flush();
    expect(adapter.store.colorScheme).toBe("klassisch_blau");
  });

  it("Abbrechen im Farbwähler lässt die Einstellungen unverändert", async () => {
    render(AppearanceSection);
    await fireEvent.click(screen.getByTestId("own-color-open"));
    expect(screen.getByTestId("accent-picker")).toBeTruthy();
    await fireEvent.click(screen.getByTestId("picker-cancel"));
    expect(screen.queryByTestId("accent-picker")).toBeNull();
    expect(appearance.colorScheme).toBe("klassisch_gruen");
    expect(appearance.customAccent).toBeNull();
  });

  it("Übernehmen setzt den eigenen Akzent und schaltet auf custom", async () => {
    render(AppearanceSection);
    await fireEvent.click(screen.getByTestId("own-color-open"));
    await fireEvent.click(screen.getByLabelText("Farbe #9a3f3f wählen"));
    await fireEvent.click(screen.getByTestId("picker-apply"));
    // Sheet geschlossen, Schema custom, Akzent normiert.
    expect(screen.queryByTestId("accent-picker")).toBeNull();
    expect(appearance.colorScheme).toBe("custom");
    expect(appearance.customAccent).toBe("#9a3f3f");
    expect(screen.getByTestId("own-color-hex").textContent).toBe("#9A3F3F");
    // Abgeleitete Akzentfarbe liegt als Token im DOM (Hell-Modus).
    expect(root.style.getPropertyValue("--accent")).toBe(
      customSchemeTokens("#9a3f3f")?.light.accent,
    );
    await flush();
    expect(adapter.store.colorScheme).toBe("custom");
    expect(adapter.store.customAccent).toBe("#9a3f3f");
  });

  it("Schriftgröße-Slider wirkt sofort auf den Content-Token", async () => {
    render(AppearanceSection);
    const slider = screen.getByTestId("font-size") as HTMLInputElement;
    await fireEvent.input(slider, { target: { value: "22" } });
    expect(appearance.fontSize).toBe(22);
    expect(screen.getByTestId("font-size-value").textContent).toBe("22");
    expect(root.style.getPropertyValue("--content-font-size")).toBe("22px");
    await flush();
    expect(adapter.store.fontSize).toBe(22);
  });

  it("Schriftart und Zeilenabstand werden über Auswahlfelder gesetzt", async () => {
    render(AppearanceSection);
    await fireEvent.change(screen.getByTestId("font-family"), {
      target: { value: "serif" },
    });
    expect(appearance.fontFamily).toBe("serif");
    expect(root.style.getPropertyValue("--content-font-family")).toContain(
      "Noto Serif",
    );

    await fireEvent.change(screen.getByTestId("line-spacing"), {
      target: { value: "weit" },
    });
    expect(appearance.lineSpacing).toBe("weit");
    expect(root.style.getPropertyValue("--content-line-height")).toBe("1.9");
    await flush();
    expect(adapter.store.fontFamily).toBe("serif");
    expect(adapter.store.lineSpacing).toBe("weit");
  });
});

describe("AppearanceSection CSS-Quelle", () => {
  // jsdom wertet Svelte-Scoped-Styles nicht aus; Touch-Ziele und Token-Reinheit
  // werden deshalb direkt an der Quelle geprüft (wie in AppShell.test).
  const src = appearanceSrc;

  it("Slider hat 44px-Touch-Zone und füllt sich über --fill", () => {
    const start = src.indexOf(".slider-input {");
    expect(start).toBeGreaterThan(-1);
    const block = src.slice(start, src.indexOf("}", start));
    expect(block).toContain("height: 44px");
    expect(block).toContain("width: 150px");
    expect(src).toContain("var(--accent) var(--fill)");
  });

  it("Alle Flächen- und Konturfarben kommen aus Token", () => {
    // Keine hartcodierten Hex-Werte im Komponenten-Stil (Task 4.1).
    const styleStart = src.indexOf("<style>");
    const style = src.slice(styleStart);
    expect(style).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
  });

  it("Dunkel-Overrides greifen über die globale dark-Klasse", () => {
    expect(src).toContain(":global(.dark) .seg.active");
    expect(src).toContain(":global(.dark) .mini-select");
    expect(src).toContain(":global(.dark) .slider-input::-webkit-slider-thumb");
  });

  it("Schemaraster ist am Phone 2-spaltig und ab 1024px 3-spaltig", () => {
    expect(src).toContain("grid-template-columns: repeat(2, 1fr)");
    expect(src).toMatch(/min-width:\s*1024px[\s\S]*repeat\(3,\s*1fr\)/);
  });
});