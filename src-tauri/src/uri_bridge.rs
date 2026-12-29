//! URI-Brücke für `content://`-Dateien (Android).
//!
//! Der Android-Systempicker liefert `content://`-URIs statt Dateipfade —
//! `std::fs` kann sie nicht lesen. Dieses Modul kopiert eine gewählte Datei
//! über das Kotlin-Plugin `UriBridgePlugin` in den app-eigenen Cache
//! (`cacheDir/imports/`) und schreibt den Backup-Export über
//! `writeFromCache` auf ein `content://`-Ziel. Unter Desktop werden
//! Dateipfade unverändert durchgereicht; die Brücke wird dort nicht
//! registriert (seehe `lib.rs`, `#[cfg(mobile)]`).
//!
//! Originaldateien werden niemals angetastet — nur Kopien im Cache entstehen
//! und werden beim App-Start und nach Commits wieder entfernt.

use std::path::{Path, PathBuf};

use tauri::Manager;

use crate::AppError;

#[cfg(mobile)]
const PLUGIN_NAME: &str = "uri-bridge";
#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "de.trstnjmn.biblestudynotes";
#[cfg(target_os = "android")]
const PLUGIN_CLASS: &str = "UriBridgePlugin";

fn invalid(msg: String) -> AppError {
    AppError::InvalidInput(msg)
}

/// Registriert die Brücke. Unter Android verbindet dies den Rust-Teil mit
/// der Kotlin-Klasse `UriBridgePlugin`; in `lib.rs` steht der Aufruf unter
/// `#[cfg(mobile)]`, Desktop kompiliert die Brücke nicht mit ein.
#[cfg(mobile)]
pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new(PLUGIN_NAME)
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            {
                let handle = api.register_android_plugin(PLUGIN_IDENTIFIER, PLUGIN_CLASS)?;
                app.manage(handle);
            }
            Ok(())
        })
        .build()
}

/// Wahr, wenn die Eingabe eine `content://`-URI ist (Android-Systempicker).
pub fn is_content_uri(s: &str) -> bool {
    s.starts_with("content://")
}

/// Wandelt eine `file://`-URL (iOS-Dateiauswahl) in einen Dateipfad um;
/// alles andere bleibt unverändert.
pub fn strip_file_url(s: String) -> String {
    match s.strip_prefix("file://") {
        Some(rest) => percent_encoding::percent_decode_str(rest)
            .decode_utf8_lossy()
            .into_owned(),
        None => s,
    }
}

/// Löst ein Picker-Ergebnis in einen lesbaren Dateipfad auf.
///
/// Android: `content://`-URIs werden zuerst über die Brücke in den
/// app-eigenen Cache kopiert (Original unberührt). Desktop: Der Picker
/// liefert Dateipfade — unveränderte Durchreichung.
pub fn resolve_input_path<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    picked: &str,
) -> Result<PathBuf, AppError> {
    if !is_content_uri(picked) {
        return Ok(PathBuf::from(strip_file_url(picked.to_string())));
    }
    #[cfg(target_os = "android")]
    {
        copy_via_bridge(app, picked)
    }
    #[cfg(not(target_os = "android"))]
    {
        // Der Desktop-Picker liefert Dateipfade; `content://`-URIs stammen
        // nur aus dem Android-Systempicker. Deutsche Meldung, nichts ändern.
        let _ = (app, picked);
        Err(invalid(
            "Datei konnte nicht gelesen werden: „content://“-Dateien sind nur unter Android verfügbar."
                .into(),
        ))
    }
}

#[cfg(target_os = "android")]
fn copy_via_bridge<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    uri: &str,
) -> Result<PathBuf, AppError> {
    use tauri::plugin::PluginHandle;

    #[derive(serde::Deserialize)]
    struct CopyResult {
        path: String,
    }

    let handle = app.state::<PluginHandle<R>>();
    let result = handle
        .run_mobile_plugin::<CopyResult>(
            "copyToCache",
            serde_json::json!({ "uri": uri }),
        )
        .map_err(|e| bridge_error(e, "lesen"))?;
    let path = PathBuf::from(result.path);
    if !path.is_file() {
        return Err(invalid("Die Datei konnte nicht gelesen werden.".into()));
    }
    Ok(path)
}

/// Schreibt die Cache-Datei `src` auf das `content://`-Ziel `target_uri`.
#[cfg(target_os = "android")]
pub fn write_from_cache<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    src: &Path,
    target_uri: &str,
) -> Result<(), AppError> {
    use tauri::plugin::PluginHandle;

    let handle = app.state::<PluginHandle<R>>();
    handle
        .run_mobile_plugin::<serde_json::Value>(
            "writeFromCache",
            serde_json::json!({ "srcPath": src, "uri": target_uri }),
        )
        .map_err(|e| bridge_error(e, "schreiben"))?;
    Ok(())
}

#[cfg(not(target_os = "android"))]
pub fn write_from_cache<R: tauri::Runtime>(
    _app: &tauri::AppHandle<R>,
    _src: &Path,
    _target_uri: &str,
) -> Result<(), AppError> {
    Err(invalid(
        "Schreiben über eine „content://“-URI ist nur unter Android möglich.".into(),
    ))
}

