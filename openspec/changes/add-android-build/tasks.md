# Tasks

## 1. Toolchain und Grundbau (erst prüfen, dann bauen)

- [x] 1.1 Umgebungsvariablen setzen (`JAVA_HOME` → JDK 17 unter `/usr/lib/jvm/java-17-temurin-jdk`, `ANDROID_HOME` → `~/Android/Sdk`) und `npm run tauri android init` ausführen; `src-tauri/gen/android` einchecken; verify: Debug-Build (`npm run tauri android build`) kompiliert den kompletten Rust-Kern einschließlich gebündeltem `rusqlite` für `aarch64-linux-android` ohne Fehler
- [x] 1.2 Debug-APK auf dem Pixel 4a installieren und starten (`~/Android/Sdk/platform-tools/adb install -r`, serielle Nummer des Geräts); verify: App startet, legt die Datenbank im app-eigenen Verzeichnis an und zeigt die Notizliste

## 2. Plattformausschlüsse und Plattform-Erkennung

- [x] 2.1 `tauri-plugin-updater` und `tauri-plugin-process` in `lib.rs` hinter `#[cfg(desktop)]` registrieren; verify: `cargo test` grün, Desktop-Build unverändert, Android-Build kompiliert ohne die beiden Plugins
- [x] 2.2 Rust-Befehl `platform_kind()` mit cfg-basiertem Rückgabewert (`"desktop"` | `"android"`) registrieren; verify: Rust-Test liefert auf Desktop `"desktop"`, Befehl ist in der Invoke-Liste
- [x] 2.3 `App.svelte` registriert den Update-Adapter nur bei `platform_kind() === "desktop"`; Einstellungsseite blendet den Update-Bereich unter Android aus; verify: vitest-Test mit gemocktem `platform_kind` (Adapter nur auf Desktop registriert, Update-Bereich auf Android unsichtbar), bestehende Update-Tests bleiben grün

## 3. URI-Brücke für `content://`-Dateien

- [ ] 3.1 Kotlin-Plugin-Klasse `UriBridgePlugin` in `gen/android` und Rust-Modul `uri_bridge` mit den Methoden `copyToCache` (ContentResolver → app-eigener Cache) und `writeFromCache` (Cache → `content://`-Ziel) anlegen; nur unter Android registriert; verify: Android-Build kompiliert, Desktop-Build ignoriert die Brücke vollständig
- [ ] 3.2 Hilfsfunction `resolve_input_path` in die EPUB-Befehle (NWT/MWB/allgemeiner Import: Preview + Commit) und den Backup-Import einhängen: `content://…` wird über die Brücke kopiert, alles andere unverändert durchgereicht; Cache `imports/` wird beim App-Start und nach erfolgreichem Commit aufgeräumt; verify: Rust-Tests für die Erkennungslogik ( copie vs. Durchreichen, Fehlerfall mit deutscher Meldung ohne Datenänderung), bestehende Import-Tests bleiben grün
- [ ] 3.3 `backup_export` schreibt bei `content://`-Ziel über `writeFromCache` statt `std::fs`; verify: Rust-Test für Ziel-Erkennung und den Fehlerfall (schreibbarer Zielort verweigert → deutscher Fehler, kein Dateienteil bleibt zurück)
- [ ] 3.4 Gerätetests auf dem Pixel 4a: NWT-EPUB über den System-Picker importieren, MWB-Import, Backup-Export in einen gewählten Ordner; verify: Vorschau + Commit funktionieren wie auf Desktop, Originaldatei bleibt unverändert, Cache-Kopien werden beseitigt, abgebrochener Picker ergibt keinen Fehler

## 4. Signierung und Release-APK

- [ ] 4.1 Persönlichen Signier-Keystore mit `keytool` unter `~/.config/bible-study-notes/android-release.keystore` anlegen (außerhalb des Repos) und die Gradle-Signatur-Konfiguration auf Umgebungsvariablen (`BIBLE_ANDROID_KEYSTORE`, `BIBLE_ANDROID_KEY_ALIAS`, `BIBLE_ANDROID_KEY_PASSWORD`) mit Debug-Fallback umstellen; verify: keine Geheimnisse im Repo (`git grep` über die Keystore-Pfade/Passwörter), `apksigner verify` meldet den persönlichen Schlüssel
- [ ] 4.2 Release-APK bauen und per `adb install -r` über eine bestehende Installation installieren; verify: Notizen und Einstellungen überleben die Neuinstallation

## 5. Abnahme auf dem Gerät

- [ ] 5.1 Manuelle Ablauf-Checkliste auf dem Pixel 4a: Notizen anlegen/bearbeiten/löschen + Neustart-Persistenz, Tags/Kategorien, Suche, Editor mit Softkeyboard (Textposition sichtbar), NWT-Import → Bibellesen + Referenzen, MWB-Import (incl. bereits importierter Wochen, Issue-#13-Verhalten), Einstellungen ohne Update-Bereich, Dunkelmodus, Backup-Export/Import; verify: alle Punkte bestanden oder als bekannten Limitation dokumentiert
- [ ] 5.2 Nutzerin bestätigt die Bedienung auf dem Gerät (Kernfunktion + angenehme Bedienung); verify: explizite Bestätigung liegt vor

## 6. Doku und Abschluss

- [ ] 6.1 `docs/RELEASE.md` um den Android-Weg ergänzen (Toolchain, `tauri android init/build`, Signierungs-Variablen, `adb install`), Hinweis auf `gen/android` und die URI-Brücke in `AGENTS.md`; verify: Doku ohne Geheimnisse, Schrittfolge auf einem frischen Klon nachstellbar
- [ ] 6.2 Vollständige Prüfung und Commit: vitest, `cargo test`, svelte-check, `npm run check:content` grün; Commit-Nachricht auf Deutsch über `/tmp/opencode/commit-msg.txt`; Version bleibt 0.2.0 (Release 1.0.0 folgt später); verify: alle Prüfungen bestanden, Working Tree sauber