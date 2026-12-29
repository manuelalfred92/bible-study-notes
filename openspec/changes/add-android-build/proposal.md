# Proposal

## Why

Nach Linux (AppImage) ist Android das nächste Ziel der App: Die
Nutzerin möchte ihre Bibel-Notizen auf einem Pixel 4a (Android 13,
ARM64) nutzen. Die Voraussetzungen sind gut — die Oberfläche trägt
bereits ein kompaktes Layout mit unterer Navigation (<600 px),
44-px-Touch-Zielen und Safe-Area-Unterstützung, und der Rust-Kern ist
plattformneutral (gebündeltes SQLite, reines-Rust-EPUB-Parsing).
Fehlen tun: die Android-Build-Kette, eine Datei-Brücke für die von
Android zurückgegebenen `content://`-URIs und die plattformspezifischen
Ausschlüsse (Auto-Update), die auf Android nicht existieren.

## What Changes

- **Android-Build-Kette**: `tauri android init` erzeugt das
  Gradle-Projekt `src-tauri/gen/android` (eingecheckt); Cross-Compilation
  nach `aarch64-linux-android` mit JDK 17 + NDK (beide bereits
  installiert); signierte Release-APK für die persönliche Installation
  (Keystore außerhalb des Repo, wie der Tauri-Signierschlüssel).
- **Datei-Brücke (neu)**: Der Android-Dateipicker von
  `tauri-plugin-dialog` liefert rohe `content://`-URIs, die `std::fs`
  nicht lesen kann. Eine kleine Android-Plugin-Brücke (Kotlin + Rust)
  kopiert gewählte Dateien in den app-eigenen Cache vor dem Parsen und
  schreibt Backup-Exporte über die URI zurück.
- ** Plattformausschlüsse**: `tauri-plugin-updater` und
  `tauri-plugin-process` (beide Android-Support „none") werden nur
  unter Desktop registriert (`#[cfg(desktop)]`); die Update-Oberfläche
  wird unter Android ausgeblendet.
- **Geräte-Abnahme**: Installation per USB-Debugging auf dem Pixel 4a
  und functionale Prüfung der Kernfunktionen (Notizen, Editor, Import,
  Bibellesen, Einstellungen, Backup).
- Keine Änderung am Desktop-Verhalten, am Datenformat oder an der
  Release-Pipeline (Linux-AppImage + Update-Artefakte bleiben).

## Capabilities

### New Capabilities

- `mobile-platform`: Verhalten der App als installierbare Android-App —
  Build/Installation, Datei-Brücke für `content://`-URIs, Funktionsparity
  mit Plattformausschlüssen (kein Auto-Update/Relaunch), mobile
  UI-Anpassungen und app-eigener Speicherort der Datenbank.

### Modified Capabilities

Keine. Das Desktop-Verhalten bleibt unverändert; die Anforderungen an
`auto-update`, `content-import` und `data-transfer` bestehen weiter —
die Android-Mechanik gehört zur neuen Capability `mobile-platform`.
(Die Haupt-Specs sind noch leer, bis die vorherigen Changes archiviert
sind; ein Delta auf nicht existierende Anforderungen wäre voreilig.)

## Impact

- `src-tauri/src/lib.rs`: Plugin-Registrierung per `#[cfg(desktop)]`
  gated; neuer Befehl `platform_kind`; Einbindung der URI-Brücke in
  `epub`-Import und `backup_export`.
- `src-tauri/gen/android`: neu (Gradle-Projekt, Kotlin-Plugin-Klasse
  der Brücke), eingecheckt; Signatur-Konfiguration ohne Geheimnisse im
  Repo (Umgebungsvariablen).
- `src/App.svelte`, Einstellungs-Komponenten: Update-Adapter und
  Update-Bereich nur unter Desktop registrieren/zeigen.
- Build-Umgebung (bereits vorhanden): JDK 17, Android SDK/NDK,
  Rustup-Target `aarch64-linux-android`, adb (platform-tools).
- Keine neuen npm-Abhängigkeiten (Tauri-CLI 2.13 ist vorhanden);
  keine Änderung an `check:content` oder der Inhalts-Guards.