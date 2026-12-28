//! Externe Suche (Task 9.1, OpenSpec external-search): markierter Text
//! wird zu einer Google-Suche auf `site:jw.org` bereinigt und ausschließlich
//! über den System-Browser geöffnet. Die App ruft selbst keine Inhalte ab
//! und speichert weder Suchanfragen noch Ergebnisse.
//!
//! Sicherheitsregeln:
//! - Nur `https://www.google.com/search?q=` ist als Zielpfad zulässig
//!   (`is_allowed_search_url`); alle anderen URLs werden abgelehnt.
//! - Der Query-Text wird UTF-8-prozentcodiert, damit Umlaute, `ß`, `&`,
//!   `+` und Anführungszeichen die Suche nicht spalten oder korrumpieren.
//! - Leere Auswahlen erzeugen keinen Aufruf (Fehler statt URL).

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

/// Erlaubter Präfix der Übergabe-URL (Vollscheiben-Check, kein Host-Suffix).
const SEARCH_URL_PREFIX: &str = "https://www.google.com/search?q=";

/// Konservativ: alle anderen Zeichen, auch `&`, `+`, Leerzeichen und
/// Umlaute, werden prozentcodiert.
const QUERY_SET: &AsciiSet = &NON_ALPHANUMERIC;

/// Bereinigt markierten Text: führende/abschließende Leerzeichen und
/// Zeilenumbrüche entfallen, wiederholte Leerzeichen werden auf einfache
/// Leerzeichen reduziert (Spec: „trim + collapse line breaks/spaces").
pub fn normalize_selection(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Baut die Google-Such-URL für eine Auswahl.
///
/// `None` bei leerer (nach Bereinigung) Auswahl — dann gibt der Kommando-
/// Wrapper einen deutschen Fehler zurück, statt eine Suche zu öffnen.
pub fn build_search_url(text: &str) -> Option<String> {
    let cleaned = normalize_selection(text);
    if cleaned.is_empty() {
        return None;
    }
    let query = format!("site:jw.org {cleaned}");
    let encoded = utf8_percent_encode(&query, QUERY_SET);
    Some(format!("{SEARCH_URL_PREFIX}{encoded}"))
}

/// Zulässig ist nur die exakte Google-Such-URL mit nicht-leerem Query.
/// Host-Suffix-Tricks (`www.google.com.evil.com`) und andere Scheme
/// (`http:`) scheitern am Präfix-Check.
pub fn is_allowed_search_url(url: &str) -> bool {
    url.starts_with(SEARCH_URL_PREFIX) && url.len() > SEARCH_URL_PREFIX.len()
}

/// Tauri-Kommando: übergibt die Suche an den Standardbrowser.
///
/// Schlägt das Öffnen fehl (kein Standardbrowser), kommt ein deutscher
/// Fehler zurück; die Notiz und die Auswahl bleiben unverändert (Spec:
/// „Browser cannot be opened").
#[tauri::command]
pub fn external_open_search(app: tauri::AppHandle, text: String) -> Result<(), String> {
    let url = build_search_url(&text)
        .ok_or_else(|| "Die markierte Textauswahl ist leer.".to_string())?;
    if !is_allowed_search_url(&url) {
        // Defence in depth: die URL wird selbst gebaut, darf aber nie
        // anderswohin zeigen als zur Google-Suche.
        return Err("Such-URL nicht zulässig.".to_string());
    }
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| format!("Der Standardbrowser konnte nicht geöffnet werden: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bereinigung_schneidet_umbrüche_und_mehrfach_leerzeichen_ab() {
        assert_eq!(
            normalize_selection("  eine   Hoffnung \n über  zwei Zeilen\t"),
            "eine Hoffnung über zwei Zeilen",
        );
        assert_eq!(normalize_selection("   "), "");
        assert_eq!(normalize_selection(""), "");
        // Einfacher Text bleibt unverändert (außer Trim).
        assert_eq!(normalize_selection("Größe"), "Größe");
    }

    #[test]
    fn url_basiert_auf_site_jw_org_mit_procentcodiertem_query() {
        // NON_ALPHANUMERIC codiert konsistent auch den Punkt (`.` → `%2E`);
        // Google dekodiert das zurück, die Suche bleibt identisch.
        let url = build_search_url("eine Hoffnung").unwrap();
        assert_eq!(
            url,
            "https://www.google.com/search?q=site%3Ajw%2Eorg%20eine%20Hoffnung",
        );
    }

    #[test]
    fn umlaute_und_eszett_are_utf8_procentcodiert() {
        // „Größe ß ä ö ü" → U+00DF/ä/ö/ü als UTF-8-Bytes.
        let url = build_search_url("Größe ä ö ü").unwrap();
        assert!(url.contains("Gr%C3%B6%C3%9Fe%20%C3%A4%20%C3%B6%20%C3%BC"), "{url}");
        // Keine rohen Nicht-ASCII-Bytes in der URL.
        assert!(url.is_ascii(), "{url}");
    }

    #[test]
    fn sonderzeichen_spalten_die_suche_nicht() {
        // `&`, `+`, Anführungszeichen und Gleichheitszeichen dürfen die
        // Query-Parameter nicht spalten oder korrumpieren.
        let url = build_search_url("a & b + c \"d\" = e").unwrap();
        assert!(url.contains("%26"), "& codiert: {url}");
        assert!(url.contains("%2B"), "+ codiert: {url}");
        assert!(url.contains("%22"), "Anführungszeichen codiert: {url}");
        assert!(url.contains("%3D"), "= codiert: {url}");
        // Nur ein `?` und kein zweites `&`-Parameter-Segment aus dem Text.
        assert_eq!(url.matches('?').count(), 1, "{url}");
    }

    #[test]
    fn mehrzeiliger_text_wird_zu_einer_einzeiligen_anfrage() {
        let url = build_search_url("Zeile eins\nZeile  zwei\r\nZeile drei").unwrap();
        assert_eq!(
            url,
            "https://www.google.com/search?q=site%3Ajw%2Eorg%20Zeile%20eins%20Zeile%20zwei%20Zeile%20drei",
        );
    }

    #[test]
    fn leere_auswahl_erzeugt_keine_url() {
        assert!(build_search_url("").is_none());
        assert!(build_search_url("   \n\t ").is_none());
    }

    #[test]
    fn nur_die_google_such_url_ist_zulässig() {
        assert!(is_allowed_search_url(
            "https://www.google.com/search?q=site%3Ajw.org+x",
        ));
        // Kein HTTPS.
        assert!(!is_allowed_search_url("http://www.google.com/search?q=x"));
        // Anderer Host.
        assert!(!is_allowed_search_url("https://evil.com/?q=site:jw.org"));
        // Host-Suffix-Trick.
        assert!(!is_allowed_search_url("https://www.google.com.evil.com/search?q=x"));
        // Google, aber anderer Pfad.
        assert!(!is_allowed_search_url("https://www.google.com/"));
        // Leerer Query.
        assert!(!is_allowed_search_url("https://www.google.com/search?q="));
        // jw.org selbst.
        assert!(!is_allowed_search_url("https://www.jw.org/"));
    }

    #[test]
    fn gebaute_url_ist_stets_im_allowlist() {
        for text in [
            "eine Hoffnung",
            "Größe ß",
            "a&b+c",
            "\"Zitate\" 'einfach'",
            "Psalm 37:10",
            "Zeile\nZwei",
        ] {
            let url = build_search_url(text).unwrap();
            assert!(is_allowed_search_url(&url), "{text} → {url}");
        }
    }
}