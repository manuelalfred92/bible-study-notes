/**
 * Einklappbare Hauptnavigation (expanded-Layout, >= 1024 px).
 *
 * Modul-privater Runes-State mit Accessor-Funktionen (Svelte-5-Regel:
 * exportierte $state-Variablen dürfen nicht neu zugewiesen werden).
 * Der Zustand wird lokal im Browser gespeichert — er gehört nicht zu den
 * 18 backend-validierten Einstellungen in settings.svelte.ts.
 */

const STORAGE_KEY = "bnotes.sidebar.collapsed.v1";

let collapsed = $state(false);
let loaded = false;

export function sidebarCollapsed(): boolean {
  return collapsed;
}

/** Einmalig aus localStorage lesen; im Browser/SSR/Tests sicher. */
export function initSidebar(): void {
  if (loaded || typeof localStorage === "undefined") return;
  loaded = true;
  try {
    collapsed = localStorage.getItem(STORAGE_KEY) === "1";
  } catch {
    collapsed = false;
  }
}

export function toggleSidebar(): void {
  collapsed = !collapsed;
  try {
    localStorage.setItem(STORAGE_KEY, collapsed ? "1" : "0");
  } catch {
    // Speicher blockiert (z. B. privater Modus): Zustand gilt trotzdem.
  }
}
