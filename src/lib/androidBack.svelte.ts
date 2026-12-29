/**
 * Android-Zurück-Taste / Zurück-Geste (add-android-build, Nutzer-Feedback).
 *
 * Die Native-Seite (`MainActivity`) fragt bei jedem Zurück-Treten das
 * Frontend: `window.__androidBackPressed` ruft hier `handleAndroidBack()`
 * auf. Die Reihenfolge folgt der sichtbaren Schichtung — obere Ebene
 * zuerst:
 *
 * 1. Komponenteneigene Zurück-Handler (z. B. die Inline-Bestätigungen in
 *    den Einstellungen, die Backup-Zusammenfassung), zuletzt registriert
 *    zuerst; ein Handler meldet, ob er den Tritt verbraucht hat.
 * 2. Globale Dialoge — Navigations-Guard („Abbrechen"-Semantik),
 *    Lösch-Bestätigung, Tag-Verwaltung, Import-Dialog („Abbrechen"; ein
 *    laufender Commit wird nicht unterbrochen).
 * 3. Lesefläche (nur wenn sie tatsächlich sichtbar ist, also im
 *    Notizen-Bereich — Task 7.2).
 * 4. Kompakt-Editor (Einzelpane); ungespeicherte Änderungen öffnen den
 *    Guard statt zu verlieren — der Guard-Dialog selbst ist Stufe 2.
 * 5. Ein anderer Bereich → zurück auf die Notizen.
 * 6. Nichts mehr zurückzuholen → `false`; die Native-Seite beendet die
 *    App.
 *
 * Alle Prüfungen sind synchrone Status-Lesungen, dadurch rutscht ein
 * Doppel-Treten der Zurück-Taste pro Tritt genau eine Stufe weiter.
 *
 * Runes-Regel: Das Modul liest nur exportierte `$state`-Objekte; es
 * weist keines neu zu.
 */
import {
  ui,
  cancelPendingNav,
  cancelDeleteNote,
  setTagManagerOpen,
  setActiveArea,
  requestCloseCompactEditor,
} from "./state.svelte";
import { reading, closeReader } from "./reading.svelte";
import { importFlow, closeImportDialog } from "./importFlow.svelte";

/**
 * Komponenteneigener Zurück-Handler (z. B. ein Inline-Bestätigungs-
 * panel). Liefert `true`, wenn der Handler den Tritt verbraucht hat;
 * registrierte Handler laufen immer vor der zentralen Kette, zuletzt
 * registriert zuerst. Gibt die Abmelde-Funktion zurück.
 */
const handlers: Array<() => boolean> = [];

export function registerBackHandler(handler: () => boolean): () => void {
  handlers.push(handler);
  let removed = false;
  return () => {
    if (removed) return;
    removed = true;
    const i = handlers.lastIndexOf(handler);
    if (i !== -1) handlers.splice(i, 1);
  };
}

/**
 * Führt die Zurück-Kette aus; `true` = etwas geschlossen/navigiert,
 * `false` = die App darf beendet werden.
 */
export function handleAndroidBack(): boolean {
  // 1) Komponenteneigene Handler, zuletzt registriert zuerst.
  for (let i = handlers.length - 1; i >= 0; i--) {
    if (handlers[i]()) return true;
  }
  // 2) Globale Dialoge (oberste Ebene zuerst).
  if (ui.pendingNav !== null) {
    // Guard-„Abbrechen": bleiben stehen, Entwurf bleibt ungespeichert.
    cancelPendingNav();
    return true;
  }
  if (ui.deleteConfirmId !== null) {
    cancelDeleteNote();
    return true;
  }
  if (ui.tagManagerOpen) {
    setTagManagerOpen(false);
    return true;
  }
  if (importFlow.dialog !== null) {
    // Während eines Commits ein No-op — Zurück bleibt dann „verbraucht",
    // statt einen laufenden Import hinter sich zu verlassen.
    closeImportDialog();
    return true;
  }
  // 3) Lesefläche — nur wenn sie sichtbar ist (Notizen-Bereich, Task 7.2).
  if (reading.open && ui.activeArea === "notizen") {
    closeReader();
    return true;
  }
  // 4) Kompakt-Editor; der Guard kann stattdessen öffnen (keine
  // stillen Datenverluste).
  if (ui.compactEditorOpen) {
    requestCloseCompactEditor();
    return true;
  }
  // 5) Ein anderer Bereich → zurück auf die Notizen.
  if (ui.activeArea !== "notizen") {
    setActiveArea("notizen");
    return true;
  }
  // 6) Nichts mehr zurückzuholen — die Native-Seite beendet die App.
  return false;
}

/**
 * Stellt die Zurück-Kette unter dem Namen `__androidBackPressed` für die
 * Native-Seite bereit (aufgerufen aus dem Zurück-Callback der
 * `MainActivity` per `evaluateJavascript`). Nur unter Android registriert.
 */
export function registerAndroidBackHandler(): void {
  (window as unknown as { __androidBackPressed?: () => boolean })
    .__androidBackPressed = handleAndroidBack;
}