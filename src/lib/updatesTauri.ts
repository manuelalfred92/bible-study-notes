/**
 * Echter Update-Adapter auf tauri-plugin-updater (Task 12.1/12.3).
 *
 * `check()` fragt das Release-Manifest ab; das Plugin vergleicht die
 * Version und prüft die Signatur bei der Installation gegen den in
 * tauri.conf.json eingebetteten Public-Key. Ohne gültige Signatur oder
 * bei nicht beschreibbarer App-Datei wirft das Plugin — updates.ts
 * übersetzt den Fehler in eine deutsche Meldung mit Release-Link.
 *
 * Unter Linux ersetzt das Plugin die AppImage-Datei, startet die App
 * aber nicht selbst; dafür relauncht tauri-plugin-process. Unter Windows
 * beendet sich die App nach der Installation von selbst.
 *
 * Wird nur von App.svelte registriert, wenn isTauri() gilt; Tests
 * injizieren einen Stub über setUpdatesAdapter.
 */
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { compareVersions, type UpdatesAdapter } from "./updates";
import { APP_VERSION } from "./version";

export function tauriUpdatesAdapter(): UpdatesAdapter {
  return {
    async check() {
      const update = await check();
      if (!update) {
        return { status: "up-to-date", version: APP_VERSION };
      }
      // Das Manifest listet nur neuere Versionen; die semantische
      // Gegenprüfung schützt vor fehlerhaften Manifesten (Task 12.2).
      const newer = compareVersions(update.version, APP_VERSION) > 0;
      const body = update.body;
      // Resource freigeben, egal ob wir installieren oder nicht —
      // install() holt sich einen frischen Update-Stand.
      await update.close();
      if (!newer) {
        return { status: "up-to-date", version: APP_VERSION };
      }
      return { status: "available", version: update.version, notes: body ?? undefined };
    },
    async install(version, onProgress) {
      // downloadAndInstall hängt am Update-Objekt; frisch abrufen, damit
      // nicht mit einer veralteten Manifest-Angabe installiert wird.
      const update = await check();
      if (!update || update.version !== version) {
        await update?.close();
        return {
          kind: "failed",
          message: "Das angezeigte Update ist nicht mehr verfügbar.",
        };
      }
      let received = 0;
      let total: number | null = null;
      // Fehler (Signatur ungültig, Datei nicht beschreibbar, …) wirft das
      // Plugin; updates.ts mappt sie in deutsche Meldungen mit Release-Link.
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? null;
        } else if (event.event === "Progress" && onProgress) {
          received += event.data.chunkLength;
          onProgress({ received, total });
        }
      });
      // Linux: AppImage ist ersetzt, aber die App läuft noch — neu starten.
      // Windows: die App hat sich beim Installieren bereits beendet.
      try {
        await relaunch();
      } catch {
        return {
          kind: "failed",
          message:
            "Installation abgeschlossen, aber die App konnte nicht neu gestartet werden — bitte manuell neu starten.",
        };
      }
      return { kind: "installed" };
    },
  };
}