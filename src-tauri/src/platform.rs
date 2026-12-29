//! Plattform-Kennung fürs Frontend-Gating.
//!
//! Der Frontend-Teil entscheidet anhand von `platform_kind`, ob er den
//! Update-Adapter registriert und den Update-Bereich anzeigt: Das
//! Updater- und Process-Plugin sind nur unter Desktop registriert
//! (Android-Support „none"); Android installiert APKs von Hand.

#[cfg(target_os = "android")]
const KIND: &str = "android";
#[cfg(target_os = "ios")]
const KIND: &str = "ios";
#[cfg(desktop)]
const KIND: &str = "desktop";

/// Liefert die Plattform-Kennung (`"desktop"`, `"android"` oder `"ios"`).
#[tauri::command]
pub fn platform_kind() -> &'static str {
    KIND
}

/// Schließt die mobile Soft-Tastatur, wenn ein Bibelstellen-Popup / Picker
/// aufgeht (Issue #21). Auf Desktop ein No-op; auf Android ruft es die
/// `UriBridgePlugin`-Methode `hideKeyboard` über die Mobile-Plugin-Brücke.
#[tauri::command]
pub fn hide_mobile_keyboard<R: tauri::Runtime>(app: tauri::AppHandle<R>) {
    #[cfg(target_os = "android")]
    {
        use tauri::plugin::PluginHandle;
        use tauri::Manager;
        let _ = app
            .state::<PluginHandle<R>>()
            .run_mobile_plugin::<()>("hideKeyboard", serde_json::json!({}));
    }
    #[cfg(not(target_os = "android"))]
    let _ = app;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_kind_liefert_host_kennung() {
        // Host-Tests laufen auf Desktop-Linux; der Android-Zweig ist
        // per cfg ausgeschlossen und auf dem Gerät über den Abnahme-
        // Lauf (Task 5.1) geprüft.
        assert_eq!(platform_kind(), "desktop");
    }
}