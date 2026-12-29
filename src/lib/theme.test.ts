import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  APPEARANCE_DEFAULTS,
  applySystemPreference,
  appearance,
  initTheme,
  setCustomAccent,
  setFontSize,
  setFontFamily,
  setLineSpacing,
  setColorScheme,
  setThemeMode,
  type AppearanceAdapter,
  type AppearanceState,
} from "./theme.svelte";
import { schemeTokens } from "./colors";

/** In-Memory-Adapter; `store` bleibt für Prüfungen sichtbar. */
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

beforeEach(() => {
  root.removeAttribute("style");
  root.classList.remove("dark");
});

afterEach(() => {
  root.removeAttribute("style");
  root.classList.remove("dark");
});

describe("initTheme", () => {
  it("fällt ohne gültige Speicherung auf die Defaults zurück", async () => {
    await initTheme(memAdapter());
    expect(appearanceSnapshot()).toEqual(APPEARANCE_DEFAULTS);
    // Token sind sofort angewendet (Hell-Default, klassisch grün).
    expect(
      root.style.getPropertyValue("--accent"),
    ).toBe(schemeTokens("klassisch_gruen").light.accent);
    expect(root.classList.contains("dark")).toBe(false);
  });

  it("verwirft ungültige gespeicherte Werte einzeln", async () => {
    await initTheme(
      memAdapter({
        themeMode: "neon" as never,
        colorScheme: "regenschauen" as never,
        fontSize: 99,
        fontFamily: "comic" as never,
        lineSpacing: "eng" as never, // gültig, bleibt erhalten
        customAccent: null,
      }),
    );
    const snap = appearanceSnapshot();
    expect(snap.themeMode).toBe("system");
    expect(snap.colorScheme).toBe("klassisch_gruen");
    expect(snap.fontSize).toBe(APPEARANCE_DEFAULTS.fontSize);
    expect(snap.fontFamily).toBe("system");
    expect(snap.lineSpacing).toBe("eng");
  });

  it("custom ohne gültigen Akzent wird zu Klassisch Grün", async () => {
    await initTheme(memAdapter({ colorScheme: "custom", customAccent: "kaputt" }));
    const snap = appearanceSnapshot();
    expect(snap.colorScheme).toBe("klassisch_gruen");
    expect(snap.customAccent).toBeNull();
  });

  it("normiert eine gültige eigene Akzentfarbe kleingeschrieben", async () => {
    await initTheme(memAdapter({ colorScheme: "custom", customAccent: "#2F7D86" }));
    const snap = appearanceSnapshot();
    expect(snap.colorScheme).toBe("custom");
    expect(snap.customAccent).toBe("#2f7d86");
    // Abgeleitete Token liegen im DOM (Hell-Modus).
    expect(root.style.getPropertyValue("--accent")).toMatch(/^#[0-9a-f]{6}$/);
  });

  it("ein Adapterfehler beim Laden kippt die App nicht", async () => {
    const broken: AppearanceAdapter = {
      async load() {
        throw new Error("defekt");
      },
      async save() {},
    };
    await initTheme(broken);
    expect(appearanceSnapshot()).toEqual(APPEARANCE_DEFAULTS);
  });
});

describe("Setter.apply + persist + DOM (Task 4.1/4.4)", () => {
  beforeEach(async () => {
    await initTheme(memAdapter());
  });

  it("setThemeMode('dark') schaltet dunkle Token und `dark`-Klasse sofort", () => {
    setThemeMode("dark");
    expect(root.classList.contains("dark")).toBe(true);
    expect(root.style.getPropertyValue("--accent")).toBe(
      schemeTokens("klassisch_gruen").dark.accent,
    );
  });

  it("setColorScheme wirkt sofort und wird persistiert", () => {
    setColorScheme("klassisch_blau");
    expect(root.style.getPropertyValue("--accent")).toBe(
      schemeTokens("klassisch_blau").light.accent,
    );
  });

  it("setCustomAccent wechselt auf custom, normiert und lehnt Ungültiges ab", () => {
    setCustomAccent("#2F7D86");
    const snap = appearanceSnapshot();
    expect(snap.colorScheme).toBe("custom");
    expect(snap.customAccent).toBe("#2f7d86");

    setCustomAccent("zzz");
    expect(appearanceSnapshot().customAccent).toBe("#2f7d86"); // unverändert
  });

  it("setFontSize klammert auf 14–28 und schreibt Content- und App-Token", () => {
    setFontSize(10);
    expect(appearanceSnapshot().fontSize).toBe(14);
    expect(root.style.getPropertyValue("--content-font-size")).toBe("14px");
    // Issue #25: derselbe Wert steuert die app-weite Root-Größe.
    expect(root.style.getPropertyValue("--font-size")).toBe("14px");
    setFontSize(99);
    expect(appearanceSnapshot().fontSize).toBe(28);
    expect(root.style.getPropertyValue("--content-font-size")).toBe("28px");
    expect(root.style.getPropertyValue("--font-size")).toBe("28px");
  });

  it("setFontFamily und setLineSpacing schreiben die Content-Token", () => {
    setFontFamily("serif");
    expect(root.style.getPropertyValue("--content-font-family")).toContain("Noto Serif");
    setLineSpacing("weit");
    expect(root.style.getPropertyValue("--content-line-height")).toBe("1.9");
  });

  it("Setter persistieren über den Adapter", async () => {
    const adapter = memAdapter();
    await initTheme(adapter);
    setThemeMode("dark");
    setColorScheme("klassisch_rot");
    setCustomAccent("#9a3f3f");
    setFontSize(18);
    setFontFamily("sans");
    setLineSpacing("eng");
    await flush();
    expect(adapter.store.themeMode).toBe("dark");
    expect(adapter.store.colorScheme).toBe("custom");
    expect(adapter.store.customAccent).toBe("#9a3f3f");
    expect(adapter.store.fontSize).toBe(18);
    expect(adapter.store.fontFamily).toBe("sans");
    expect(adapter.store.lineSpacing).toBe("eng");
  });
});

describe("System-Präferenz live (Task 4.1)", () => {
  it("folgt applySystemPreference im System-Modus, ignoriert ihn sonst", async () => {
    await initTheme(memAdapter({ themeMode: "system" }));
    applySystemPreference(true);
    expect(root.classList.contains("dark")).toBe(true);
    applySystemPreference(false);
    expect(root.classList.contains("dark")).toBe(false);

    setThemeMode("dark");
    applySystemPreference(false);
    expect(root.classList.contains("dark")).toBe(true); // Dunkel bleibt dunkel
  });
});

describe("Neustart-Persistenz (Task 4.2/4.4)", () => {
  it("gestartete Werte überleben initTheme mit demselben Speicher", async () => {
    const adapter = memAdapter();
    await initTheme(adapter);
    setThemeMode("dark");
    setColorScheme("klassisch_violett");
    setFontSize(20);
    setFontFamily("serif");
    setLineSpacing("weit");
    setCustomAccent("#5d4a86");
    await flush();

    // „Neustart“: neuer Adapter über denselben Speicher.
    await initTheme(memAdapter(adapter.store as Partial<AppearanceState>));
    const snap = appearanceSnapshot();
    expect(snap.themeMode).toBe("dark");
    expect(snap.colorScheme).toBe("custom");
    expect(snap.customAccent).toBe("#5d4a86");
    expect(snap.fontSize).toBe(20);
    expect(snap.fontFamily).toBe("serif");
    expect(snap.lineSpacing).toBe("weit");
    expect(root.classList.contains("dark")).toBe(true);
  });
});

/** Liest den modulglobalen Zustand als flache Kopie. */
function appearanceSnapshot(): AppearanceState {
  return { ...appearance };
}

/** Wartet einen Makrotask, damit fire-and-forget-Saves abgeschlossen sind. */
function flush(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}