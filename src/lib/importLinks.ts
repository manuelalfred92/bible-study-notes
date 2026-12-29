/**
 * Externe Hinweis-Links bei leerem Import (Issue #22).
 *
 * Die App lädt selbst keine Inhalte: Die Links öffnen ausschließlich auf
 * expliziten Klick im Systembrowser (`plugin-opener`), mit Browser-Fallback
 * für den Entwicklungsbetrieb ohne Tauri.
 */

export const NWT_DOWNLOAD_URL = "https://www.jw.org/de/bibliothek/bibel/";
export const WORKBOOK_DOWNLOAD_URL =
  "https://www.jw.org/de/bibliothek/jw-arbeitsheft/";

import { openUrl } from "@tauri-apps/plugin-opener";

export async function openImportLink(url: string): Promise<void> {
  try {
    await openUrl(url);
  } catch {
    // Entwicklungsbetrieb / fehlendes Plugin: im Systembrowser öffnen.
    window.open(url, "_blank", "noopener,noreferrer");
  }
}
