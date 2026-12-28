/**
 * Externe Suche (Task-Gruppe 9, OpenSpec external-search).
 *
 * TS-Seite der Bereinigungsregeln, die der Rust-Kern
 * (`src-tauri/src/external.rs`) 1:1 anwendet: markierter Text wird
 * getrimmt, Zeilenumbrüche und Mehrfach-Leerzeichen werden auf einfache
 * Leerzeichen reduziert. Die bereinigte Fassung wird im Bestätigungs-
 * dialog angezeigt und als Suchtext übergeben — Rust codiert sie
 * anschließend UTF-8-Prozentcodiert in die Google-Such-URL.
 *
 * Die App selbst sendet nichts: der einzige Übergabeweg ist der
 * Systembrowser (`externalOpenSearch` in api.ts), niemals ein Fetch oder
 * eingebetteter Inhalt.
 */

/** Trimmt und fasst Leerzeichen/Zeilenumbrüche zu einfachen Leerzeichen zusammen. */
export function cleanSelectionText(text: string): string {
  return text.split(/\s+/).filter(Boolean).join(" ");
}