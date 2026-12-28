/**
 * Resizebare Seiten-Panes (OpenSpec address-user-feedback Task 8.1,
 * Issue #10).
 *
 * Die Notizliste im erweiterten (Desktop-)Layout lässt sich per Drag am
 * Trenner zwischen Liste und Editor breiter/schmaler ziehen. Die Breite
 * wird lokal im Browser gespeichert (gleiche Reihenfolge wie die
 * Sidebar-Einklappung in sidebar.svelte.ts) — sie gehört nicht zu den
 * backend-validierten Einstellungen. Die rechte Seitenleiste (Lesefläche)
 * behält ihre eigene Breite über `settings.readerSidebarWidth`; AppShell
 * nutzt sie direkt über `--reader-w`.
 *
 * Modul-privater Runes-State mit Accessor-Funktionen (Svelte-5-Regel:
 * exportierte $state-Variablen dürfen nicht neu zugewiesen werden).
 */

const STORAGE_KEY = "bnotes.panes.listWidth.v1";

/** Breiten-Grenzen der Notizliste (px), wie in der Spec verlangt. */
export const LIST_WIDTH_MIN = 240;
export const LIST_WIDTH_MAX = 560;
export const LIST_WIDTH_DEFAULT = 332;

let listWidth = $state(LIST_WIDTH_DEFAULT);
let loaded = false;

/** Aktuelle Listenbreite (px); im SSR/Tests der Default. */
export function listWidthPx(): number {
  return listWidth;
}

/** Einmalig aus localStorage lesen; im Browser/SSR/Tests sicher. */
export function initPanes(): void {
  if (loaded || typeof localStorage === "undefined") return;
  loaded = true;
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw !== null) {
      const px = Number(raw);
      if (Number.isFinite(px)) {
        listWidth = clampWidth(px);
      }
    }
  } catch {
    listWidth = LIST_WIDTH_DEFAULT;
  }
}

/** Setzt die Breite (geklemmt auf Min/Max) und speichert sie sofort. */
export function setListWidth(px: number): void {
  listWidth = clampWidth(px);
  try {
    localStorage.setItem(STORAGE_KEY, String(listWidth));
  } catch {
    // Speicher blockiert (z. B. privater Modus): Zustand gilt trotzdem.
  }
}

/** Zurück auf den Default (auch für Tests: Storage leeren + neu laden). */
export function resetPanes(): void {
  listWidth = LIST_WIDTH_DEFAULT;
  loaded = false;
  try {
    localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Ohne localStorage (SSR/Tests) ist das Entfernen kein Fehler.
  }
}

/**
 * Verwirft nur den In-Memory-Zustand, der Storage bleibt — Tests nutzen
 * das, um einen „Neustart“ zu simulieren (Storage lesen, neu init).
 */
export function unloadPanes(): void {
  listWidth = LIST_WIDTH_DEFAULT;
  loaded = false;
}

function clampWidth(px: number): number {
  return Math.max(LIST_WIDTH_MIN, Math.min(LIST_WIDTH_MAX, Math.round(px)));
}