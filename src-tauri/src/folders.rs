//! Notiz-Ordner (Spec: note-folders).
//!
//! Ordner sind ein optionaler, hierarchischer Organisations-AAchse neben
//! den flachen Kategorien (Tags): anlegen, umbenennen, löschen — auch mit
//! Inhalt (dann rutschen Notizen an die Wurzel, Unterordner eine Ebene
//! hoch). Die Eindeutigkeit läuft pro Parent über `name_fold`
//! (Groß-/Kleinschreibung und Umlauten egal), gleiches Muster wie bei den
//! Tags. Zähler für den Tree werden bottom-up im Rust aggregiert.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use uuid::Uuid;

use crate::db::Db;
use crate::notes::{fold_text, now_rfc3339};
use crate::AppError;

/// Ordner-Namen-Längenlimit (Ordner sind kurze Bezeichner).
const FOLDER_NAME_MAX: usize = 60;

/// Ein Ordner (Ergebnis von Anlegen/Umbenennen).
#[derive(Serialize, Clone)]
pub struct Folder {
    pub id: String,
    pub name: String,
    #[serde(rename = "parentId")]
    pub parent_id: Option<String>,
}

/// Ein Knoten des Ordner-Baums (für die Notizen-Liste).
#[derive(Serialize)]
pub struct FolderNode {
    pub id: String,
    pub name: String,
    #[serde(rename = "parentId")]
    pub parent_id: Option<String>,
    /// Baumtiefe: Wurzelebene = 0 (Frontend rückt daraus ein).
    pub depth: usize,
    /// Notizen direkt in diesem Ordner.
    #[serde(rename = "noteCount")]
    pub note_count: i64,
    /// Notizen direkt + in allen Unterordnern.
    #[serde(rename = "totalCount")]
    pub total_count: i64,
}

/// Ergebnis des Löschens: die Zahlen für den Warntext und das
/// Nach-Zustands-Protokoll.
#[derive(Serialize)]
pub struct FolderDeleteResult {
    /// Notizen, die im Ordner lagen und an die Wurzel rutschten.
    #[serde(rename = "movedNotes")]
    pub moved_notes: i64,
    /// Notizen in Unterordnern (rekursiv; bleiben inhaltlich unangetastet,
    /// ihre Ordner rücken nur eine Ebene hoch).
    #[serde(rename = "subfolderNotes")]
    pub subfolder_notes: i64,
    /// Direkte Unterordner, die eine Ebene hoch gehoben wurden.
    #[serde(rename = "liftedFolders")]
    pub lifted_folders: i64,
}

/// Antwort von `folders_list`: der Baum plus die Gesamtzahl aller Notizen —
/// der Zähler für „Alle Notizen“ im Tree (Spec: note-folders — Folder tree:
/// „Alle Notizen mit der Gesamtzahl aller Notizen“).
#[derive(Serialize)]
pub struct FolderTreeResponse {
    pub nodes: Vec<FolderNode>,
    #[serde(rename = "rootCount")]
    pub root_count: i64,
}

/// Namen prüfen: nicht leer, nicht zu lang; zurück kommt die getrimmte Fassung.
fn validate_folder_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput(
            "Der Ordner-Name darf nicht leer sein.".into(),
        ));
    }
    if trimmed.chars().count() > FOLDER_NAME_MAX {
        return Err(AppError::InvalidInput(format!(
            "Der Ordner-Name darf höchstens {FOLDER_NAME_MAX} Zeichen lang sein."
        )));
    }
    Ok(trimmed.to_string())
}

/// Parent existiert-Prüfung (NULL = Wurzel, immer gültig). Wird auch von
/// `notes.rs` für `note_set_folder`/`note_duplicate` genutzt.
pub(crate) fn ensure_parent_exists(
    conn: &rusqlite::Connection,
    parent_id: Option<&str>,
) -> Result<(), AppError> {
    if let Some(pid) = parent_id {
        let exists: Option<String> = conn
            .query_row("SELECT id FROM folders WHERE id = ?1", params![pid], |row| {
                row.get(0)
            })
            .optional()?;
        if exists.is_none() {
            return Err(AppError::NotFound(format!("Ordner {pid}")));
        }
    }
    Ok(())
}

