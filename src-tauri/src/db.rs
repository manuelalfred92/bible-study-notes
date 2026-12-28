//! SQLite-Initialisierung mit versionierten Migrationen (`PRAGMA user_version`).
//! Die Datenbank liegt im App-Datenverzeichnis; es werden keine Inhalte
//! gebündelt — die lokale Bibel entsteht erst durch den NWT-Import.

use std::path::Path;
use std::sync::Mutex;
use rusqlite::Connection;

/// Aktueller Schema-Stand; neue Migrationen erhöhen die Zahl um 1.
pub const SCHEMA_VERSION: i32 = 3;

const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    body_json TEXT NOT NULL,
    body_text TEXT NOT NULL,
    body_text_fold TEXT NOT NULL,
    category TEXT NOT NULL CHECK (category IN ('Allgemein', 'Arbeitsheft', 'Kongress')),
    source_kind TEXT NOT NULL DEFAULT 'manual'
        CHECK (source_kind IN ('manual', 'paste', 'workbook')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_notes_category ON notes(category);
CREATE INDEX IF NOT EXISTS idx_notes_updated_at ON notes(updated_at);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS bible_meta (
    key TEXT PRIMARY KEY,
    value TEXT
);

CREATE TABLE IF NOT EXISTS bible_verses (
    book INTEGER NOT NULL,
    chapter INTEGER NOT NULL,
    verse INTEGER NOT NULL,
    text TEXT NOT NULL,
    text_fold TEXT NOT NULL,
    PRIMARY KEY (book, chapter, verse)
);
CREATE INDEX IF NOT EXISTS idx_bible_verses_fold ON bible_verses(text_fold);

CREATE TABLE IF NOT EXISTS reading_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    book INTEGER,
    chapter INTEGER,
    verse INTEGER,
    updated_at TEXT
);
"#;

/// v3: eigene Tags der Nutzerin (Spec: notes — User-defined tags).
/// `name_fold` macht die Eindeutigkeit unabhängig von Groß-/Kleinschreibung
/// und Umlauten (gespeichert wird der Name wie eingegeben); `note_tags` ist
/// die Zuordnungstabelle mit Kaskade in beide Richtungen.
const SCHEMA_V3: &str = r#"
CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    name_fold TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_tags_name_fold ON tags(name_fold);
CREATE TABLE IF NOT EXISTS note_tags (
    note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (note_id, tag_id)
);
CREATE INDEX IF NOT EXISTS idx_note_tags_tag ON note_tags(tag_id);
"#;

pub struct Db(pub Mutex<Connection>);

impl Db {
    /// Öffnet (oder legt) die Datenbank unter `path` und migriert sie.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    /// Nur für Tests: Datenbank im Speicher ohne Datei.
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        let mut conn = conn;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        migrate(&mut conn)?;
        Ok(Db(Mutex::new(conn)))
    }
}

