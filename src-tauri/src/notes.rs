//! Notizen-CRUD mit Validierung in Rust (Spec: notes).
//!
//! Der Editor liefert ProseMirror-Dokument-JSON; der Rust-Kern leitet daraus
//! deterministisch einen Klartext-Suchindex (`body_text`, `body_text_fold`) ab.
//! Kategorie und Quellen-Typ werden serverseitig geprüft — nie vertrauen.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::Db;
use crate::model::{Category, SOURCE_KINDS};
use crate::AppError;

/// Titel-Längenlimit (Spec: notes — Title single line, reasonable max).
const TITLE_MAX: usize = 200;
/// Such-Snippet-Länge für die Listenansicht.
const SNIPPET_MAX: usize = 120;

/// Kleinschreib- und Diakritika-freie Fassung für LIKE-Suche.
/// ß/ẞ werden zu „ss“, Tonzeichen fallen weg.
pub(crate) fn fold_text(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    text.chars()
        .flat_map(|c| match c {
            'ß' | 'ẞ' => vec!['s', 's'],
            _ => vec![c],
        })
        .flat_map(|c| c.to_lowercase())
        .nfd()
        .filter(|c| !matches!(c, '\u{0300}'..='\u{036f}'))
        .collect()
}

/// ProseMirror-ähnliches Dokument deterministisch zu Klartext flachen.
/// Unbekannte Knoten liefern keinen Text, werfen aber nicht (robust gegen
/// handgefertigtes JSON aus der UI).
pub(crate) fn extract_body_text(body: &serde_json::Value) -> String {
    let mut out = String::new();
    walk_text(body, &mut out);
    out
}

