//! Löschen aller lokalen Daten (Spec: settings — „Delete all local data
//! requires confirmation").
//!
//! Entfernt in einer Transaktion Notizen, Einstellungen, die lokale Bibel-
//! Datenbank und den Lesestatus. Original-Dateien und Backup-Dateien liegen
//! außerhalb des App-Datenverzeichnisses und werden nie angefasst.

use crate::db::Db;
use crate::AppError;

/// Setzt die App-Daten zurück. Idempotent: leere Tabellen sind kein Fehler.
/// Interne Funktion (testbar ohne tauri::State); transaktional — schlägt
/// eine Anweisung fehl, bleiben alle Daten unangetastet.
pub fn reset_all(conn: &mut rusqlite::Connection) -> Result<(), AppError> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM notes", [])?;
    tx.execute("DELETE FROM settings", [])?;
    tx.execute("DELETE FROM bible_verses", [])?;
    tx.execute("DELETE FROM bible_meta", [])?;
    tx.execute("DELETE FROM reading_state", [])?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn data_reset_all(db: tauri::State<Db>) -> Result<(), AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    reset_all(&mut conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn seed(db: &Db) {
        let conn = db.0.lock().unwrap();
        conn.execute(
            "INSERT INTO notes (id, title, body_json, body_text, body_text_fold, category, source_kind, created_at, updated_at)
             VALUES ('n1', 'Test', '{}', 'Test', 'test', 'Allgemein', 'manual', 't', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('autosave', 'false')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO bible_verses (book, chapter, verse, text, text_fold) VALUES (1, 1, 1, 'x', 'x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO bible_meta (key, value) VALUES ('imported_at', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO reading_state (id, book, chapter, verse, updated_at) VALUES (1, 1, 1, 1, 't')",
            [],
        )
        .unwrap();
    }

    fn count(conn: &rusqlite::Connection, table: &str) -> i64 {
        conn.query_row(
            &format!("SELECT COUNT(*) FROM {table}"),
            [],
            |row| row.get(0),
        )
        .unwrap()
    }

    #[test]
    fn reset_clears_all_user_tables() {
        let db = Db::open_in_memory().unwrap();
        seed(&db);
        {
            let mut conn = db.0.lock().unwrap();
            reset_all(&mut conn).unwrap();
        }
        {
            let conn = db.0.lock().unwrap();
            for table in ["notes", "settings", "bible_verses", "bible_meta", "reading_state"] {
                assert_eq!(count(&conn, table), 0, "{table} nicht geleert");
            }
        }
        // Idempotent: zweiter Aufruf ohne Fehler.
        {
            let mut conn = db.0.lock().unwrap();
            reset_all(&mut conn).unwrap();
        }
    }

    #[test]
    fn reset_rolls_back_on_failure() {
        let db = Db::open_in_memory().unwrap();
        seed(&db);
        // Eine Tabelle entfernen lässt die letzte Anweisung der Sequenz
        // fehlschlagen; die Transaktion muss alle vorherigen Löschungen
        // zurückrollen.
        {
            let conn = db.0.lock().unwrap();
            conn.execute("DROP TABLE reading_state", []).unwrap();
        }
        {
            let mut conn = db.0.lock().unwrap();
            let err = reset_all(&mut conn).err();
            assert!(err.is_some(), "Fehler hätte eintreten müssen");
        }
        let conn = db.0.lock().unwrap();
        assert_eq!(count(&conn, "notes"), 1, "Rollback fehlt: Notizen gelöscht");
        assert_eq!(count(&conn, "settings"), 1, "Rollback fehlt: Einstellungen gelöscht");
        assert_eq!(count(&conn, "bible_verses"), 1, "Rollback fehlt: Bibelverse gelöscht");
        assert_eq!(count(&conn, "bible_meta"), 1, "Rollback fehlt: Meta gelöscht");
    }
}