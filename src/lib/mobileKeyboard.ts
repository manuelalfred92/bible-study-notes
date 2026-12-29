/**
 * Mobile Tastatur beim Öffnen eines Bibelstellen-Popups schließen (Issue #21).
 *
 * Zuerst verliert das aktive Eingabefeld den Fokus (wirkt auf Android und iOS
 * sowie im Browser), zusätzlich wird über den Rust-Kern die native
 * `InputMethodManager`-Brücke aufgerufen. Auf Desktop passiert nichts, damit
 * die Tastaturbedienung des Editors ungestört bleibt.
 */
import { hideMobileKeyboard } from "./api";
import { platform } from "./platform.svelte";

/** Aktives Eingabefeld verliert den Fokus, ohne den Fokus-Rückgabewert zu speichern. */
export function blurActiveInput(): void {
  const el = document.activeElement;
  if (
    el instanceof HTMLInputElement ||
    el instanceof HTMLTextAreaElement ||
    (el instanceof HTMLElement && el.isContentEditable)
  ) {
    el.blur();
  }
}

export function dismissMobileKeyboard(): void {
  if (platform() === "desktop") return;
  blurActiveInput();
  void hideMobileKeyboard().catch(() => {
    // Ohne native Brücke (Browser/iOS) genügt das Blur.
  });
}
