//! Plattform-Kennung fürs Frontend-Gating.
//!
//! Der Frontend-Teil entscheidet anhand von `platform_kind`, ob er den
//! Update-Adapter registriert und den Update-Bereich anzeigt: Das
//! Updater- und Process-Plugin sind nur unter Desktop registriert
//! (Android-Support „none"); Android installiert APKs von Hand.

#[cfg(target_os = "android")]
const KIND: &str = "android";
#[cfg(not(target_os = "android"))]
const KIND: &str = "desktop";

/// Liefert die Plattform-Kennung (`"desktop"` oder `"android"`).
#[tauri::command]
pub fn platform_kind() -> &'static str {
    KIND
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