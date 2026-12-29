//! Eigene Tags der Nutzerin (Spec: notes — User-defined tags).
//!
//! Tags sind Nutzer-Metadaten (keine importierten Inhalte): anlegen,
//! umbenennen, löschen, Notizen zuordnen, nach Tag filtern und nur
//! getaggte Notizen löschen. Die Eindeutigkeit läuft über `name_fold`
//! (Groß-/Kleinschreibung und Umlauten egal); gespeichert wird der Name
//! wie eingegeben.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use uuid::Uuid;

use crate::db::Db;
use crate::notes::{fold_text, now_rfc3339};
use crate::AppError;

/// Tag-Namen-Längenlimit (kurze Schlagworte, Spec: notes).
const TAG_NAME_MAX: usize = 40;

#[derive(Serialize, Clone)]
pub struct Tag {
    pub id: String,
    pub name: String,
}

/// Namen prüfen: nicht leer, nicht zu lang; zurück kommt die getrimmte Fassung.
/// Sichtbare Meldung sagt „Kategorie" (UI-Bezeichnung), intern bleibt „tag".
fn validate_tag_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput(
            "Der Kategorie-Name darf nicht leer sein.".into(),
        ));
    }
    if trimmed.chars().count() > TAG_NAME_MAX {
        return Err(AppError::InvalidInput(format!(
            "Der Kategorie-Name darf höchstens {TAG_NAME_MAX} Zeichen lang sein."
        )));
    }
    Ok(trimmed.to_string())
}

/// Liefert den Fehler für einen bereits vergebenen Namen (faltet
/// Groß-/Kleinschreibung und Umlaute zusammen); `except_id` umgeht den
/// eigenen Namen beim Umbenennen.
fn ensure_name_free(
    conn: &rusqlite::Connection,
    fold: &str,
    except_id: Option<&str>,
) -> Result<(), AppError> {
    let existing: Option<String> = match except_id {
        None => conn
            .query_row("SELECT id FROM tags WHERE name_fold = ?1", params![fold], |row| {
                row.get(0)
            })
            .optional()?,
        Some(id) => conn
            .query_row(
                "SELECT id FROM tags WHERE name_fold = ?1 AND id <> ?2",
                params![fold, id],
                |row| row.get(0),
            )
            .optional()?,
    };
    if existing.is_some() {
        return Err(AppError::InvalidInput(
            "Eine Kategorie mit diesem Namen existiert bereits.".into(),
        ));
    }
    Ok(())
}

/// Listet alle Tags alphabetisch (Unabhängig von Umlauten/Großraum).
pub fn list_tags(conn: &rusqlite::Connection) -> Result<Vec<Tag>, AppError> {
    let mut stmt = conn.prepare("SELECT id, name FROM tags ORDER BY name")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

#[tauri::command]
pub fn tags_list(db: tauri::State<Db>) -> Result<Vec<Tag>, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    list_tags(&conn)
}

/// Legt einen Tag an. Interne Funktion (testbar ohne tauri::State).
pub fn create_tag(conn: &rusqlite::Connection, name: &str) -> Result<Tag, AppError> {
    let name = validate_tag_name(name)?;
    let fold = fold_text(&name);
    ensure_name_free(conn, &fold, None)?;
    let id = Uuid::new_v4().to_string();
    let now = now_rfc3339();
    conn.execute(
        "INSERT INTO tags (id, name, name_fold, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, name, fold, now],
    )?;
    Ok(Tag { id, name })
}

