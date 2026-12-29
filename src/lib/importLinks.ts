/**
 * Externe Hinweis-Links bei leerem Import (Issue #22).
 *
 * Die App lädt selbst keine Inhalte: Die Links öffnen ausschließlich auf
 * explizitem Klick. Android nutzt den Geräte-Browser als Custom Tabs
 * (inAppBrowser) — die App bleibt sichtbar; Desktop den Systembrowser.
 * Fallback für den Entwicklungsbetrieb ohne Tauri: window.open.
 */

export const NWT_DOWNLOAD_URL = "https://www.jw.org/de/bibliothek/bibel/";
export const WORKBOOK_DOWNLOAD_URL =
  "https://www.jw.org/de/bibliothek/jw-arbeitsheft/";

import { openUrl } from "@tauri-apps/plugin-opener";
import { platform } from "./platform.svelte";

export async function openImportLink(url: string): Promise<void> {
  try {
    // Das zweite Argument darf nur auf Mobilgeräten gesetzt werden: auf dem
    // Desktop interpretiert plugin-opener jeden Wert als Programmname.
    if (platform() !== "desktop") {
      await openUrl(url, "inAppBrowser");
    } else {
      await openUrl(url);
    }
  } catch {
    // Entwicklungsbetrieb / fehlendes Plugin: im Systembrowser öffnen.
    window.open(url, "_blank", "noopener,noreferrer");
  }
}
