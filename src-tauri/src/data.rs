//! Löschen aller lokalen Daten (Spec: settings — „Delete all local data
//! requires confirmation", „Ask about Bible when deleting all data").
//!
//! Entfernt in einer Transaktion Notizen, Tags, Einstellungen und den
//! Lesestatus; die lokale Bibel-Datenbank nur, wenn der Nutzer ihr Löschen
//! bestätigt (`include_bible`). Original-Dateien und Backup-Dateien liegen
//! außerhalb des App-Datenverzeichnisses und werden nie angefasst.

use crate::db::Db;
use crate::AppError;

/// Setzt die App-Daten zurück. Idempotent: leere Tabellen sind kein Fehler.
/// `include_bible` steuert, ob die importierte Bibel-Datenbank (`bible_verses`
/// + `bible_meta`) mit gelöscht wird — bei `false` bleibt sie nutzbar.
/// Interne Funktion (testbar ohne tauri::State); transaktional — schlägt eine
/// Anweisung fehl, bleiben alle Daten unangetastet.
pub fn reset_all(
    conn: &mut rusqlite::Connection,
    include_bible: bool,
) -> Result<(), AppError> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM notes", [])?;
    // Tags inklusive Zuordnungen entfernen (note_tags cascaded über beide FK);
    // sonst tauchen Tags nach einem Neustart wieder auf.
    tx.execute("DELETE FROM tags", [])?;
    // Ordner entfernen (Spec: settings — „Alle lokalen Daten löschen“).
    // `parent_id … ON DELETE RESTRICT` lässt nur von unten nach oben löschen:
    // Blätter (nicht als Parentreferenz vorkommend) zuerst, dann die nächste
    // Ebene, bis die Tabelle leer ist. `NOT EXISTS` statt `NOT IN`, weil die
    // Parent-Spalte NULL enthält und `NOT IN` damit nie wahr wäre.
    loop {
        let removed = tx.execute(
            "DELETE FROM folders WHERE NOT EXISTS (SELECT 1 FROM folders AS c WHERE c.parent_id = folders.id)",
            [],
        )?;
        if removed == 0 {
            break;
        }
    }
    tx.execute("DELETE FROM settings", [])?;
    tx.execute("DELETE FROM reading_state", [])?;
    if include_bible {
        tx.execute("DELETE FROM bible_verses", [])?;
        tx.execute("DELETE FROM bible_meta", [])?;
    }
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn data_reset_all(db: tauri::State<Db>, include_bible: bool) -> Result<(), AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    reset_all(&mut conn, include_bible)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn seed(db: &Db) {
        let conn = db.0.lock().unwrap();
        conn.execute(
            "INSERT INTO notes (id, title, body_json, body_text, body_text_fold, source_kind, created_at, updated_at)
             VALUES ('n1', 'Test', '{}', 'Test', 'test', 'manual', 't', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO tags (id, name, name_fold, created_at) VALUES ('t1', 'Studium', 'studium', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO note_tags (note_id, tag_id) VALUES ('n1', 't1')",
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
        // Ordner mit Inhalt: reset muss auch die folders-Tabelle leeren.
        conn.execute(
            "INSERT INTO folders (id, name, name_fold, parent_id, created_at) VALUES ('f1', 'Studium', 'studium', NULL, 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO folders (id, name, name_fold, parent_id, created_at) VALUES ('f2', 'Briefe', 'briefe', 'f1', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "UPDATE notes SET folder_id = 'f1' WHERE id = 'n1'",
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
            reset_all(&mut conn, true).unwrap();
        }
        {
            let conn = db.0.lock().unwrap();
            for table in [
                "notes",
                "settings",
                "tags",
                "note_tags",
                "folders",
                "bible_verses",
                "bible_meta",
                "reading_state",
            ] {
                assert_eq!(count(&conn, table), 0, "{table} nicht geleert");
            }
        }
        // Idempotent: zweiter Aufruf ohne Fehler.
        {
            let mut conn = db.0.lock().unwrap();
            reset_all(&mut conn, true).unwrap();
        }
    }

    #[test]
    fn reset_without_bible_keeps_bible_usable() {
        let db = Db::open_in_memory().unwrap();
        seed(&db);
        {
            let mut conn = db.0.lock().unwrap();
            reset_all(&mut conn, false).unwrap();
        }
        {
            let conn = db.0.lock().unwrap();
            // Notizen, Tags, Ordner, Einstellungen und Lesestatus sind weg …
            for table in ["notes", "settings", "tags", "note_tags", "folders", "reading_state"] {
                assert_eq!(count(&conn, table), 0, "{table} nicht geleert");
            }
            // … die Bibel bleibt erhalten (Spec: settings — Keep the Bible).
            assert_eq!(count(&conn, "bible_verses"), 1, "Bibelverse dürfen nicht fehlen");
            assert_eq!(count(&conn, "bible_meta"), 1, "Bibel-Meta darf nicht fehlen");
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
            let err = reset_all(&mut conn, true).err();
            assert!(err.is_some(), "Fehler hätte eintreten müssen");
        }
        let conn = db.0.lock().unwrap();
        assert_eq!(count(&conn, "notes"), 1, "Rollback fehlt: Notizen gelöscht");
        assert_eq!(count(&conn, "settings"), 1, "Rollback fehlt: Einstellungen gelöscht");
        // 4 = drei Seed-Kategorien (v4) + das gesäte „Studium“.
        assert_eq!(count(&conn, "tags"), 4, "Rollback fehlt: Tags gelöscht");
        assert_eq!(count(&conn, "bible_verses"), 1, "Rollback fehlt: Bibelverse gelöscht");
        assert_eq!(count(&conn, "bible_meta"), 1, "Rollback fehlt: Meta gelöscht");
    }
}