/// Eindeutigkeit pro Parent über `name_fold`; `except_id` umgeht den
/// eigenen Namen beim Umbenennen.
fn ensure_name_free_per_parent(
    conn: &rusqlite::Connection,
    fold: &str,
    parent_id: Option<&str>,
    except_id: Option<&str>,
) -> Result<(), AppError> {
    let parent_key = parent_id.unwrap_or("");
    let mut sql = String::from(
        "SELECT id FROM folders WHERE name_fold = ?1 AND IFNULL(parent_id, '') = ?2",
    );
    let mut params: Vec<String> = vec![fold.to_string(), parent_key.to_string()];
    if let Some(id) = except_id {
        params.push(id.to_string());
        sql.push_str(" AND id <> ?3");
    }
    let existing: Option<String> = conn
        .query_row(
            &sql,
            rusqlite::params_from_iter(params.iter()),
            |row| row.get(0),
        )
        .optional()?;
    if existing.is_some() {
        return Err(AppError::InvalidInput(
            "Ein Ordner mit diesem Namen existiert bereits unter diesem Elternordner."
                .into(),
        ));
    }
    Ok(())
}

/// Legt einen Ordner an (optional unter einem Parent). Interne Funktion
/// (testbar ohne tauri::State).
pub fn create_folder(
    conn: &rusqlite::Connection,
    name: &str,
    parent_id: Option<&str>,
) -> Result<Folder, AppError> {
    let name = validate_folder_name(name)?;
    ensure_parent_exists(conn, parent_id)?;
    let fold = fold_text(&name);
    ensure_name_free_per_parent(conn, &fold, parent_id, None)?;
    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO folders (id, name, name_fold, parent_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, name, fold, parent_id, now_rfc3339()],
    )?;
    Ok(Folder {
        id,
        name,
        parent_id: parent_id.map(|s| s.to_string()),
    })
}

#[tauri::command]
pub fn folder_create(
    db: tauri::State<Db>,
    name: String,
    parent_id: Option<String>,
) -> Result<Folder, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    create_folder(&conn, &name, parent_id.as_deref())
}

/// Benennt einen Ordner um; ID bleibt gleich. Umbenennen auf den eigenen
/// (gefalteten) Namen ist kein Konflikt.
pub fn rename_folder(
    conn: &rusqlite::Connection,
    id: &str,
    name: &str,
) -> Result<Folder, AppError> {
    let name = validate_folder_name(name)?;
    let fold = fold_text(&name);
    let row: Option<(Option<String>,)> = conn
        .query_row(
            "SELECT parent_id FROM folders WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?,)),
        )
        .optional()?;
    let (parent_id,) = row.ok_or_else(|| AppError::NotFound(id.to_string()))?;
    ensure_name_free_per_parent(conn, &fold, parent_id.as_deref(), Some(id))?;
    conn.execute(
        "UPDATE folders SET name = ?1, name_fold = ?2 WHERE id = ?3",
        params![name, fold, id],
    )?;
    Ok(Folder {
        id: id.to_string(),
        name,
        parent_id,
    })
}

#[tauri::command]
pub fn folder_rename(
    db: tauri::State<Db>,
    id: String,
    name: String,
) -> Result<Folder, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    rename_folder(&conn, &id, &name)
}