/// Get-or-Create über `name_fold`: liefert den Tag mit diesem Namen
/// (Groß-/Kleinschreibung und Umlauten egal) und legt ihn an, falls er
/// fehlt — im Gegensatz zu `create_tag` ohne Fehler bei Dubletten. So
/// bleiben Importe robust, auch wenn die Nutzerin das Tag zuvor gelöscht
/// oder umbenannt hat (Spec: content-import — MWB-Import „Arbeitsheft").
pub fn get_or_create_tag(
    conn: &rusqlite::Connection,
    name: &str,
) -> Result<Tag, AppError> {
    let name = validate_tag_name(name)?;
    let fold = fold_text(&name);
    let existing: Option<Tag> = conn
        .query_row(
            "SELECT id, name FROM tags WHERE name_fold = ?1",
            params![fold],
            |row| Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
            }),
        )
        .optional()?;
    if let Some(tag) = existing {
        return Ok(tag);
    }
    let id = Uuid::new_v4().to_string();
    let now = now_rfc3339();
    conn.execute(
        "INSERT INTO tags (id, name, name_fold, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, name, fold, now],
    )?;
    Ok(Tag { id, name })
}

#[tauri::command]
pub fn tags_create(db: tauri::State<Db>, name: String) -> Result<Tag, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    create_tag(&conn, &name)
}

/// Benennt einen Tag um; die ID (und damit Zuordnungen) bleibt gleich.
pub fn rename_tag(
    conn: &rusqlite::Connection,
    id: &str,
    name: &str,
) -> Result<Tag, AppError> {
    let name = validate_tag_name(name)?;
    let fold = fold_text(&name);
    let exists: Option<String> = conn
        .query_row("SELECT id FROM tags WHERE id = ?1", params![id], |row| {
            row.get(0)
        })
        .optional()?;
    if exists.is_none() {
        return Err(AppError::NotFound(id.to_string()));
    }
    ensure_name_free(conn, &fold, Some(id))?;
    conn.execute(
        "UPDATE tags SET name = ?1, name_fold = ?2 WHERE id = ?3",
        params![name, fold, id],
    )?;
    Ok(Tag {
        id: id.to_string(),
        name,
    })
}

#[tauri::command]
pub fn tags_rename(
    db: tauri::State<Db>,
    id: String,
    name: String,
) -> Result<Tag, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    rename_tag(&conn, &id, &name)
}

/// Löscht einen Tag; Zuordnungen verschwinden per Kaskade (note_tags).
pub fn delete_tag(conn: &rusqlite::Connection, id: &str) -> Result<(), AppError> {
    let changed = conn.execute("DELETE FROM tags WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound(id.to_string()));
    }
    Ok(())
}

#[tauri::command]
pub fn tags_delete(db: tauri::State<Db>, id: String) -> Result<(), AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    delete_tag(&conn, &id)
}

/// Tags einer Notiz lesen (Reihenfolge: Name).
pub fn note_tags(conn: &rusqlite::Connection, note_id: &str) -> Result<Vec<Tag>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name FROM note_tags nt JOIN tags t ON t.id = nt.tag_id
         WHERE nt.note_id = ?1 ORDER BY t.name",
    )?;
    let rows = stmt
        .query_map(params![note_id], |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Ersetzt die Tag-Zuordnung einer Notiz komplett. Interne Funktion.
pub fn set_note_tags(
    conn: &mut rusqlite::Connection,
    note_id: &str,
    tag_ids: &[String],
) -> Result<Vec<Tag>, AppError> {
    let note_exists: Option<String> = conn
        .query_row("SELECT id FROM notes WHERE id = ?1", params![note_id], |row| {
            row.get(0)
        })
        .optional()?;
    if note_exists.is_none() {
        return Err(AppError::NotFound(note_id.to_string()));
    }
    // Alle Ziel-Tags müssen existieren (sonst wäre die Zuordnung ungültig).
    for tag_id in tag_ids {
        let exists: Option<String> = conn
            .query_row("SELECT id FROM tags WHERE id = ?1", params![tag_id], |row| {
                row.get(0)
            })
            .optional()?;
        if exists.is_none() {
            return Err(AppError::NotFound(format!("Kategorie {tag_id}")));
        }
    }
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM note_tags WHERE note_id = ?1", params![note_id])?;
    for tag_id in tag_ids {
        tx.execute(
            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
            params![note_id, tag_id],
        )?;
    }
    tx.commit()?;
    note_tags(conn, note_id)
}

#[tauri::command]
pub fn notes_set_tags(
    db: tauri::State<Db>,
    note_id: String,
    tag_ids: Vec<String>,
) -> Result<Vec<Tag>, AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    set_note_tags(&mut conn, &note_id, &tag_ids)
}