/// Wendet alle ausstehenden Migrationen an. Idempotent und transaktional.
pub fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let mut version: i32 = conn.pragma_query_value(None, "user_version", |row| {
        row.get(0)
    })?;
    if version < 1 {
        let tx = conn.transaction()?;
        tx.execute_batch(SCHEMA_V1)?;
        // Nur auf 1 setzen: danach läuft die v2-Migration ganz normal an,
        // damit frische Datenbanken denselben Weg wie Altbestände nehmen.
        tx.execute("PRAGMA user_version = 1", [])?;
        tx.commit()?;
        version = 1;
    }
    if version < 2 {
        // v2: `title_fold` — die Suche durchsuchtTitel UND Text (Spec: notes).
        // Das Falten (NFD, ß→ss) macht Rust; SQLite hat kein Äquivalent.
        let tx = conn.transaction()?;
        tx.execute(
            "ALTER TABLE notes ADD COLUMN title_fold TEXT NOT NULL DEFAULT ''",
            [],
        )?;
        let mut stmt = tx.prepare("SELECT id, title FROM notes")?;
        let rows: Vec<(String, String)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(Result::ok)
            .collect();
        drop(stmt);
        for (id, title) in rows {
            let folded = crate::notes::fold_text(&title);
            tx.execute(
                "UPDATE notes SET title_fold = ?1 WHERE id = ?2",
                rusqlite::params![folded, id],
            )?;
        }
        tx.execute(&format!("PRAGMA user_version = {SCHEMA_VERSION}"), [])?;
        tx.commit()?;
    }
    if version < 3 {
        // v3: Tags (eigene Schlagworte der Nutzerin) + Zuordnungstabelle.
        // Rein additiv: bestehende Notizen und Einstellungen bleiben unangetastet.
        let tx = conn.transaction()?;
        tx.execute_batch(SCHEMA_V3)?;
        tx.execute(&format!("PRAGMA user_version = {SCHEMA_VERSION}"), [])?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    fn temp_db_path(name: &str) -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("bns-db-test-{}-{}.db", name, std::process::id()));
        path
    }

    #[test]
    fn fresh_db_has_all_tables_and_version() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.0.lock().unwrap();
        for table in [
            "notes",
            "settings",
            "bible_meta",
            "bible_verses",
            "reading_state",
            "tags",
            "note_tags",
        ] {
            let count: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    params![table],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(count, 1, "Tabelle {table} fehlt");
        }
        let version: i32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn reopen_preserves_data_and_version() {
        let path = temp_db_path("reopen");
        let _ = std::fs::remove_file(&path);
        {
            let db = Db::open(&path).unwrap();
            let conn = db.0.lock().unwrap();
            conn.execute(
                "INSERT INTO notes (id, title, body_json, body_text, body_text_fold, category, source_kind, created_at, updated_at)
                 VALUES ('n1', 'Test', '{\"type\":\"doc\"}', 'Test', 'test', 'Allgemein', 'manual', 't', 't')",
                [],
            )
            .unwrap();
        } // Verbindung schließen
        {
            let db = Db::open(&path).unwrap();
            let conn = db.0.lock().unwrap();
            let title: String = conn
                .query_row("SELECT title FROM notes WHERE id='n1'", [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(title, "Test");
            let version: i32 = conn
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .unwrap();
            assert_eq!(version, SCHEMA_VERSION);
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn migration_v2_backfills_title_fold() {
        let path = temp_db_path("v2-backfill");
        let _ = std::fs::remove_file(&path);
        {
            // Altbestand simulieren: v1-Schema ohne title_fold, Version 1.
            let conn = rusqlite::Connection::open(&path).unwrap();
            conn.execute_batch(SCHEMA_V1).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
            conn.execute(
                "INSERT INTO notes (id, title, body_json, body_text, body_text_fold, category, source_kind, created_at, updated_at)
                 VALUES ('old1', 'Grüße ß', '{}', 'x', 'x', 'Allgemein', 'manual', 't', 't')",
                [],
            )
            .unwrap();
        }
        {
            let db = Db::open(&path).unwrap();
            let conn = db.0.lock().unwrap();
            let fold: String = conn
                .query_row("SELECT title_fold FROM notes WHERE id='old1'", [], |row| {
                    row.get(0)
                })
                .unwrap();
            // „Grüße ß" → ß→ss, Umlaut fällt, Kleinschreibung: "grusse ss".
            assert_eq!(fold, "grusse ss");
            let version: i32 = conn
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .unwrap();
            assert_eq!(version, SCHEMA_VERSION);
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn migrate_is_idempotent() {
        let db = Db::open_in_memory().unwrap();
        let mut conn = db.0.lock().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();
        let version: i32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn migration_v3_adds_tags_tables_and_keeps_notes() {
        let path = temp_db_path("v3-tags");
        let _ = std::fs::remove_file(&path);
        {
            // Altbestand simulieren: v1-Schema plus title_fold (entspricht v2).
            let conn = rusqlite::Connection::open(&path).unwrap();
            conn.execute_batch(SCHEMA_V1).unwrap();
            conn.execute(
                "ALTER TABLE notes ADD COLUMN title_fold TEXT NOT NULL DEFAULT ''",
                [],
            )
            .unwrap();
            conn.pragma_update(None, "user_version", 2).unwrap();
            conn.execute(
                "INSERT INTO notes (id, title, body_json, body_text, body_text_fold, category, source_kind, created_at, updated_at)
                 VALUES ('keep1', 'Bestand', '{}', 'x', 'x', 'Allgemein', 'manual', 't', 't')",
                [],
            )
            .unwrap();
        }
        {
            let db = Db::open(&path).unwrap();
            let conn = db.0.lock().unwrap();
            // Bestandsnotiz bleibt erhalten, die neuen Tabellen existieren.
            let title: String = conn
                .query_row("SELECT title FROM notes WHERE id='keep1'", [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(title, "Bestand");
            for table in ["tags", "note_tags"] {
                let count: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                        params![table],
                        |row| row.get(0),
                    )
                    .unwrap();
                assert_eq!(count, 1, "Tabelle {table} fehlt");
            }
            let version: i32 = conn
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .unwrap();
            assert_eq!(version, SCHEMA_VERSION);
        }
        let _ = std::fs::remove_file(&path);
    }
}