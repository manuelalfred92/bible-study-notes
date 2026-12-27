//! Lokaler Speicherstand für den Einstellungsbereich (Task 5.5, Spec
//! settings — „Daten & Datenschutz" und „Import").
//!
//! Reine Lesefunktion auf der SQLite-Verbindung, damit sie ohne Tauri-Laufzeit
//! testbar bleibt. Keine Inhalte, keine Inhalte-Metadaten jenseits der Zeit-
//! stempel: nur Anzahl, Vorhandensein und Import-Daten.

use rusqlite::OptionalExtension;
use serde::Serialize;

use crate::db::Db;
use crate::AppError;

/// Speicherstand, serialisiert in camelCase wie das Frontend-Interface `AppStatusInfo`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    /// Anzahl aller Notizen (alle Kategorien, alle Quellen).
    pub note_count: i64,
    /// Wahr, sobald die Bibel-Datenbank vorhanden ist (Import-Merkmal oder Verse).
    pub has_bible: bool,
    /// Zeitstempel des NWT-Imports (`bible_meta.imported_at`), sonst null.
    pub bible_imported_at: Option<String>,
    /// Neuester Änderungszeitpunkt einer Arbeitsheft-Notiz, sonst null.
    pub last_workbook_import_at: Option<String>,
    /// App-Version aus Cargo (Spiegel von src/lib/version.ts).
    pub app_version: String,
}

/// Liest den Speicherstand (interne Funktion für Tests und Kommando).
pub fn app_status_for(conn: &rusqlite::Connection) -> Result<AppStatus, AppError> {
    let note_count: i64 = conn.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))?;

    let bible_imported_at: Option<String> = conn
        .query_row(
            "SELECT value FROM bible_meta WHERE key = 'imported_at'",
            [],
            |row| row.get(0),
        )
        .optional()?;

    // Vorhanden = Import-Merkmal gesetzt oder tatsächlich Verse vorhanden.
    let has_verses: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM bible_verses LIMIT 1)",
        [],
        |row| row.get(0),
    )?;
    let has_bible = bible_imported_at.is_some() || has_verses;

    // MAX() liefert immer genau eine Zeile (NULL, wenn keine Arbeitsheft-
    // Notiz existiert) — daher Option-Spalte statt optional().
    let last_workbook_import_at: Option<String> = conn.query_row(
        "SELECT MAX(updated_at) FROM notes WHERE source_kind = 'workbook'",
        [],
        |row| row.get::<_, Option<String>>(0),
    )?;

    Ok(AppStatus {
        note_count,
        has_bible,
        bible_imported_at,
        last_workbook_import_at,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

#[tauri::command]
pub fn app_status(db: tauri::State<Db>) -> Result<AppStatus, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    app_status_for(&conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn seed_note(conn: &rusqlite::Connection, id: &str, source: &str, updated: &str) {
        conn.execute(
            "INSERT INTO notes (id, title, body_json, body_text, body_text_fold, category, source_kind, created_at, updated_at)
             VALUES (?1, ?2, '{\"type\":\"doc\"}', ?2, ?2, 'Allgemein', ?3, ?4, ?4)",
            rusqlite::params![id, format!("Notiz {id}"), source, updated],
        )
        .unwrap();
    }

    #[test]
    fn empty_db_reports_fresh_state() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.0.lock().unwrap();
        let status = app_status_for(&conn).unwrap();
        assert_eq!(status.note_count, 0);
        assert!(!status.has_bible);
        assert_eq!(status.bible_imported_at, None);
        assert_eq!(status.last_workbook_import_at, None);
        assert_eq!(status.app_version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn counts_notes_and_latest_workbook_update() {
        let db = Db::open_in_memory().unwrap();
        {
            let conn = db.0.lock().unwrap();
            seed_note(&conn, "n1", "manual", "2026-01-01T10:00:00Z");
            seed_note(&conn, "n2", "workbook", "2026-02-02T10:00:00Z");
            seed_note(&conn, "n3", "workbook", "2026-03-03T10:00:00Z");
        }
        let conn = db.0.lock().unwrap();
        let status = app_status_for(&conn).unwrap();
        assert_eq!(status.note_count, 3);
        assert_eq!(
            status.last_workbook_import_at.as_deref(),
            Some("2026-03-03T10:00:00Z"),
            "neuester Arbeitsheft-Zeitstempel fehlt"
        );
        assert!(!status.has_bible, "ohne Import keine Bibel-DB");
    }

    #[test]
    fn bible_meta_marks_import() {
        let db = Db::open_in_memory().unwrap();
        {
            let conn = db.0.lock().unwrap();
            conn.execute(
                "INSERT INTO bible_meta (key, value) VALUES ('imported_at', '2026-04-04T08:00:00Z')",
                [],
            )
            .unwrap();
        }
        let conn = db.0.lock().unwrap();
        let status = app_status_for(&conn).unwrap();
        assert!(status.has_bible);
        assert_eq!(
            status.bible_imported_at.as_deref(),
            Some("2026-04-04T08:00:00Z")
        );
    }

    #[test]
    fn verses_alone_mark_bible_present() {
        let db = Db::open_in_memory().unwrap();
        {
            let conn = db.0.lock().unwrap();
            conn.execute(
                "INSERT INTO bible_verses (book, chapter, verse, text, text_fold) VALUES (1, 1, 1, 'Test', 'test')",
                [],
            )
            .unwrap();
        }
        let conn = db.0.lock().unwrap();
        let status = app_status_for(&conn).unwrap();
        assert!(status.has_bible, "Verse ohne Import-Merkmal zählen trotzdem");
        assert_eq!(status.bible_imported_at, None);
    }
}