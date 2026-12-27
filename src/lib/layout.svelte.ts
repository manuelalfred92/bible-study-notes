/**
 * Adaptive Layout-Bestimmung (OpenSpec tasks 3.1).
 *
 * Breakpoints laut Spec:
 *   compact  < 600px   — Einzelpane, untere Navigationsleiste
 *   medium   600–1023px — Zwei Pane (Liste + Editor), obere Navigationsleiste
 *   expanded >= 1024px — Drei Pane (Navigation + Liste + Editor)
 *
 * Die reine Funktion `layoutForWidth` ist ohne DOM testbar; `currentLayout`
 * reagiert auf Resize/Orientierung.
 */

export type Layout = "compact" | "medium" | "expanded";

export const COMPACT_MAX = 599;
export const MEDIUM_MAX = 1023;

export function layoutForWidth(width: number): Layout {
  if (width < 600) return "compact";
  if (width < 1024) return "medium";
  return "expanded";
}

function readWidth(): number {
  if (typeof window === "undefined") return 1440;
  return window.innerWidth;
}

let current = $state<Layout>(layoutForWidth(readWidth()));
let attached = false;

function onResize(): void {
  current = layoutForWidth(readWidth());
}

/** Erst am ersten Aufruf; idempotent (Safe in tests with SSR-like env). */
export function watchLayout(): () => void {
  if (typeof window === "undefined") return () => {};
  if (!attached) {
    window.addEventListener("resize", onResize);
    window.addEventListener("orientationchange", onResize);
    attached = true;
  }
  onResize();
  return () => {
    // Listener bleiben bewusst registriert (modul-globaler Zustand);
    // die Returned-Funktion erzwingt nur eine sofortige Neuberechnung.
    onResize();
  };
}

export function currentLayout(): Layout {
  return current;
}