/// Löscht einen Ordner — auch mit Inhalt: Notizen rutschen an die Wurzel
/// (`folder_id = NULL`), direkte Unterordner werden eine Ebene hoch gehoben
/// (RESTRICT auf `parent_id` lässt das Löschen sonst nicht zu). Alles in
/// einer Transaktion; die Rückgabe trägt die Zahlen für den Warntext.
pub fn delete_folder(
    conn: &mut rusqlite::Connection,
    id: &str,
) -> Result<FolderDeleteResult, AppError> {
    let row: Option<(Option<String>,)> = conn
        .query_row(
            "SELECT parent_id FROM folders WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?,)),
        )
        .optional()?;
    let Some((parent_id,)) = row else {
        return Err(AppError::NotFound(id.to_string()));
    };

    // Zahlen für den Warntext: Notizen direkt im Ordner und in allen
    // Unterordnern (rekursiv).
    let direct: i64 = conn.query_row(
        "SELECT COUNT(*) FROM notes WHERE folder_id = ?1",
        params![id],
        |row| row.get(0),
    )?;
    let subfolder_notes: i64 = conn.query_row(
        "WITH RECURSIVE sub(fid) AS (
             SELECT id FROM folders WHERE parent_id = ?1
             UNION ALL
             SELECT f.id FROM folders f JOIN sub ON f.parent_id = sub.fid
         )
         SELECT COUNT(*) FROM notes WHERE folder_id IN (SELECT fid FROM sub)",
        params![id],
        |row| row.get(0),
    )?;
    let lifted: i64 = conn.query_row(
        "SELECT COUNT(*) FROM folders WHERE parent_id = ?1",
        params![id],
        |row| row.get(0),
    )?;

    let tx = conn.transaction()?;
    tx.execute("UPDATE notes SET folder_id = NULL WHERE folder_id = ?1", params![id])?;
    tx.execute(
        "UPDATE folders SET parent_id = ?2 WHERE parent_id = ?1",
        params![id, parent_id],
    )?;
    tx.execute("DELETE FROM folders WHERE id = ?1", params![id])?;
    tx.commit()?;
    Ok(FolderDeleteResult {
        moved_notes: direct,
        subfolder_notes,
        lifted_folders: lifted,
    })
}

#[tauri::command]
pub fn folder_delete(db: tauri::State<Db>, id: String) -> Result<FolderDeleteResult, AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    delete_folder(&mut conn, &id)
}

/// Liefert den Ordner-Baum als geflachte Liste (Wurzel-Ebene zuerst,
/// Eltern vor Kindern, Geschwister alphabetisch) mit Tiefe und Zählern
/// (direkt + rekursiv). Die Zähler werden bottom-up über die Vororder-
/// Liste aggregiert — keine rekursive SQL-Logik.
pub fn folder_tree(conn: &rusqlite::Connection) -> Result<Vec<FolderNode>, AppError> {
    // Alle Ordner, alphabetisch nach gefalteter Name (stabile Reihenfolge).
    let mut stmt = conn.prepare(
        "SELECT id, name, parent_id FROM folders ORDER BY name_fold, name",
    )?;
    let rows: Vec<(String, String, Option<String>)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);

    // Direkte Zähler in einer Query.
    let mut stmt = conn.prepare(
        "SELECT folder_id, COUNT(*) FROM notes WHERE folder_id IS NOT NULL GROUP BY folder_id",
    )?;
    let direct_counts: std::collections::HashMap<String, i64> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .collect();
    drop(stmt);

    // Kinder je Parent sammeln; Wurzel-Knoten = parent_id NULL oder
    // Zeiger auf einen nicht existenten Ordner (Sicherheitsnetz).
    let ids: std::collections::HashSet<String> = rows.iter().map(|(id, _, _)| id.clone()).collect();
    let mut children: std::collections::HashMap<String, Vec<&(String, String, Option<String>)>> =
        std::collections::HashMap::new();
    let mut roots: Vec<&(String, String, Option<String>)> = Vec::new();
    for row in &rows {
        match &row.2 {
            Some(pid) if ids.contains(pid) => {
                children.entry(pid.clone()).or_default().push(row);
            }
            _ => roots.push(row),
        }
    }

    // Vororder-Durchlauf (Eltern vor Kindern) mit Tiefe; iterative Liste.
    let mut preorder: Vec<(usize, String, String, Option<String>)> = Vec::new();
    let mut stack: Vec<(usize, &(String, String, Option<String>))> =
        roots.iter().rev().map(|r| (0usize, *r)).collect();
    // Stack ist LIFO; damit die alphabetische Reihenfolge erhalten bleibt,
    // Wurzel-Reihe und Kinder rückwärts pushen.
    while let Some((depth, row)) = stack.pop() {
        preorder.push((depth, row.0.clone(), row.1.clone(), row.2.clone()));
        if let Some(kids) = children.get(&row.0) {
            for kid in kids.iter().rev() {
                stack.push((depth + 1, kid));
            }
        }
    }

    // Rekursive Zähler: umgekehrte Vororder = Kinder vor Eltern.
    let mut totals: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    let mut result: Vec<FolderNode> = Vec::with_capacity(preorder.len());
    for (depth, id, name, parent_id) in preorder.iter().rev() {
        let direct = *direct_counts.get(id).unwrap_or(&0);
        let mut total = direct;
        if let Some(kids) = children.get(id) {
            for kid in kids {
                total += *totals.get(&kid.0).unwrap_or(&0);
            }
        }
        totals.insert(id.clone(), total);
        result.push(FolderNode {
            id: id.clone(),
            name: name.clone(),
            parent_id: parent_id.clone(),
            depth: *depth,
            note_count: direct,
            total_count: total,
        });
    }
    // Wieder in Vororder bringen (Eltern vor Kindern).
    result.reverse();
    Ok(result)
}