fn walk_text(node: &serde_json::Value, out: &mut String) {
    match node {
        serde_json::Value::Object(map) => {
            let node_type = map.get("type").and_then(|v| v.as_str()).unwrap_or("");
            // bibleQuote: Zitattext in Klartext übernehmen, mit Trenner
            // davor, damit Wortgrenzen beim Fließen erhalten bleiben.
            if node_type == "bibleQuote" || node_type == "paragraph" || node_type == "heading" {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
            }
            if let Some(content) = map.get("content").and_then(|v| v.as_array()) {
                for child in content {
                    walk_text(child, out);
                }
            }
            if node_type == "text" || node_type == "bibleQuote" {
                if let Some(t) = map.get("text").and_then(|v| v.as_str()) {
                    out.push_str(t);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                walk_text(item, out);
            }
        }
        _ => {}
    }
}

#[derive(Serialize)]
pub struct NoteSummary {
    pub id: String,
    pub title: String,
    pub snippet: String,
    pub category: Category,
    pub tags: Vec<crate::tags::Tag>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    #[serde(rename = "bodyJson")]
    pub body_json: serde_json::Value,
    #[serde(rename = "bodyText")]
    pub body_text: String,
    pub category: Category,
    pub tags: Vec<crate::tags::Tag>,
    #[serde(rename = "sourceKind")]
    pub source_kind: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteCreateInput {
    pub title: String,
    #[serde(rename = "bodyJson")]
    pub body_json: serde_json::Value,
    pub category: Category,
    #[serde(rename = "sourceKind")]
    pub source_kind: Option<String>,
    /// Optionale Tag-Zuordnung beim Anlegen (z. B. EPUB-Import, Spec:
    /// content-import). Unbekannte IDs sind ein Fehler.
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct NoteUpdateInput {
    pub title: Option<String>,
    #[serde(rename = "bodyJson")]
    pub body_json: Option<serde_json::Value>,
    pub category: Option<Category>,
}

pub(crate) fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Titel-Prüfung; auch für Backup-Import-Zeilen genutzt (backup.rs).
pub(crate) fn validate_title(title: &str) -> Result<String, AppError> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput(
            "Der Titel darf nicht leer sein.".into(),
        ));
    }
    if trimmed.chars().count() > TITLE_MAX {
        return Err(AppError::InvalidInput(format!(
            "Der Titel darf höchstens {TITLE_MAX} Zeichen lang sein."
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_source_kind(kind: Option<&str>) -> Result<String, AppError> {
    match kind {
        None => Ok("manual".to_string()),
        Some(k) if SOURCE_KINDS.contains(&k) => Ok(k.to_string()),
        Some(k) => Err(AppError::InvalidInput(format!(
            "Unbekannter Quellen-Typ: {k}"
        ))),
    }
}

fn snippet_from(text: &str) -> String {
    let flat = text.replace('\n', " ");
    let chars: Vec<char> = flat.chars().collect();
    if chars.len() <= SNIPPET_MAX {
        return flat;
    }
    let mut s: String = chars[..SNIPPET_MAX].iter().collect();
    s.push('…');
    s
}

fn row_to_summary(
    row: &rusqlite::Row,
    tags: &std::collections::HashMap<String, Vec<crate::tags::Tag>>,
) -> rusqlite::Result<NoteSummary> {
    let id: String = row.get("id")?;
    Ok(NoteSummary {
        id: id.clone(),
        title: row.get("title")?,
        snippet: snippet_from(&row.get::<_, String>("body_text")?),
        category: Category::parse(&row.get::<_, String>("category")?)
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?,
        tags: tags.get(&id).cloned().unwrap_or_default(),
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

fn row_to_note(
    row: &rusqlite::Row,
    tags: &std::collections::HashMap<String, Vec<crate::tags::Tag>>,
) -> rusqlite::Result<Note> {
    let body_json: String = row.get("body_json")?;
    let id: String = row.get("id")?;
    Ok(Note {
        id: id.clone(),
        title: row.get("title")?,
        body_json: serde_json::from_str(&body_json)
            .map_err(|_| rusqlite::Error::QueryReturnedNoRows)?,
        body_text: row.get("body_text")?,
        category: Category::parse(&row.get::<_, String>("category")?)
            .ok_or(rusqlite::Error::QueryReturnedNoRows)?,
        tags: tags.get(&id).cloned().unwrap_or_default(),
        source_kind: row.get("source_kind")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

/// Alle Notiz→Tag-Zuordnungen als Map (Notiz-ID → Tags, nach Name sortiert).
/// Eine einzige Abfrage für Liste und Detailansicht.
pub(crate) fn all_note_tags(
    conn: &rusqlite::Connection,
) -> Result<std::collections::HashMap<String, Vec<crate::tags::Tag>>, AppError> {
    let mut map: std::collections::HashMap<String, Vec<crate::tags::Tag>> =
        std::collections::HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT nt.note_id, t.id, t.name FROM note_tags nt JOIN tags t ON t.id = nt.tag_id
         ORDER BY t.name",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            crate::tags::Tag {
                id: row.get(1)?,
                name: row.get(2)?,
            },
        ))
    })?;
    for r in rows {
        let (note_id, tag) = r?;
        map.entry(note_id).or_default().push(tag);
    }
    Ok(map)
}

const SUMMARY_COLS: &str = "id, title, body_text, category, created_at, updated_at";
const NOTE_COLS: &str =
    "id, title, body_json, body_text, category, source_kind, created_at, updated_at";

/// Legt eine Notiz an. Interne Funktion (testbar ohne tauri::State).
/// Optionale Tags werden in derselben Transaktion zugeordnet.
pub fn create_note(
    conn: &mut rusqlite::Connection,
    input: NoteCreateInput,
) -> Result<Note, AppError> {
    let tx = conn.transaction()?;
    let note = create_note_in_tx(&tx, input)?;
    tx.commit()?;
    Ok(note)
}

/// Legt Notiz und Tag-Zuordnungen auf der übergebenen Verbindung an, ohne
/// eigene Transaktion: Der Aufrufer ist für die Atomicity verantwortlich —
/// so nutzt es der Import (epub.rs) innerhalb seiner offenen Import-
/// Transaktion.
pub fn create_note_in_tx(
    conn: &rusqlite::Connection,
    input: NoteCreateInput,
) -> Result<Note, AppError> {
    let title = validate_title(&input.title)?;
    let title_fold = fold_text(&title);
    let source_kind = validate_source_kind(input.source_kind.as_deref())?;
    let body_text = extract_body_text(&input.body_json);
    let body_text_fold = fold_text(&body_text);
    let tag_ids = input.tags.unwrap_or_default();
    let id = Uuid::new_v4().to_string();
    let now = now_rfc3339();
    conn.execute(
        "INSERT INTO notes (id, title, title_fold, body_json, body_text, body_text_fold, category, source_kind, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            id,
            title,
            title_fold,
            input.body_json.to_string(),
            body_text,
            body_text_fold,
            input.category.as_str(),
            source_kind,
            now,
            now,
        ],
    )?;
    let mut tags = Vec::with_capacity(tag_ids.len());
    for tag_id in &tag_ids {
        // Tag muss existieren; sonst wäre die Zuordnung ungültig.
        let row: Option<(String, String)> = conn
            .query_row(
                "SELECT id, name FROM tags WHERE id = ?1",
                params![tag_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (tid, tname) = row.ok_or_else(|| AppError::NotFound(format!("Tag {tag_id}")))?;
        conn.execute(
            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
            params![id, tid],
        )?;
        tags.push(crate::tags::Tag {
            id: tid,
            name: tname,
        });
    }
    tags.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Note {
        id,
        title,
        body_json: input.body_json,
        body_text,
        category: input.category,
        tags,
        source_kind,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub fn notes_create(db: tauri::State<Db>, input: NoteCreateInput) -> Result<Note, AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    create_note(&mut conn, input)
}

/// Listet Notizen (optional nach Kategorie, Tag und/oder Suchtext
/// gefiltert). Interne Funktion.
pub fn list_notes(
    conn: &rusqlite::Connection,
    category: Option<String>,
    query: Option<String>,
    tag: Option<String>,
) -> Result<Vec<NoteSummary>, AppError> {
    // Kategorie exakt validieren; unbekannte Werte sind ein Fehler, nicht ein
    // stiller Filter (Spec: notes).
    let category_filter = match category.as_deref() {
        None | Some("") => None,
        Some(c) => Some(
            Category::parse(c)
                .ok_or_else(|| AppError::InvalidInput(format!("Unbekannte Kategorie: {c}")))?,
        ),
    };
    // Tag-Filter: unbekannte Tag-ID ist ein Fehler (kein stiller leerlauf).
    let tag_filter = match tag.as_deref() {
        None | Some("") => None,
        Some(t) => {
            let exists: Option<String> = conn
                .query_row("SELECT id FROM tags WHERE id = ?1", params![t], |row| {
                    row.get(0)
                })
                .optional()?;
            if exists.is_none() {
                return Err(AppError::NotFound(format!("Tag {t}")));
            }
            Some(t.to_string())
        }
    };
    let has_query = query.as_deref().map(|q| !q.trim().is_empty()).unwrap_or(false);

    // Platzhalter dynamisch durchnummerieren: SQLite verlangt lückenlose
    // ?1..?n, wenn nicht alle Filter gesetzt sind.
    let mut sql = format!("SELECT {SUMMARY_COLS} FROM notes WHERE 1=1");
    let mut params: Vec<String> = Vec::new();
    if let Some(cat) = &category_filter {
        params.push(cat.as_str().to_string());
        sql.push_str(&format!(" AND category = ?{}", params.len()));
    }
    if let Some(t) = &tag_filter {
        params.push(t.clone());
        sql.push_str(&format!(
            " AND id IN (SELECT note_id FROM note_tags WHERE tag_id = ?{})",
            params.len()
        ));
    }
    if has_query {
        // Suche durchsucht Titel UND Text (Spec: notes) — beide Falt-Spalten.
        let like = format!("%{}%", fold_text(query.as_deref().unwrap().trim()));
        params.push(like.clone());
        params.push(like);
        sql.push_str(&format!(
            " AND (body_text_fold LIKE ?{} ESCAPE '\\' OR title_fold LIKE ?{} ESCAPE '\\')",
            params.len() - 1,
            params.len()
        ));
    }
    sql.push_str(" ORDER BY updated_at DESC");

    let tag_map = all_note_tags(conn)?;
    let mut stmt = conn.prepare(&sql)?;
    let rows: Vec<NoteSummary> = stmt
        .query_map(
            rusqlite::params_from_iter(params.iter()),
            |row| row_to_summary(row, &tag_map),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

#[tauri::command]
pub fn notes_list(
    db: tauri::State<Db>,
    category: Option<String>,
    query: Option<String>,
    tag: Option<String>,
) -> Result<Vec<NoteSummary>, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    list_notes(&conn, category, query, tag)
}

/// Notiz-Zähler pro Kategorie für die Filter-Chips (Spec: notes —
/// Kategorie-Zähler). Optional mit demselben Suchfilter wie die Liste,
/// damit die Zähler zum sichtbaren Trefferstand passen.
pub fn category_counts(
    conn: &rusqlite::Connection,
    query: Option<&str>,
) -> Result<std::collections::HashMap<String, i64>, AppError> {
    let has_query = query.map(|q| !q.trim().is_empty()).unwrap_or(false);
    let mut sql = String::from("SELECT category, COUNT(*) FROM notes WHERE 1=1");
    let mut params: Vec<String> = Vec::new();
    if has_query {
        let like = format!("%{}%", fold_text(query.unwrap().trim()));
        params.push(like.clone());
        params.push(like);
        sql.push_str(
            " AND (body_text_fold LIKE ?1 ESCAPE '\\' OR title_fold LIKE ?2 ESCAPE '\\')",
        );
    }
    sql.push_str(" GROUP BY category");
    let mut stmt = conn.prepare(&sql)?;
    let rows: Vec<(String, i64)> = stmt
        .query_map(rusqlite::params_from_iter(params.iter()), |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows.into_iter().collect())
}

#[tauri::command]
pub fn notes_category_counts(
    db: tauri::State<Db>,
    query: Option<String>,
) -> Result<std::collections::HashMap<String, i64>, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    category_counts(&conn, query.as_deref())
}

/// Liest eine Notiz (Volltext, inkl. Tags). Interne Funktion.
pub fn get_note(conn: &rusqlite::Connection, id: &str) -> Result<Note, AppError> {
    let tag_map = all_note_tags(conn)?;
    let sql = format!("SELECT {NOTE_COLS} FROM notes WHERE id = ?1");
    let note: Option<Note> = conn
        .query_row(&sql, params![id], |row| row_to_note(row, &tag_map))
        .optional()?;
    note.ok_or_else(|| AppError::NotFound(id.to_string()))
}

#[tauri::command]
pub fn notes_get(db: tauri::State<Db>, id: String) -> Result<Note, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    get_note(&conn, &id)
}

/// Aktualisiert eine Notiz; fehlende Felder bleiben unverändert.
pub fn update_note(
    conn: &rusqlite::Connection,
    id: &str,
    input: NoteUpdateInput,
) -> Result<Note, AppError> {
    let existing = get_note(conn, id)?;

    let title = match input.title {
        Some(t) => validate_title(&t)?,
        None => existing.title.clone(),
    };
    let category = input.category.unwrap_or(existing.category);
    let (body_json, body_text, body_text_fold) = match input.body_json {
        Some(b) => {
            let text = extract_body_text(&b);
            let fold = fold_text(&text);
            (b.to_string(), text, fold)
        }
        None => (
            existing.body_json.to_string(),
            existing.body_text.clone(),
            fold_text(&existing.body_text),
        ),
    };

    let now = now_rfc3339();
    let title_fold = fold_text(&title);
    conn.execute(
        "UPDATE notes SET title = ?1, title_fold = ?2, body_json = ?3, body_text = ?4, body_text_fold = ?5, category = ?6, updated_at = ?7 WHERE id = ?8",
        params![title, title_fold, body_json, body_text, body_text_fold, category.as_str(), now, id],
    )?;
    get_note(conn, id)
}

#[tauri::command]
pub fn notes_update(
    db: tauri::State<Db>,
    id: String,
    input: NoteUpdateInput,
) -> Result<Note, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    update_note(&conn, &id, input)
}

/// Löscht eine Notiz. Interne Funktion.
pub fn delete_note(conn: &rusqlite::Connection, id: &str) -> Result<(), AppError> {
    let changed = conn.execute("DELETE FROM notes WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound(id.to_string()));
    }
    Ok(())
}

#[tauri::command]
pub fn notes_delete(db: tauri::State<Db>, id: String) -> Result<(), AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    delete_note(&conn, &id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn test_db() -> Db {
        Db::open_in_memory().unwrap()
    }

    fn doc(text: &str) -> serde_json::Value {
        serde_json::json!({
            "type": "doc",
            "content": [
                {"type": "paragraph", "content": [{"type": "text", "text": text}]}
            ]
        })
    }

    #[test]
    fn extract_body_text_flattens_paragraphs() {
        let body = serde_json::json!({
            "type": "doc",
            "content": [
                {"type": "paragraph", "content": [{"type": "text", "text": "Erster"}]},
                {"type": "paragraph", "content": [{"type": "text", "text": "Zweiter"}]}
            ]
        });
        assert_eq!(extract_body_text(&body), "Erster\nZweiter");
    }

    #[test]
    fn extract_body_text_includes_bible_quote() {
        let body = serde_json::json!({
            "type": "doc",
            "content": [
                {"type": "bibleQuote", "content": [{"type": "text", "text": "Psalm 23:1"}]}
            ]
        });
        assert!(extract_body_text(&body).contains("Psalm 23:1"));
    }

    #[test]
    fn extract_body_text_survives_garbage() {
        let body = serde_json::json!({"type": "doc", "content": "kein Array"});
        let _ = extract_body_text(&body);
        let body2 = serde_json::json!("null");
        let _ = extract_body_text(&body2);
    }

    #[test]
    fn fold_text_ignores_case_and_accents() {
        assert_eq!(fold_text("Jehovas"), fold_text("JEHOVAS"));
        assert_eq!(fold_text("Übung"), fold_text("übung"));
        assert_eq!(fold_text("ẞ"), fold_text("ss".to_uppercase().as_str()));
        assert_eq!(fold_text("Straße"), fold_text("STRASSE"));
    }

    #[test]
    fn validate_title_rules() {
        assert!(validate_title("  Hallo  ").unwrap() == "Hallo");
        assert!(validate_title("").is_err());
        assert!(validate_title("   ").is_err());
        let long = "x".repeat(201);
        assert!(validate_title(&long).is_err());
        let ok = "x".repeat(200);
        assert!(validate_title(&ok).is_ok());
    }

    #[test]
    fn validate_source_kind_rules() {
        assert_eq!(validate_source_kind(None).unwrap(), "manual");
        assert_eq!(validate_source_kind(Some("paste")).unwrap(), "paste");
        assert!(validate_source_kind(Some("llm")).is_err());
    }

    #[test]
    fn snippet_truncates() {
        let long = "a".repeat(200);
        let s = snippet_from(&long);
        assert_eq!(s.chars().count(), SNIPPET_MAX + 1);
        assert!(s.ends_with('…'));
        assert_eq!(snippet_from(" kurz "), " kurz ");
    }

    #[test]
    fn crud_round_trip_preserves_note() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let created = create_note(
            &mut conn,
            NoteCreateInput {
                title: "  Mein Titel  ".into(),
                body_json: doc("Inhalt mit Straße"),
                category: Category::Kongress,
                source_kind: Some("manual".into()),
                tags: None,
            },
        )
        .unwrap();
        assert_eq!(created.title, "Mein Titel");
        assert_eq!(created.body_text, "Inhalt mit Straße");
        assert_eq!(created.category, Category::Kongress);

        let fetched = get_note(&conn, &created.id).unwrap();
        assert_eq!(fetched.title, created.title);
        assert_eq!(fetched.body_json, created.body_json);

        // Teil-Update: nur Titel; Body bleibt, updated_at ändert sich nicht
        // rückwärts.
        let updated = update_note(
            &mut conn,
            &created.id,
            NoteUpdateInput {
                title: Some("Neuer Titel".into()),
                body_json: None,
                category: None,
            },
        )
        .unwrap();
        assert_eq!(updated.title, "Neuer Titel");
        assert_eq!(updated.body_text, "Inhalt mit Straße");

        // Nach Update findet die Suche den neuen Inhalt (Falt-Spalte).
        let hits = list_notes(&conn, None, Some("STRASSE".into()), None).unwrap();
        assert_eq!(hits.len(), 1);
        let hits_fold = list_notes(&conn, None, Some("straße".into()), None).unwrap();
        assert_eq!(hits_fold.len(), 1);

        delete_note(&conn, &created.id).unwrap();
        assert!(get_note(&conn, &created.id).is_err());
        assert!(delete_note(&conn, &created.id).is_err());
    }

    #[test]
    fn create_rejects_unknown_category_and_source() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        // Ungültige Kategorie schlägt schon beim Deserialisieren fehl; hier
        // prüfen wir den Quellen-Typ.
        let err = create_note(
            &mut conn,
            NoteCreateInput {
                title: "X".into(),
                body_json: doc("y"),
                category: Category::Allgemein,
                source_kind: Some("llm".into()),
                tags: None,
            },
        )
        .err();
        assert!(err.is_some());
    }

    #[test]
    fn list_filters_by_category_and_query() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        create_note(
            &mut conn,
            NoteCreateInput {
                title: "A".into(),
                body_json: doc("Psalm 23"),
                category: Category::Allgemein,
                source_kind: None,
                tags: None,
            },
        )
        .unwrap();
        create_note(
            &mut conn,
            NoteCreateInput {
                title: "B".into(),
                body_json: doc("Römer 8"),
                category: Category::Arbeitsheft,
                source_kind: None,
                tags: None,
            },
        )
        .unwrap();

        let all = list_notes(&conn, None, None, None).unwrap();
        assert_eq!(all.len(), 2);
        let arbeitsheft = list_notes(&conn, Some("Arbeitsheft".into()), None, None).unwrap();
        assert_eq!(arbeitsheft.len(), 1);
        assert_eq!(arbeitsheft[0].title, "B");
        let search = list_notes(&conn, None, Some("psalm".into()), None).unwrap();
        assert_eq!(search.len(), 1);
        assert_eq!(search[0].title, "A");
        // Unbekannte Kategorie: Fehler, nicht stiller Leerfilter.
        assert!(list_notes(&conn, Some("Sonstiges".into()), None, None).is_err());
    }

    #[test]
    fn search_matches_title_and_body() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        create_note(
            &mut conn,
            NoteCreateInput {
                title: "Grüße aus Psalm 37".into(),
                body_json: doc("Geduld und Zuversicht"),
                category: Category::Allgemein,
                source_kind: None,
                tags: None,
            },
        )
        .unwrap();
        // Titeltreffer mit Umlaut-Faltung („grusse" findet „Grüße").
        let hits = list_notes(&conn, None, Some("grusse".into()), None).unwrap();
        assert_eq!(hits.len(), 1);
        // Texttreffer.
        let hits = list_notes(&conn, None, Some("zuversicht".into()), None).unwrap();
        assert_eq!(hits.len(), 1);
        // Titel + Text together in one query.
        let hits = list_notes(&conn, None, Some("psalm".into()), None).unwrap();
        assert_eq!(hits.len(), 1);
        // Kein Treffer → leer.
        assert!(list_notes(&conn, None, Some("anaconda".into()), None).unwrap().is_empty());
    }

    #[test]
    fn category_counts_per_category_and_query() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let mut kongress_id = String::new();
        for (title, body, cat) in [
            ("A", "Psalm 23", Category::Allgemein),
            ("B", "Römer 8", Category::Allgemein),
            ("C", "Psalm 1", Category::Kongress),
        ] {
            let created = create_note(
                &mut conn,
                NoteCreateInput {
                    title: title.into(),
                    body_json: doc(body),
                    category: cat,
                    source_kind: None,
                    tags: None,
                },
            )
            .unwrap();
            if cat == Category::Kongress {
                kongress_id = created.id;
            }
        }
        let counts = category_counts(&conn, None).unwrap();
        assert_eq!(counts.get("Allgemein"), Some(&2));
        assert_eq!(counts.get("Kongress"), Some(&1));
        assert_eq!(counts.get("Arbeitsheft"), None);
        // Suchfilter wirkt auf die Zähler (Titel UND Text).
        let counts = category_counts(&conn, Some("psalm")).unwrap();
        assert_eq!(counts.get("Allgemein"), Some(&1));
        assert_eq!(counts.get("Kongress"), Some(&1));
        // Nach Löschen aktualisieren sich die Zähler.
        delete_note(&conn, &kongress_id).unwrap();
        let counts = category_counts(&conn, None).unwrap();
        assert_eq!(counts.get("Kongress"), None);
    }
}
