//! Zugriff auf die lokal importierte Bibel-Datenbank (NWT).
//!
//! Task 7.5/7.7/7.9 brauchen Zwei Dinge aus der importierten NWT:
//! - den Vers-Text für eine Spanne (Zitat-Einfüge-Service, „Vers-Text als
//!   Zitat einfügen"),
//! - die Vers-Anzahl pro Kapitel (Vers-Raster im Referenz-Picker).
//!
//! Task 8.1 erweitert dieses Modul um die komplette Referenz-Auflösung
//! (Text + Bereiche + Kapitel-Kontext + Notiz-Referenz-Position).
//! Ohne Import liefern alle Befehle `None`/leere Ergebnisse — die App
//! bleibt funktionsfähig und zeigt die Import-Aufforderung.

use rusqlite::params;

use crate::db::Db;
use crate::AppError;

/// Kern-Logik: Vers-Texte einer Spanne (inklusive) als zusammenhängenden
/// Text. Gibt `None` zurück, wenn die NWT fehlt oder die Spanne leer ist.
pub(crate) fn verse_text(
    conn: &rusqlite::Connection,
    book: u8,
    chapter: u16,
    from: u16,
    to: u16,
) -> Result<Option<String>, AppError> {
    if to < from {
        return Ok(None);
    }
    let mut stmt = conn
        .prepare(
            "SELECT text FROM bible_verses
             WHERE book = ?1 AND chapter = ?2 AND verse >= ?3 AND verse <= ?4
             ORDER BY verse",
        )
        .map_err(AppError::Db)?;
    let rows = stmt
        .query_map(
            params![book as i64, chapter as i64, from as i64, to as i64],
            |row| row.get::<_, String>(0),
        )
        .map_err(AppError::Db)?;
    let mut parts: Vec<String> = Vec::new();
    for text in rows {
        parts.push(text.map_err(AppError::Db)?);
    }
    if parts.is_empty() {
        Ok(None)
    } else {
        Ok(Some(parts.join(" ")))
    }
}

/// Kern-Logik: höchste Versnummer eines Kapitels (Vers-Obergrenze im Picker).
/// `None` = Kapitel unbekannt/leer (NWT nicht importiert).
pub(crate) fn chapter_verse_count(
    conn: &rusqlite::Connection,
    book: u8,
    chapter: u16,
) -> Result<Option<u16>, AppError> {
    let max: Option<i64> = conn
        .query_row(
            "SELECT MAX(verse) FROM bible_verses WHERE book = ?1 AND chapter = ?2",
            params![book as i64, chapter as i64],
            |row| row.get(0),
        )
        .map_err(AppError::Db)?;
    Ok(max.and_then(|m| u16::try_from(m).ok()))
}

/// Vers-Text einer Spanne (inklusive). `None`, wenn die NWT fehlt oder die
/// Spanne keine Verse enthält — die UI zeigt dann die Import-Aufforderung
/// bzw. fügt nur die Referenz ein.
#[tauri::command]
pub fn bible_verse_text(
    db: tauri::State<Db>,
    book: u8,
    chapter: u16,
    from: u16,
    to: u16,
) -> Result<Option<String>, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    verse_text(&conn, book, chapter, from, to)
}

/// Vers-Anzahl eines Kapitels (für das Vers-Raster im Picker).
/// `None` = NWT nicht importiert oder Kapitel leer.
#[tauri::command]
pub fn bible_chapter_verse_count(
    db: tauri::State<Db>,
    book: u8,
    chapter: u16,
) -> Result<Option<u16>, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    chapter_verse_count(&conn, book, chapter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn test_db() -> Db {
        static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("bnotes-bible-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("test-{n}.db"));
        let _ = std::fs::remove_file(&path);
        Db::open(&path).unwrap()
    }

    fn seed_verses(db: &Db) {
        let conn = db.0.lock().unwrap();
        conn.execute(
            "INSERT INTO bible_verses (book, chapter, verse, text, text_fold) VALUES
             (19, 37, 10, 'Noch eine kleine Weile, und der Gottlose ist nicht mehr.', 'noch eine kleine weile'),
             (19, 37, 11, 'Er wird begraben werden.', 'er wird begraben werden'),
             (19, 37, 12, 'Und der Gottlose wird auferstehen am Ende.', 'und der Gottlose wird auferstehen')",
            [],
        )
        .unwrap();
    }

    #[test]
    fn vers_text_einfach_und_spanne() {
        let db = test_db();
        seed_verses(&db);
        let conn = db.0.lock().unwrap();
        let t = verse_text(&conn, 19, 37, 11, 11).unwrap();
        assert_eq!(t.as_deref(), Some("Er wird begraben werden."));
        let t = verse_text(&conn, 19, 37, 10, 12).unwrap();
        assert_eq!(
            t.as_deref(),
            Some("Noch eine kleine Weile, und der Gottlose ist nicht mehr. Er wird begraben werden. Und der Gottlose wird auferstehen am Ende.")
        );
    }

    #[test]
    fn vers_text_fehlend_oder_leer() {
        let db = test_db();
        {
            let conn = db.0.lock().unwrap();
            // Ohne Import: kein Vers.
            assert_eq!(verse_text(&conn, 19, 37, 10, 12).unwrap(), None);
        }
        // Lock wieder freigeben: seed_verses sperrt selbst (kein reentrant).
        seed_verses(&db);
        let conn = db.0.lock().unwrap();
        // Spanne außerhalb: leer.
        assert_eq!(verse_text(&conn, 19, 37, 20, 25).unwrap(), None);
        // Umgekehrte Spanne: ungültig.
        assert_eq!(verse_text(&conn, 19, 37, 12, 10).unwrap(), None);
        // Anderes Buch: leer.
        assert_eq!(verse_text(&conn, 1, 1, 1, 5).unwrap(), None);
    }

    #[test]
    fn vers_anzahl_pro_kapitel() {
        let db = test_db();
        seed_verses(&db);
        let conn = db.0.lock().unwrap();
        assert_eq!(chapter_verse_count(&conn, 19, 37).unwrap(), Some(12));
        assert_eq!(chapter_verse_count(&conn, 19, 38).unwrap(), None);
        assert_eq!(chapter_verse_count(&conn, 20, 1).unwrap(), None);
    }
}