/// Löscht ausschließlich die Notizen eines Tags; liefert die Anzahl.
/// Unbekannter Tag ist ein Fehler (nicht „0 gelöscht“).
pub fn delete_notes_by_tag(conn: &rusqlite::Connection, tag_id: &str) -> Result<usize, AppError> {
    let tag_exists: Option<String> = conn
        .query_row("SELECT id FROM tags WHERE id = ?1", params![tag_id], |row| {
            row.get(0)
        })
        .optional()?;
    if tag_exists.is_none() {
        return Err(AppError::NotFound(format!("Kategorie {tag_id}")));
    }
    let count = conn.execute(
        "DELETE FROM notes WHERE id IN (SELECT note_id FROM note_tags WHERE tag_id = ?1)",
        params![tag_id],
    )?;
    Ok(count)
}

#[tauri::command]
pub fn notes_delete_by_tag(
    db: tauri::State<Db>,
    tag_id: String,
) -> Result<usize, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    delete_notes_by_tag(&conn, &tag_id)
}

/// Notiz-Zähler pro Tag für den Tag-Filter (Spec: notes — Tag-Filter
/// mit Zähler). Optional mit demselben Suchfilter wie die Liste, damit
/// die Zähler zum sichtbaren Trefferstand passen. Liefert
/// Tag-Kennung → Anzahl; Tags ohne Treffer fehlen in der Karte.
pub fn tag_counts(
    conn: &rusqlite::Connection,
    query: Option<&str>,
) -> Result<std::collections::HashMap<String, i64>, AppError> {
    let has_query = query.map(|q| !q.trim().is_empty()).unwrap_or(false);
    let mut sql = String::from(
        "SELECT nt.tag_id, COUNT(*) FROM note_tags nt
         JOIN notes n ON n.id = nt.note_id WHERE 1=1",
    );
    let mut params: Vec<String> = Vec::new();
    if has_query {
        let like = format!("%{}%", fold_text(query.unwrap().trim()));
        params.push(like.clone());
        params.push(like);
        sql.push_str(
            " AND (n.body_text_fold LIKE ?1 ESCAPE '\\' OR n.title_fold LIKE ?2 ESCAPE '\\')",
        );
    }
    sql.push_str(" GROUP BY nt.tag_id");
    let mut stmt = conn.prepare(&sql)?;
    let rows: Vec<(String, i64)> = stmt
        .query_map(rusqlite::params_from_iter(params.iter()), |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows.into_iter().collect())
}