#[tauri::command]
pub fn folders_list(db: tauri::State<Db>) -> Result<FolderTreeResponse, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    let nodes = folder_tree(&conn)?;
    // „Alle Notizen“ zählt ALLE Notizen (auch ordnerlose) — der Tree-Zähler
    // für die Wurzel (Spec: note-folders — Folder tree).
    let root_count: i64 = conn.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))?;
    Ok(FolderTreeResponse { nodes, root_count })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn test_db() -> Db {
        Db::open_in_memory().unwrap()
    }

    fn make_note(conn: &mut rusqlite::Connection, title: &str, folder_id: Option<&str>) -> String {
        let note = crate::notes::create_note(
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
        if let Some(fid) = folder_id {
            conn.execute(
                "UPDATE notes SET folder_id = ?1 WHERE id = ?2",
                params![fid, note.id],
            )
            .unwrap();
        }
        note.id
    }

    #[test]
    fn create_and_tree_depth_and_order() {
        let db = test_db();
        let conn = db.0.lock().unwrap();
        let familie = create_folder(&conn, "Familie", None).unwrap();
        let briefe = create_folder(&conn, "Briefe", Some(&familie.id)).unwrap();
        create_folder(&conn, "Arbeit", None).unwrap();
        let tree = folder_tree(&conn).unwrap();
        // Alphabetisch unter den Wurzeln: Arbeit, Familie; Briefe hängt an Familie.
        let names: Vec<(&str, usize)> = tree.iter().map(|n| (n.name.as_str(), n.depth)).collect();
        assert_eq!(
            names,
            vec![("Arbeit", 0), ("Familie", 0), ("Briefe", 1)]
        );
        assert_eq!(tree[2].parent_id.as_deref(), Some(familie.id.as_str()));
        assert_eq!(briefe.name, "Briefe");
    }

    #[test]
    fn name_unique_per_parent_folding_case_and_umlaute() {
        let db = test_db();
        let conn = db.0.lock().unwrap();
        create_folder(&conn, "Briefe", None).unwrap();
        // Gleicher Name unter demselben Parent (Faltung: Groß-/Kleinschreibung):
        assert!(create_folder(&conn, "BRIEFE", None).is_err());
        // Umlaut-Faltung: „föhn“ und „FOHN“ kollidieren (ö → o).
        create_folder(&conn, "föhn", None).unwrap();
        assert!(create_folder(&conn, "FOHN", None).is_err());
        // Gleicher Name unter anderm Parent: erlaubt.
        let other = create_folder(&conn, "Anders", None).unwrap();
        create_folder(&conn, "briefe", Some(&other.id)).unwrap();
        // Leere Namen abgelehnt.
        assert!(create_folder(&conn, "   ", None).is_err());
        // Unbekannter Parent: Fehler.
        assert!(create_folder(&conn, "X", Some("gibts-nicht")).is_err());
    }

    #[test]
    fn rename_keeps_id_blocks_duplicates_allows_own_name() {
        let db = test_db();
        let conn = db.0.lock().unwrap();
        let a = create_folder(&conn, "A", None).unwrap();
        let b = create_folder(&conn, "B", None).unwrap();
        let renamed = rename_folder(&conn, &a.id, "Neu").unwrap();
        assert_eq!(renamed.id, a.id);
        // Eigener (gefalteter) Name ist kein Konflikt.
        rename_folder(&conn, &a.id, "NEU").unwrap();
        // Existierender Name unter demselben Parent: Konflikt.
        assert!(rename_folder(&conn, &a.id, &b.name).is_err());
        // Unbekannter Ordner: NotFound.
        assert!(rename_folder(&conn, "gibts-nicht", "X").is_err());
    }

    #[test]
    fn delete_folder_moves_notes_to_root_and_lifts_children() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let familie = create_folder(&conn, "Familie", None).unwrap();
        let briefe = create_folder(&conn, "Briefe", Some(&familie.id)).unwrap();
        // 2 Notizen direkt in „Familie“, 1 in „Briefe“ (Unterordner).
        make_note(&mut conn, "n1", Some(&familie.id));
        make_note(&mut conn, "n2", Some(&familie.id));
        make_note(&mut conn, "n3", Some(&briefe.id));
        let result = delete_folder(&mut conn, &familie.id).unwrap();
        assert_eq!(result.moved_notes, 2);
        assert_eq!(result.subfolder_notes, 1);
        assert_eq!(result.lifted_folders, 1);
        // n1/n2 sind Wurzel-Notizen; n3 bleibt in „Briefe“ (das jetzt
        // ein Wurzel-Ordner ist).
        let rooted: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM notes WHERE folder_id IS NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(rooted, 2);
        // „Briefe“ ist jetzt Wurzel-Ordner mit seiner Notiz.
        let tree = folder_tree(&conn).unwrap();
        let briefe_node = tree.iter().find(|n| n.name == "Briefe").unwrap();
        assert_eq!(briefe_node.parent_id, None);
        assert_eq!(briefe_node.depth, 0);
        assert_eq!(briefe_node.note_count, 1);
        // „Familie“ ist weg.
        assert!(tree.iter().all(|n| n.name != "Familie"));
    }

    #[test]
    fn delete_empty_folder_has_no_side_effects() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let leer = create_folder(&conn, "Leer", None).unwrap();
        make_note(&mut conn, "n", None);
        let result = delete_folder(&mut conn, &leer.id).unwrap();
        assert_eq!(result.moved_notes, 0);
        assert_eq!(result.subfolder_notes, 0);
        assert_eq!(result.lifted_folders, 0);
        let notes: i64 = conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(notes, 1, "Notizen bleiben unangetastet");
        // Unbekannter Ordner: NotFound.
        assert!(delete_folder(&mut conn, "gibts-nicht").is_err());
    }

    #[test]
    fn tree_counts_direct_and_recursive() {
        let db = test_db();
        let mut conn = db.0.lock().unwrap();
        let ober = create_folder(&conn, "Ober", None).unwrap();
        let mitte = create_folder(&conn, "Mitte", Some(&ober.id)).unwrap();
        let tief = create_folder(&conn, "Tief", Some(&mitte.id)).unwrap();
        make_note(&mut conn, "n1", Some(&ober.id));
        make_note(&mut conn, "n2", Some(&mitte.id));
        make_note(&mut conn, "n3", Some(&tief.id));
        make_note(&mut conn, "n4", None);
        let tree = folder_tree(&conn).unwrap();
        let ober_node = tree.iter().find(|n| n.name == "Ober").unwrap();
        let mitte_node = tree.iter().find(|n| n.name == "Mitte").unwrap();
        let tief_node = tree.iter().find(|n| n.name == "Tief").unwrap();
        assert_eq!((ober_node.note_count, ober_node.total_count), (1, 3));
        assert_eq!((mitte_node.note_count, mitte_node.total_count), (1, 2));
        assert_eq!((tief_node.note_count, tief_node.total_count), (1, 1));
        assert_eq!(tree.iter().map(|n| n.depth).max(), Some(2));
    }
}