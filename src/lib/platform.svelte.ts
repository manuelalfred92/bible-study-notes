/**
 * Plattform-Kennung fürs Frontend (add-android-build Task 2.3).
 *
 * Quelle ist der Rust-Befehl `platform_kind` (cfg-gated: „android" nur im
 * Android-Build) — bewusst kein User-Agent-Sniffing, damit Tests den Wert
 * deterministisch mocken können wie jeden anderen IPC-Befehl.
 *
 * Runes-Regel des Projekts: Der State bleibt modulprivat (kein exportiertes
 * `let` mit Reassignment); Zugriff über `platform()`/`initPlatform()`.
 */
import { platformKind as fetchPlatformKind, type PlatformKind } from "./api";

export type { PlatformKind };

let kind = $state<PlatformKind>("desktop");

/** Aktuelle Plattform-Kennung; Standard „desktop" (Browser und Tests ohne Invoke). */
export function platform(): PlatformKind {
  return kind;
}

/**
 * Liest die Kennung aus dem Rust-Kern. Schlägt der Aufruf fehl (Browser-
 * Entwurfsbetrieb ohne Tauri), bleibt es bei „desktop".
 */
export async function initPlatform(): Promise<void> {
  try {
    const next = await fetchPlatformKind();
    kind = next === "android" || next === "ios" ? next : "desktop";
  } catch {
    kind = "desktop";
  }
}