#[tauri::command]
pub fn notes_tag_counts(
    db: tauri::State<Db>,
    query: Option<String>,
) -> Result<std::collections::HashMap<String, i64>, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    tag_counts(&conn, query.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;
    use crate::notes::create_note;

    fn test_db() -> Db {
        Db::open_in_memory().unwrap()
    }

    fn make_note(conn: &mut rusqlite::Connection, title: &str) -> String {
        let note = create_note(
            conn,
            crate::notes::NoteCreateInput {
                title: title.to_string(),
                body_json: serde_json::json!({
                    "type": "doc",
                    "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": title }] }]
                }),
                source_kind: None,
                tags: None,
                folder_id: None,
            },
        )
        .unwrap();
        note.id
    }

    #[test]
    fn create_and_list_tags_sorted() {
        let db = test_db();
        let conn = db.0.lock().unwrap();
        create_tag(&conn, "Studie").unwrap();
        create_tag(&conn, "Vortrag").unwrap();
        let tags = list_tags(&conn).unwrap();
        let names: Vec<&str> = tags.iter().map(|t| t.name.as_str()).collect();
        // Die drei Seed-Kategorien sind bei der Initialisierung schon als
        // Tags vorhanden; die neuen stehen alphabetisch dahinter.
        assert_eq!(
            names,
            vec!["Allgemein", "Arbeitsheft", "Kongress", "Studie", "Vortrag"]
        );
    }

    #[test]
    fn get_or_create_tag_reuses_and_creates() {
        let db = test_db();
        let conn = db.0.lock().unwrap();
        // Vorhandenen Tag wiederverwenden (Faltung: „studie" = „STUDIE").
        let existing = create_tag(&conn, "Studie").unwrap();
        let found = get_or_create_tag(&conn, "STUDIE").unwrap();
        assert_eq!(found.id, existing.id);
        // Fehlt der Tag, wird er angelegt — ohne Fehler.
        let created = get_or_create_tag(&conn, "Vortrag").unwrap();
        assert_eq!(created.name, "Vortrag");
        let again = get_or_create_tag(&conn, "vortrag").unwrap();
        assert_eq!(again.id, created.id, "zweiter Aufruf findet den Tag");
        // Leere Namen bleiben unzulässig.
        assert!(get_or_create_tag(&conn, "   ").is_err());
    }

    #[test]
    fn tag_name_uniqueness_folds_case_and_umlaute() {
        let db = test_db();
        let conn = db.0.lock().unwrap();
        create_tag(&conn, "Studie").unwrap();
        // Groß-/Kleinschreibung und Umlautfaltung: „STÜDIE“ faltet auf
        // denselben Schlüssel wie „studie“? „ü“ faltet zu „u“, also ja.
        let err = create_tag(&conn, "STUDIE").err();
        assert!(err.is_some(), "Duplikat (Großraum) hätte fehlschlagen müssen");
        let err = create_tag(&conn, "Stüdie").err();
        assert!(err.is_some(), "Duplikat (Umlaut) hätte fehlschlagen müssen");
        // Ein anderer Name geht klar.
        create_tag(&conn, "Vortrag").unwrap();
        // Leere und überlange Namen werden abgelehnt.
        assert!(create_tag(&conn, "   ").is_err());
        let long = "x".repeat(TAG_NAME_MAX + 1);
        assert!(create_tag(&conn, &long).is_err());
    }

    #[test]
    fn rename_keeps_id_and_blocks_duplicates() {
        let db = test_db();
        let conn = db.0.lock().unwrap();
        let tag = create_tag(&conn, "Studie").unwrap();
        create_tag(&conn, "Vortrag").unwrap();
        let renamed = rename_tag(&conn, &tag.id, "Bibelstudium").unwrap();
        assert_eq!(renamed.id, tag.id);
        assert_eq!(renamed.name, "Bibelstudium");
        // Umbenennen auf einen existierenden Namen (anderen Tag) fehlschlägt.
        assert!(rename_tag(&conn, &tag.id, "Vortrag").is_err());
        // Unbekannter Tag: Fehler.
        assert!(rename_tag(&conn, "gibts-nicht", "X").is_err());
    }

    #[test]
    fn delete_tag_cascades_note_tags() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let note_id = make_note(&mut conn, "Notiz");
        let tag = create_tag(&conn, "Studie").unwrap();
        set_note_tags(&mut conn, &note_id, &[tag.id.clone()]).unwrap();
        delete_tag(&conn, &tag.id).unwrap();
        // Zuordnung weg, Notiz bleibt.
        let links: i64 = conn
            .query_row("SELECT COUNT(*) FROM note_tags", [], |row| row.get(0))
            .unwrap();
        assert_eq!(links, 0);
        let notes: i64 = conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(notes, 1);
        assert!(delete_tag(&conn, &tag.id).is_err(), "Doppellöschen: NotFound");
    }

    #[test]
    fn delete_note_cascades_note_tags() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let note_id = make_note(&mut conn, "Notiz");
        let tag = create_tag(&conn, "Studie").unwrap();
        set_note_tags(&mut conn, &note_id, &[tag.id.clone()]).unwrap();
        crate::notes::delete_note(&conn, &note_id).unwrap();
        let links: i64 = conn
            .query_row("SELECT COUNT(*) FROM note_tags", [], |row| row.get(0))
            .unwrap();
        assert_eq!(links, 0, "note_tags muss per Kaskade verschwinden");
    }

    #[test]
    fn set_note_tags_replaces_and_validates() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let note_id = make_note(&mut conn, "Notiz");
        let a = create_tag(&conn, "A").unwrap();
        let b = create_tag(&conn, "B").unwrap();
        set_note_tags(&mut conn, &note_id, &[a.id.clone(), b.id.clone()]).unwrap();
        let tags = note_tags(&conn, &note_id).unwrap();
        assert_eq!(tags.len(), 2);
        // Ersetzen (nur noch B).
        set_note_tags(&mut conn, &note_id, &[b.id.clone()]).unwrap();
        let tags = note_tags(&conn, &note_id).unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "B");
        // Ungültige Notiz / ungültiger Tag.
        assert!(set_note_tags(&mut conn, "gibts-nicht", &[]).is_err());
        assert!(set_note_tags(&mut conn, &note_id, &["gibts-nicht".to_string()]).is_err());
        // Leere Liste ist erlaubt (alle Tags entfernt).
        set_note_tags(&mut conn, &note_id, &[]).unwrap();
        assert!(note_tags(&conn, &note_id).unwrap().is_empty());
    }

    #[test]
    fn delete_notes_by_tag_removes_only_tagged() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let tagged = make_note(&mut conn, "Getaggte Notiz");
        let untagged = make_note(&mut conn, "Ohne Tag");
        let tag = create_tag(&conn, "Studie").unwrap();
        set_note_tags(&mut conn, &tagged, &[tag.id.clone()]).unwrap();
        let removed = delete_notes_by_tag(&conn, &tag.id).unwrap();
        assert_eq!(removed, 1);
        let remaining: Vec<String> = {
            let mut stmt = conn.prepare("SELECT id FROM notes").unwrap();
            stmt.query_map([], |row| row.get(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        assert_eq!(remaining, vec![untagged]);
        // Unbekannter Tag: Fehler, nicht „0 gelöscht“.
        assert!(delete_notes_by_tag(&conn, "gibts-nicht").is_err());
    }

    #[test]
    fn tag_counts_per_tag_and_query_filter() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let a = create_tag(&conn, "Studie").unwrap();
        let b = create_tag(&conn, "Vortrag").unwrap();
        let n1 = make_note(&mut conn, "Bibelstudie");
        let n2 = make_note(&mut conn, "Vortragshinweise");
        let _n3 = make_note(&mut conn, "Ohne Tag");
        set_note_tags(&mut conn, &n1, &[a.id.clone()]).unwrap();
        set_note_tags(&mut conn, &n2, &[b.id.clone()]).unwrap();
        // _n3 bleibt ungetagggt und zählt nirgends.

        // Ohne Suchfilter: Studie 1, Vortrag 1.
        let counts = tag_counts(&conn, None).unwrap();
        assert_eq!(counts.get(&a.id), Some(&1));
        assert_eq!(counts.get(&b.id), Some(&1));
        assert_eq!(counts.len(), 2);

        // Mit Suchfilter „bibel“: nur die Studie-Notiz trifft; der
        // Vortrag-Tag hat keine Treffer und fehlt in der Karte.
        let counts = tag_counts(&conn, Some("bibel")).unwrap();
        assert_eq!(counts.get(&a.id), Some(&1));
        assert!(counts.get(&b.id).is_none());

        // Leerer Suchfilter wie keiner.
        let counts = tag_counts(&conn, Some("   ")).unwrap();
        assert_eq!(counts.get(&a.id), Some(&1));
        assert_eq!(counts.get(&b.id), Some(&1));
    }
}