/// Übersetzt einen Brücken-Fehler. Die Kotlin-Meldung ist bereits deutsch
/// und nutzerorientiert; andere Fehler erhalten eine eigene deutsche
/// Umgebungsmeldung.
#[cfg(target_os = "android")]
fn bridge_error(e: tauri::plugin::mobile::PluginInvokeError, operation: &str) -> AppError {
    match e {
        tauri::plugin::mobile::PluginInvokeError::InvokeRejected(err) => invalid(
            err.message
                .unwrap_or_else(|| format!("Die Datei konnte nicht {operation} werden.")),
        ),
        other => invalid(other.to_string()),
    }
}

/// Legt eine neue Temp-Datei im Cache-Ordner `exports/` an (Backup-Export
/// auf Android: erst hierhin schreiben, dann über die Brücke auf das
/// `content://`-Ziel übertragen).
pub fn cache_temp_path<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    extension: &str,
) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| invalid(format!("Cache-Verzeichnis nicht verfügbar: {e}")))?
        .join("exports");
    std::fs::create_dir_all(&dir).map_err(AppError::Io)?;
    Ok(dir.join(format!("{}.{}", uuid::Uuid::new_v4(), extension)))
}

/// Entfernt alle Kopien im Cache (`imports/` und `exports/`). Wird beim
/// App-Start und nach erfolgreichen Commits aufgerufen; die
/// Originaldateien bleiben unberührt.
pub fn clean_import_cache<R: tauri::Runtime, M: Manager<R>>(manager: &M) {
    if let Ok(cache) = manager.path().app_cache_dir() {
        clean_cache_copies(&cache);
    }
}

/// Teilschritt der Cache-Reinigung, unabhängig vom Tauri-Handle (testbar).
pub fn clean_cache_copies(cache: &Path) {
    for sub in ["imports", "exports"] {
        let dir = cache.join(sub);
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erkennt_content_uris() {
        // Android-Systempicker (Downloads, Dateien-App, Cloud-Anbieter):
        assert!(is_content_uri(
            "content://com.android.providers.downloads.documents/document/msf%3A1"
        ));
        assert!(is_content_uri("content://media/external/file/1"));
        assert!(is_content_uri("content://com.google.android.apps.nbu.files/.provider/document/x"));
        // Alles andere ist ein normaler Dateipfad:
        assert!(!is_content_uri("/home/nutzer/Dokumente/band.dat"));
        assert!(!is_content_uri("file:///home/nutzer/band.dat"));
        assert!(!is_content_uri("C:\\Nutzer\\band.dat"));
        assert!(!is_content_uri(""));
    }

    #[test]
    fn reicht_dateipfade_unveraendert_durch() {
        let app = tauri::test::mock_app();
        let path = resolve_input_path(app.handle(), "/home/nutzer/Dokumente/band.dat").unwrap();
        assert_eq!(path, PathBuf::from("/home/nutzer/Dokumente/band.dat"));
    }

    #[test]
    #[cfg(not(target_os = "android"))]
    fn content_uri_unter_desktop_lehnt_mit_deutscher_meldung_ab() {
        // Auf Desktop kommt eine `content://`-URI nur aus dem Android-Picker
        // nicht vor; falls doch: deutscher Fehler, keine Datei geschrieben,
        // keine Daten geändert (der Zweig macht keinen Schreibvorgang).
        let app = tauri::test::mock_app();
        let err = resolve_input_path(
            app.handle(),
            "content://com.android.providers.downloads.documents/document/1",
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("konnte nicht gelesen werden"),
            "{err}"
        );
    }

    #[test]
    fn wandelt_file_urls_in_pfade() {
        let pfad = |s: &str| strip_file_url(s.to_string());
        assert_eq!(pfad("file:///tmp/Inbox/nwt%20D%C3%BC.epub"), "/tmp/Inbox/nwt Dü.epub");
        assert_eq!(pfad("/tmp/100%25.epub"), "/tmp/100%25.epub");
        assert_eq!(pfad("content://media/1"), "content://media/1");
    }

    #[test]
    fn raeumt_nur_kopien_auf() {
        let dir = std::env::temp_dir().join(format!("bible-uri-bridge-test-{}", uuid::Uuid::new_v4()));
        let imports = dir.join("imports");
        let exports = dir.join("exports");
        std::fs::create_dir_all(&imports).unwrap();
        std::fs::create_dir_all(&exports).unwrap();
        std::fs::write(imports.join("kopie1.dat"), b"x").unwrap();
        std::fs::write(imports.join("kopie2.bnotes"), b"y").unwrap();
        std::fs::write(exports.join("export.bnotes"), b"z").unwrap();
        // Außerhalb der Copy-Ordner bleibt alles stehen:
        std::fs::write(dir.join("wichtig.txt"), b"nicht anfassen").unwrap();

        clean_cache_copies(&dir);

        assert!(!imports.join("kopie1.dat").exists());
        assert!(!imports.join("kopie2.bnotes").exists());
        assert!(!exports.join("export.bnotes").exists());
        assert!(dir.join("wichtig.txt").exists());
        // Die Ordner selbst bleiben erhalten:
        assert!(imports.is_dir());
        assert!(exports.is_dir());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn fehlender_cache_ordner_ist_kein_fehler() {
        let dir = std::env::temp_dir().join(format!("bible-uri-bridge-leer-{}", uuid::Uuid::new_v4()));
        // Es existiert nicht — Aufräumen darf trotzdem nicht scheitern.
        clean_cache_copies(&dir);
        assert!(!dir.exists());
    }
}