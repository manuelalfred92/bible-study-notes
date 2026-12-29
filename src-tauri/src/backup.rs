//! `.bnotes`-Sicherung (Export/Import) und Markdown-Export (Task-Gruppe 11,
//! OpenSpec data-transfer).
//!
//! Ein `.bnotes` ist ein UTF-8-ZIP mit `manifest.json` (format, schemaVersion,
//! appVersion, exportedAt) und `data.json` (Notizen-Array + Einstellungs-Map).
//! Die lokale Bibel-Datenbank und Original-EPUBs sind nie enthalten.
//!
//! Import in zwei Phasen wie der EPUB-Import: Vorschau validiert und zählt
//! (ohne Schreibvorgänge), Commit führt „Zusammenführen" oder „Ersetzen" in
//! einer SQLite-Transaktion aus — bei Fehlern Rollback. Markdown-Export
//! schreibt pro Notiz eine UTF-8-Datei mit YAML-Frontmatter in ein
//! vom Nutzer gewähltes Verzeichnis.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::db::Db;
use crate::model::SOURCE_KINDS;
use crate::tags::get_or_create_tag;
use crate::{notes, settings};
use crate::AppError;

/// Format-Kennung und vom App verstandene Schema-Version. Die Backup-Version
/// steht seit der Kategorie-Vereinigung (= 4) gleich der DB-Schema-Version;
/// ältere Backups (1–3) werden als Legacy akzeptiert (Notizen mit
/// `category`-Feld bekommen deren Kategorie beim Restore als Tag zugeordnet).
pub const BACKUP_FORMAT: &str = "bnotes";
pub const SCHEMA_VERSION: i32 = 4;
/// Zwischenablage für Vorschauen (wie der EPUB-Import: 30 Minuten TTL).
const STAGE_TTL: Duration = Duration::from_secs(30 * 60);

fn invalid(msg: String) -> AppError {
    AppError::InvalidInput(msg)
}

fn utc_now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

// ---------------------------------------------------------------------------
// Dateiformat
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    format: String,
    schema_version: i32,
    #[serde(default)]
    app_version: Option<String>,
    #[serde(default)]
    exported_at: Option<String>,
}

/// Eine Notiz wie in `data.json`; `body_json` bleibt der exakter JSON-String
/// der Datenbank (Round-Trip ohne Neu-Serialisierung). `tags` sind die
/// Kennungen der zugeordneten Tags (leer bei alten Backups ohne Tag-Feld).
/// `category` kommt nur noch in Legacy-Backups vor; beim Restore wird die
/// Kategorie dann als Tag angelegt bzw. wiederverwendet (siehe Import).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupNote {
    id: String,
    title: String,
    body_json: String,
    /// Nur Legacy-Backups (vor der Kategorie-Vereinigung). Neue Exporte
    /// lassen das Feld weg.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    category: Option<String>,
    source_kind: String,
    created_at: String,
    updated_at: String,
    #[serde(default)]
    tags: Vec<String>,
}

/// Ein Tag wie in `data.json` (Nutzer-Metadatum, kein importierter Inhalt).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupTag {
    id: String,
    name: String,
}

/// `data.json` vor der Validierung (Notizen als rohe Werte).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupDataRaw {
    notes: Vec<Value>,
    settings: Value,
    /// `None` = altes Backup ohne Tag-Unterstützung (Feld fehlt);
    /// `Some` = Tag-Liste vorhanden (auch leer).
    #[serde(default)]
    tags: Option<Vec<Value>>,
}

/// Zwischenablage eines validierten Backups (Vorschau → Commit).
#[derive(Debug)]
pub(crate) struct StagedBackup {
    notes: Vec<BackupNote>,
    settings: Map<String, Value>,
    tags: Option<Vec<BackupTag>>,
    app_version: String,
    exported_at: Option<String>,
}

// ---------------------------------------------------------------------------
// Zwei-Phasen-Staging
// ---------------------------------------------------------------------------

struct StagedEntry {
    staged: StagedBackup,
    created: Instant,
}

fn stage_store() -> &'static Mutex<Vec<(String, StagedEntry)>> {
    static STORE: OnceLock<Mutex<Vec<(String, StagedEntry)>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(Vec::new()))
}

fn stage_put(staged: StagedBackup) -> Result<String, AppError> {
    let id = Uuid::new_v4().to_string();
    let mut store = stage_store().lock().map_err(|_| AppError::Locked)?;
    store.push((
        id.clone(),
        StagedEntry {
            staged,
            created: Instant::now(),
        },
    ));
    Ok(id)
}

/// Holt (und entfernt) ein vorbereitetes Backup; abgelaufene Einträge werden
/// verworfen.
fn stage_take(id: &str) -> Result<StagedBackup, AppError> {
    let mut store = stage_store().lock().map_err(|_| AppError::Locked)?;
    let now = Instant::now();
    store.retain(|(_, e)| now.duration_since(e.created) < STAGE_TTL);
    let pos = store
        .iter()
        .position(|(k, _)| k == id)
        .ok_or_else(|| {
            invalid("Die Backup-Vorschau ist abgelaufen. Bitte erneut vorschauen.".to_string())
        })?;
    Ok(store.remove(pos).1.staged)
}

// ---------------------------------------------------------------------------
// Export (Task 11.1)
// ---------------------------------------------------------------------------

/// Vorschau-/Commit-Ergebnis-Typen für die UI (camelCase).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupExportResult {
    pub note_count: usize,
    pub path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCommitResult {
    pub inserted: usize,
    pub updated: usize,
    pub settings_restored: usize,
    /// Beim Ersetzen übernommene Tags; beim Zusammenführen die neu
    /// eingefügten Tags (0, wenn das Backup keine Tag-Liste enthält).
    pub tags_restored: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownExportResult {
    pub file_count: usize,
    pub dir: String,
}

/// Schreibt alle Notizen und Einstellungen als `.bnotes`-ZIP. Excludes:
/// Bibel-Datenbank, Lesestatus, Original-Dateien — die Tabelle `notes` und
/// die typed `settings`-Registry sind die einzige Quelle.
fn backup_export_core(conn: &rusqlite::Connection, path: &Path) -> Result<usize, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, body_json, source_kind, created_at, updated_at
         FROM notes ORDER BY updated_at",
    )?;
    // Tag-Zuordnungen gesammelt abfragen (Notiz-ID → Tag-Kennungen, nach
    // Tag-Name sortiert für deterministische Ausgabe).
    let mut link_stmt = conn.prepare(
        "SELECT nt.note_id, nt.tag_id FROM note_tags nt
         JOIN tags t ON t.id = nt.tag_id
         ORDER BY t.name",
    )?;
    let links = link_stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut backup_notes: Vec<BackupNote> = stmt
        .query_map([], |row| {
            Ok(BackupNote {
                id: row.get("id")?,
                title: row.get("title")?,
                body_json: row.get("body_json")?,
                category: None,
                source_kind: row.get("source_kind")?,
                created_at: row.get("created_at")?,
                updated_at: row.get("updated_at")?,
                tags: Vec::new(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    {
        // Zuordnungen gesammelt: Notiz-ID → Tag-Kennungen (sortiert nach
        // Tag-Name, da die Abfrage bereits ORDER BY t.name hat).
        let mut links_by_note: HashMap<String, Vec<String>> = HashMap::new();
        for (note_id, tag_id) in links {
            links_by_note.entry(note_id).or_default().push(tag_id);
        }
        for note in backup_notes.iter_mut() {
            if let Some(tags) = links_by_note.remove(note.id.as_str()) {
                note.tags = tags;
            }
        }
    }

    // Alle Tags der Datenbank (alphabetisch nach Name).
    let mut tag_stmt = conn.prepare("SELECT id, name FROM tags ORDER BY name")?;
    let backup_tags: Vec<BackupTag> = tag_stmt
        .query_map([], |row| {
            Ok(BackupTag {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let settings_map = settings::settings_object(conn)?;
    let manifest = Manifest {
        format: BACKUP_FORMAT.to_string(),
        schema_version: SCHEMA_VERSION,
        app_version: Some(env!("CARGO_PKG_VERSION").to_string()),
        exported_at: Some(utc_now_iso()),
    };
    let manifest_json =
        serde_json::to_string_pretty(&manifest).map_err(|e| invalid(format!("{e}")))?;
    let data_json = serde_json::to_string_pretty(&serde_json::json!({
        "notes": backup_notes,
        "settings": settings_map,
        "tags": backup_tags,
    }))
    .map_err(|e| invalid(format!("{e}")))?;

    let file = std::fs::File::create(path)
        .map_err(|e| invalid(format!("Zieldatei konnte nicht geschrieben werden: {e}")))?;
    let mut zip = ZipWriter::new(std::io::BufWriter::new(file));
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("manifest.json", opts)
        .map_err(|e| invalid(format!("ZIP konnte nicht geschrieben werden: {e}")))?;
    zip.write_all(manifest_json.as_bytes())
        .map_err(|e| invalid(format!("ZIP konnte nicht geschrieben werden: {e}")))?;
    zip.start_file("data.json", opts)
        .map_err(|e| invalid(format!("ZIP konnte nicht geschrieben werden: {e}")))?;
    zip.write_all(data_json.as_bytes())
        .map_err(|e| invalid(format!("ZIP konnte nicht geschrieben werden: {e}")))?;
    zip.finish()
        .map_err(|e| invalid(format!("ZIP konnte nicht abgeschlossen werden: {e}")))?;

    Ok(backup_notes.len())
}

/// Async, damit die blockierende URI-Brücke (Android-`content://`-Ziel)
/// nicht auf dem UI-Thread läuft — derselbe Grund wie beim Dialog-Plugin.
#[tauri::command]
pub async fn backup_export(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    path: String,
) -> Result<BackupExportResult, AppError> {
    if path.trim().is_empty() {
        return Err(invalid("Kein Zieldateipfad übergeben.".into()));
    }
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    // Android: der Speichern-Dialog liefert eine `content://`-URI. Erst in
    // den app-eigenen Cache schreiben, dann über die URI-Brücke auf das Ziel
    // übertragen; die Temp-Datei wird in jedem Fall entfernt. Desktop
    // schreibt direkt an den gewählten Pfad.
    let path = crate::uri_bridge::strip_file_url(path);
    if crate::uri_bridge::is_content_uri(&path) {
        let tmp = crate::uri_bridge::cache_temp_path(&app, "bnotes")?;
        let result = backup_export_core(&conn, &tmp).and_then(|note_count| {
            crate::uri_bridge::write_from_cache(&app, &tmp, &path).map(|()| note_count)
        });
        let _ = std::fs::remove_file(&tmp);
        let note_count = result?;
        return Ok(BackupExportResult { note_count, path });
    }
    let note_count = backup_export_core(&conn, Path::new(&path))?;
    Ok(BackupExportResult { note_count, path })
}

// ---------------------------------------------------------------------------
// Validierung der Datei (Task 11.2)
// ---------------------------------------------------------------------------

/// Parst und validiert ein `.bnotes`-Archiv vollständig — ohne
/// Schreibvorgänge auf die Datenbank.
fn parse_backup(bytes: &[u8]) -> Result<StagedBackup, AppError> {
    if bytes.is_empty() {
        return Err(invalid("Die ausgewählte Datei ist leer.".into()));
    }
    let mut archive = ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|_| invalid("Die Datei ist kein gültiges ZIP-Archiv.".into()))?;

    let names: Vec<String> = archive.file_names().map(|n| n.to_string()).collect();
    if !names.iter().any(|n| n == "manifest.json") {
        return Err(invalid(
            "Die .bnotes-Datei enthält keine manifest.json.".into(),
        ));
    }
    if !names.iter().any(|n| n == "data.json") {
        return Err(invalid(
            "Die .bnotes-Datei enthält keine data.json.".into(),
        ));
    }

    let manifest_json = {
        let mut manifest_file = archive
            .by_name("manifest.json")
            .map_err(|_| invalid("manifest.json konnte nicht gelesen werden.".into()))?;
        let mut text = String::new();
        manifest_file
            .read_to_string(&mut text)
            .map_err(|_| invalid("manifest.json konnte nicht gelesen werden.".into()))?;
        text
    };
    let manifest: Manifest = serde_json::from_str(&manifest_json)
        .map_err(|_| invalid("manifest.json ist beschädigt.".into()))?;
    if manifest.format != BACKUP_FORMAT {
        return Err(invalid(
            "Die Datei ist kein .bnotes-Backup dieser App.".into(),
        ));
    }
    if manifest.schema_version > SCHEMA_VERSION {
        return Err(invalid(
            "Dieses Backup verwendet ein neueres Format. Bitte aktualisieren Sie die App zuerst."
                .into(),
        ));
    }
    // Ältere Backups (1–3) sind weiterhin lesbar: die Kategorie-Vereinigung
    // läuft beim Import über die `category`-Feld-Zuordnung zu Tags.

    let data_json = {
        let mut data_file = archive
            .by_name("data.json")
            .map_err(|_| invalid("data.json konnte nicht gelesen werden.".into()))?;
        let mut text = String::new();
        data_file
            .read_to_string(&mut text)
            .map_err(|_| invalid("data.json konnte nicht gelesen werden.".into()))?;
        text
    };
    let data: BackupDataRaw = serde_json::from_str(&data_json)
        .map_err(|_| invalid("data.json ist beschädigt oder unvollständig.".into()))?;
    let settings_map = data
        .settings
        .as_object()
        .ok_or_else(|| {
            invalid("data.json enthält keine gültige Einstellungen-Zuordnung.".to_string())
        })?
        .clone();

    let mut seen_ids: HashSet<String> = HashSet::new();
    // Tags zuerst parsen: Notiz-Zuordnungen werden gegen diese Liste geprüft.
    let staged_tags = parse_backup_tags(data.tags)?;
    let known_tag_ids: HashSet<String> = staged_tags
        .as_ref()
        .map(|tags| tags.iter().map(|t| t.id.clone()).collect())
        .unwrap_or_default();
    let mut staged_notes: Vec<BackupNote> = Vec::with_capacity(data.notes.len());
    for (i, value) in data.notes.iter().enumerate() {
        let note = parse_backup_note(value, i + 1, &known_tag_ids)?;
        if !seen_ids.insert(note.id.clone()) {
            return Err(invalid(format!(
                "Notiz {}: doppelte Kennung im Backup.",
                i + 1
            )));
        }
        staged_notes.push(note);
    }

    Ok(StagedBackup {
        notes: staged_notes,
        settings: settings_map,
        tags: staged_tags,
        app_version: manifest.app_version.unwrap_or_else(|| "unbekannt".to_string()),
        exported_at: manifest.exported_at,
    })
}

/// Parst und validiert die Tag-Liste aus `data.json`. `None` (Feld fehlt)
/// bedeutet ein altes Backup ohne Tags; sonst werden Kennung (UUID), Name
/// (nicht leer), doppelte Kennungen und doppelte Namen (Falt-Form, also
/// Groß-/Kleinschreibung und Umlaute egal) geprüft.
fn parse_backup_tags(raw: Option<Vec<Value>>) -> Result<Option<Vec<BackupTag>>, AppError> {
    let Some(raw) = raw else { return Ok(None) };
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut seen_folds: HashSet<String> = HashSet::new();
    let mut tags: Vec<BackupTag> = Vec::with_capacity(raw.len());
    for (i, value) in raw.iter().enumerate() {
        let pos = i + 1;
        let obj = value
            .as_object()
            .ok_or_else(|| invalid(format!("Kategorie {pos}: erwartet ein Objekt.")))?;
        let id = obj
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| invalid(format!("Kategorie {pos}: fehlende Kennung (id).")))?;
        if Uuid::parse_str(id).is_err() {
            return Err(invalid(format!(
                "Kategorie {pos}: ungültige Kennung (erwartet UUID)."
            )));
        }
        if !seen_ids.insert(id.to_string()) {
            return Err(invalid(format!(
                "Kategorie {pos}: doppelte Kennung im Backup."
            )));
        }
        let name = obj
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("Kategorie {pos}: fehlender Name.")))?;
        if name.trim().is_empty() {
            return Err(invalid(format!("Kategorie {pos}: leerer Name.")));
        }
        let fold = crate::notes::fold_text(name);
        if !seen_folds.insert(fold) {
            return Err(invalid(format!(
                "Kategorie {pos}: doppelter Kategorie-Name „{name}“ im Backup."
            )));
        }
        tags.push(BackupTag {
            id: id.to_string(),
            name: name.to_string(),
        });
    }
    Ok(Some(tags))
}

/// Validiert eine einzelne Notizzeile aus `data.json` (Form, Pflichtfelder,
/// Kategorien, Kennungen, Zeitstempel, Tag-Verweise).
fn parse_backup_note(
    value: &Value,
    pos: usize,
    known_tag_ids: &HashSet<String>,
) -> Result<BackupNote, AppError> {
    let obj = value
        .as_object()
        .ok_or_else(|| invalid(format!("Notiz {pos}: erwartet ein Objekt.")))?;
    let string_field = |name: &str| {
        obj.get(name)
            .and_then(Value::as_str)
            .map(|s| s.to_string())
    };

    let id = string_field("id")
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| invalid(format!("Notiz {pos}: fehlende Kennung (id).")))?;
    if Uuid::parse_str(&id).is_err() {
        return Err(invalid(format!(
            "Notiz {pos}: ungültige Kennung (erwartet UUID)."
        )));
    }
    let title = string_field("title")
        .ok_or_else(|| invalid(format!("Notiz {pos}: fehlender Titel.")))?;
    if title.trim().is_empty() {
        return Err(invalid(format!("Notiz {pos}: leerer Titel.")));
    }
    let body_json = string_field("bodyJson")
        .ok_or_else(|| invalid(format!("Notiz {pos}: fehlender Notizinhalt (bodyJson).")))?;
    if serde_json::from_str::<Value>(&body_json).is_err() {
        return Err(invalid(format!(
            "Notiz {pos}: bodyJson ist kein gültiges JSON."
        )));
    }
    // `category` ist nur Legacy (vor der Kategorie-Vereinigung): Freitext,
    // keine Enum-Prüfung. Leerer/Whitespace-Wert gilt wie fehlendes Feld.
    let category = string_field("category").filter(|s| !s.trim().is_empty());
    let source_kind = string_field("sourceKind")
        .ok_or_else(|| invalid(format!("Notiz {pos}: fehlender Quellen-Typ.")))?;
    if !SOURCE_KINDS.contains(&source_kind.as_str()) {
        return Err(invalid(format!(
            "Notiz {pos}: unbekannter Quellen-Typ: {source_kind}"
        )));
    }
    let timestamp = |name: &str, value: Option<String>| -> Result<String, AppError> {
        let v = value.filter(|s| !s.trim().is_empty())
            .ok_or_else(|| invalid(format!("Notiz {pos}: fehlender Zeitstempel ({name}).")))?;
        if DateTime::parse_from_rfc3339(&v).is_err() {
            return Err(invalid(format!(
                "Notiz {pos}: ungültiger Zeitstempel ({name})."
            )));
        }
        Ok(v)
    };
    let created_at = timestamp("createdAt", string_field("createdAt"))?;
    let updated_at = timestamp("updatedAt", string_field("updatedAt"))?;

    // Tag-Zuordnungen (optional; altes Backup ohne Feld → leer). Jede
    // Kennung muss in der Tag-Liste des Backups vorkommen.
    let mut tags: Vec<String> = Vec::new();
    if let Some(raw_tags) = value.get("tags") {
        if raw_tags.is_null() {
            // Explizites null wie fehlendes Feld.
        } else {
            let arr = raw_tags.as_array().ok_or_else(|| {
                invalid(format!("Notiz {pos}: tags muss eine Liste sein."))
            })?;
            for (j, tag_value) in arr.iter().enumerate() {
                let tag_id = tag_value.as_str().ok_or_else(|| {
                    invalid(format!("Notiz {pos}: Tag-Eintrag {} ist keine Kennung.", j + 1))
                })?;
                if tag_id.trim().is_empty() {
                    return Err(invalid(format!(
                        "Notiz {pos}: leerer Tag-Verweis (Eintrag {}).",
                        j + 1
                    )));
                }
                if !known_tag_ids.contains(tag_id) {
                    return Err(invalid(format!(
                        "Notiz {pos}: unbekannter Tag-Verweis „{tag_id}“ (nicht in der Tag-Liste)."
                    )));
                }
                if !tags.contains(&tag_id.to_string()) {
                    tags.push(tag_id.to_string());
                }
            }
        }
    }

    Ok(BackupNote {
        id,
        title,
        body_json,
        category,
        source_kind,
        created_at,
        updated_at,
        tags,
    })
}

// ---------------------------------------------------------------------------
// Vorschau: Validierung + Zusammenfassung (Task 11.2)
// ---------------------------------------------------------------------------

/// Vorschau-Zusammenfassung für die UI: Notizen zählen sich gegen den
/// lokalen Stand (neu/bekannt, davon neuere Bearbeitungen).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupImportPreview {
    pub preview_id: String,
    pub note_count: usize,
    pub new_count: usize,
    pub existing_count: usize,
    pub newer_count: usize,
    pub app_version: String,
    pub exported_at: Option<String>,
}

/// Ist `candidate` neuer als `local`? Primär über RFC-3339-Vergleich,
/// sonst Textvergleich (defensiv gegen ungewöhnliche Zeitstempel).
fn is_newer(candidate: &str, local: &str) -> bool {
    match (
        DateTime::parse_from_rfc3339(candidate),
        DateTime::parse_from_rfc3339(local),
    ) {
        (Ok(a), Ok(b)) => a > b,
        _ => candidate > local,
    }
}

/// Kern der Vorschau: parsen, validieren, gegen den lokalen Stand zählen und
/// zwischenablegen — ohne Daten-Schreibvorgänge (Spec: „before changing any
/// data").
pub(crate) fn backup_preview_core(
    conn: &rusqlite::Connection,
    bytes: &[u8],
) -> Result<BackupImportPreview, AppError> {
    let staged = parse_backup(bytes)?;

    // Lokaler Stand: id → updatedAt.
    let mut local: HashMap<String, String> = HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT id, updated_at FROM notes")?;
        let rows = stmt
            .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
        for row in rows {
            let (id, updated) = row?;
            local.insert(id, updated);
        }
    }

    let mut new_count = 0usize;
    let mut existing_count = 0usize;
    let mut newer_count = 0usize;
    for note in &staged.notes {
        match local.get(&note.id) {
            None => new_count += 1,
            Some(local_updated) => {
                existing_count += 1;
                if is_newer(&note.updated_at, local_updated) {
                    newer_count += 1;
                }
            }
        }
    }

    // Felder für die Antwort sichern, bevor `staged` in den Speicher wandert.
    let app_version = staged.app_version.clone();
    let exported_at = staged.exported_at.clone();
    let preview_id = stage_put(staged)?;
    Ok(BackupImportPreview {
        preview_id,
        note_count: new_count + existing_count,
        new_count,
        existing_count,
        newer_count,
        app_version,
        exported_at,
    })
}

#[tauri::command]
pub async fn backup_import_preview(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    path: String,
) -> Result<BackupImportPreview, AppError> {
    if path.trim().is_empty() {
        return Err(invalid("Kein Dateipfad übergeben.".into()));
    }
    // Android: `content://`-URIs über die URI-Brücke in den Cache kopieren.
    let resolved = crate::uri_bridge::resolve_input_path(&app, &path)?;
    let bytes = std::fs::read(&resolved)
        .map_err(|e| invalid(format!("Datei konnte nicht gelesen werden: {e}")))?;
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    backup_preview_core(&conn, &bytes)
}

// ---------------------------------------------------------------------------
// Commit: Zusammenführen oder Ersetzen (Task 11.3)
// ---------------------------------------------------------------------------

/// Führt ein zwischengelegtes Backup aus. `mode` ist „merge" (zusammenführen)
/// oder „replace" (ersetzen). Beide Varianten laufen in einer Transaktion —
/// bei Fehlern bleibt alles unverändert (Rollback).
pub(crate) fn backup_import_commit_core(
    conn: &mut rusqlite::Connection,
    staged: StagedBackup,
    mode: &str,
) -> Result<BackupCommitResult, AppError> {
    match mode {
        "merge" => backup_merge(conn, staged),
        "replace" => backup_replace(conn, staged),
        other => Err(invalid(format!("Unbekannter Import-Modus: {other}"))),
    }
}

/// Insert/Update-Zeile für eine Backup-Notiz; Titel werden wie bei
/// create/update geprüft (Längenlimit) — eine Ablehnung klappt die
/// Transaktion (Rollback-Test).
fn insert_note_row(
    conn: &rusqlite::Connection,
    note: &BackupNote,
) -> Result<(), AppError> {
    let title = notes::validate_title(&note.title)?;
    let body_value: Value = serde_json::from_str(&note.body_json)
        .map_err(|_| invalid(format!("Notiz {}: bodyJson ist kein gültiges JSON.", note.id)))?;
    let body_text = notes::extract_body_text(&body_value);
    let body_text_fold = notes::fold_text(&body_text);
    let title_fold = notes::fold_text(&title);
    conn.execute(
        "INSERT INTO notes (id, title, title_fold, body_json, body_text, body_text_fold,
                            source_kind, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            note.id,
            title,
            title_fold,
            note.body_json,
            body_text,
            body_text_fold,
            note.source_kind,
            note.created_at,
            note.updated_at,
        ],
    )?;
    Ok(())
}

/// Ordnet Backup-Tags den lokalen Kennungen zu und ergänzt fehlende Tags.
/// Regel: gleiche Kennung → lokal bleibt (wie bei Notizen ohne Zeitstempel
/// gewinnt der lokale Stand); sonst gleicher Name (Falt-Form, Umlaute und
/// Groß-/Kleinschreibung egal) → Zuordnung auf den vorhandenen lokalen Tag;
/// sonst neuer Tag wird mit seiner Backup-Kennung eingefügt. Liefert die
/// Zuordnung (Backup-Kennung → lokale Kennung) und die Anzahl eingefügter
/// Tags. Muss innerhalb der Import-Transaktion laufen.
fn merge_tags(
    tx: &rusqlite::Connection,
    backup_tags: &[BackupTag],
) -> Result<(HashMap<String, String>, usize), AppError> {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut inserted = 0usize;
    for tag in backup_tags {
        // Gleiche Kennung vorhanden?
        let by_id: Option<String> = tx
            .query_row("SELECT id FROM tags WHERE id = ?1", params![tag.id], |row| {
                row.get(0)
            })
            .optional()?;
        if by_id.is_some() {
            map.insert(tag.id.clone(), tag.id.clone());
            continue;
        }
        // Gleicher Name (gefaltet) unter anderer Kennung?
        let fold = notes::fold_text(&tag.name);
        let by_name: Option<String> = tx
            .query_row("SELECT id FROM tags WHERE name_fold = ?1", params![fold], |row| {
                row.get(0)
            })
            .optional()?;
        if let Some(local_id) = by_name {
            map.insert(tag.id.clone(), local_id);
            continue;
        }
        tx.execute(
            "INSERT INTO tags (id, name, name_fold, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![tag.id, tag.name, fold, notes::now_rfc3339()],
        )?;
        map.insert(tag.id.clone(), tag.id.clone());
        inserted += 1;
    }
    Ok((map, inserted))
}

/// Setzt die Tag-Zuordnungen einer Notiz (Kennungen sind bereits lokal
/// gemappt); bestehende Zuordnungen werden ersetzt.
fn set_note_tag_links(
    tx: &rusqlite::Connection,
    note_id: &str,
    tag_ids: &[String],
) -> Result<(), AppError> {
    tx.execute("DELETE FROM note_tags WHERE note_id = ?1", params![note_id])?;
    for tag_id in tag_ids {
        tx.execute(
            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
            params![note_id, tag_id],
        )?;
    }
    Ok(())
}

/// Ordnet einer Legacy-Notiz (mit `category`-Feld aus einer Zeit vor der
/// Kategorie-Vereinigung) ihre Kategorie als Tag zu: anlegen oder das lokale
/// Gegenstück über den Namen wieder verwenden (Groß-/Kleinschreibung und
/// Umlauten egal — Vergleich über die Falt-Form). Der Cache hält die
/// Zuordnung pro Import, damit dieselbe Kategorie nicht mehrfach angelegt
/// und auch nicht mehrfach gezählt wird. Zweiter Rückgabewert: wurde der
/// Tag neu angelegt (zählt für `tags_restored`).
fn assign_legacy_category(
    tx: &rusqlite::Connection,
    note: &BackupNote,
    cache: &mut HashMap<String, String>,
) -> Result<Option<(String, bool)>, AppError> {
    let Some(name) = note.category.as_deref() else {
        return Ok(None);
    };
    let key = notes::fold_text(name);
    if let Some(id) = cache.get(&key) {
        return Ok(Some((id.clone(), false)));
    }
    let existed = tx
        .query_row("SELECT 1 FROM tags WHERE name_fold = ?1", params![key], |_| {
            Ok(())
        })
        .optional()?
        .is_some();
    let tag = get_or_create_tag(tx, name)?;
    cache.insert(key, tag.id.clone());
    Ok(Some((tag.id, !existed)))
}

/// Zusammenführen: lokale-only-Notizen bleiben, neue UUIDs werden eingefügt,
/// gleiche UUIDs nur aktualisiert, wenn die Backup-Fassung neuer ist.
/// Tags werden nach Kennung und Name zusammengeführt; die Zuordnungen
/// eingefügter und aktualisierter Notizen kommen aus dem Backup. Legacy-
/// Notizen mit `category`-Feld bekommen zusätzlich ihre Kategorie als Tag
/// zugeordnet (angelegt oder nach Name wiederverwendet).
/// Einstellungen bleiben beim Zusammenführen unangetastet (Spec).
fn backup_merge(
    conn: &mut rusqlite::Connection,
    staged: StagedBackup,
) -> Result<BackupCommitResult, AppError> {
    let tx = conn.transaction()?;
    // Tags zuerst, damit Notiz-Zuordnungen auf gültige Kennungen zeigen.
    let (tag_map, tags_inserted) = match &staged.tags {
        Some(tags) => merge_tags(&tx, tags)?,
        None => (HashMap::new(), 0),
    };
    let map_tags = |ids: &[String]| -> Vec<String> {
        ids.iter()
            .filter_map(|id| tag_map.get(id).cloned())
            .collect()
    };
    let mut inserted = 0usize;
    let mut updated = 0usize;
    // Legacy-Kategorien (Feld `category`) werden als Tags zugeordnet; der
    // Cache verhindert, dass dieselbe Kategorie mehrfach angelegt wird.
    let mut category_cache: HashMap<String, String> = HashMap::new();
    let mut category_tags_created = 0usize;
    for note in &staged.notes {
        let exists: Option<i64> = tx
            .query_row("SELECT 1 FROM notes WHERE id = ?1", params![note.id], |row| {
                row.get(0)
            })
            .optional()?;
        match exists {
            None => {
                insert_note_row(&tx, note)?;
                let mut links = map_tags(&note.tags);
                if let Some((tag_id, created)) =
                    assign_legacy_category(&tx, note, &mut category_cache)?
                {
                    links.push(tag_id);
                    if created {
                        category_tags_created += 1;
                    }
                }
                set_note_tag_links(&tx, &note.id, &links)?;
                inserted += 1;
            }
            Some(_) => {
                let local_updated: String = tx.query_row(
                    "SELECT updated_at FROM notes WHERE id = ?1",
                    params![note.id],
                    |row| row.get(0),
                )?;
                if is_newer(&note.updated_at, &local_updated) {
                    let title = notes::validate_title(&note.title)?;
                    let body_value: Value = serde_json::from_str(&note.body_json)
                        .map_err(|_| {
                            invalid(format!("Notiz {}: bodyJson ist kein gültiges JSON.", note.id))
                        })?;
                    let body_text = notes::extract_body_text(&body_value);
                    let body_text_fold = notes::fold_text(&body_text);
                    let title_fold = notes::fold_text(&title);
                    tx.execute(
                        "UPDATE notes SET title = ?1, title_fold = ?2, body_json = ?3,
                                            body_text = ?4, body_text_fold = ?5,
                                            source_kind = ?6, updated_at = ?7
                         WHERE id = ?8",
                        params![
                            title,
                            title_fold,
                            note.body_json,
                            body_text,
                            body_text_fold,
                            note.source_kind,
                            note.updated_at,
                            note.id,
                        ],
                    )?;
                    // Die neuere Backup-Fassung bringt auch ihre Zuordnungen
                    // mit — außer das Backup hat gar keine Tag-Liste (dann
                    // bleiben die lokalen Zuordnungen der Notiz erhalten).
                    // Die Legacy-Kategorie wird in beiden Fällen zusätzlich
                    // zugeordnet.
                    let category_tag = assign_legacy_category(&tx, note, &mut category_cache)?;
                    if let Some((_, true)) = category_tag {
                        category_tags_created += 1;
                    }
                    if staged.tags.is_some() {
                        let mut links = map_tags(&note.tags);
                        if let Some((tag_id, _)) = &category_tag {
                            links.push(tag_id.clone());
                        }
                        set_note_tag_links(&tx, &note.id, &links)?;
                    } else if let Some((tag_id, _)) = &category_tag {
                        tx.execute(
                            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
                            params![note.id, tag_id],
                        )?;
                    }
                    updated += 1;
                }
                // Ältere oder gleich alte Backup-Fassung: lokale Fassung bleibt
                // (inklusive ihrer Zuordnungen); die Legacy-Kategorie wird
                // einer lokalen, neueren Fassung nicht übergestülpt.
            }
        }
    }
    tx.commit()?;
    Ok(BackupCommitResult {
        inserted,
        updated,
        settings_restored: 0,
        tags_restored: tags_inserted + category_tags_created,
    })
}

/// Ersetzen: alle Notizen werden durch die Backup-Notizen ersetzt und die
/// Einstellungen wiederhergestellt. Enthält das Backup eine Tag-Liste, wird
/// auch die Tag-Liste vollständig ersetzt (Zuordnungen verschwinden per
/// Kaskade mit den Notizen bzw. Tags). Fehlt sie (altes Backup), bleiben
/// lokale Tags unangetastet. Legacy-Notizen mit `category`-Feld bekommen
/// ihre Kategorie zusätzlich als Tag zugeordnet (nach dem Tag-Aufbau,
/// damit die Kategorie auf der frisch eingesetzten Tag-Liste sitzt).
/// Die lokale Bibel-Datenbank bleibt erhalten (Spec) — `bible_*`- und
/// `reading_state`-Tabellen werden nie angefasst.
fn backup_replace(
    conn: &mut rusqlite::Connection,
    staged: StagedBackup,
) -> Result<BackupCommitResult, AppError> {
    let tx = conn.transaction()?;
    // Titel zuerst prüfen, damit eine Ablehnung vor dem Löschen passiert.
    for note in &staged.notes {
        notes::validate_title(&note.title)?;
    }
    // Tags vor den Notizen einsetzen: Zuordnungen verlangen existierende Tags.
    let mut tags_restored = 0usize;
    if let Some(backup_tags) = &staged.tags {
        tx.execute("DELETE FROM tags", [])?;
        for tag in backup_tags {
            tx.execute(
                "INSERT INTO tags (id, name, name_fold, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![tag.id, tag.name, notes::fold_text(&tag.name), notes::now_rfc3339()],
            )?;
            tags_restored += 1;
        }
    }
    tx.execute("DELETE FROM notes", [])?;
    let mut category_cache: HashMap<String, String> = HashMap::new();
    for note in &staged.notes {
        insert_note_row(&tx, note)?;
        let mut links: Vec<String> = Vec::new();
        if staged.tags.is_some() {
            links.extend(note.tags.iter().cloned());
        }
        if let Some((tag_id, created)) =
            assign_legacy_category(&tx, note, &mut category_cache)?
        {
            links.push(tag_id);
            if created {
                tags_restored += 1;
            }
        }
        if !links.is_empty() {
            set_note_tag_links(&tx, &note.id, &links)?;
        }
    }
    let settings_restored = settings::restore_from_backup(&tx, &staged.settings)?;
    tx.commit()?;
    Ok(BackupCommitResult {
        inserted: staged.notes.len(),
        updated: 0,
        settings_restored,
        tags_restored,
    })
}

#[tauri::command]
pub fn backup_import_commit(
    app: tauri::AppHandle,
    db: tauri::State<Db>,
    preview_id: String,
    mode: String,
) -> Result<BackupCommitResult, AppError> {
    let staged = stage_take(&preview_id)?;
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    let result = backup_import_commit_core(&mut conn, staged, &mode)?;
    // Import-Kopie im Cache ist nach dem Commit nicht mehr nötig.
    crate::uri_bridge::clean_import_cache(&app);
    Ok(result)
}

// ---------------------------------------------------------------------------
// Markdown-Export (Task 11.4)
// ---------------------------------------------------------------------------

/// Markdown-Sonderzeichen in Klartext-Textknoten escapen (CommonMark-
/// Escapables, die in Fließtext stören könnten).
fn md_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    for c in text.chars() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Inline-Inhalt einer Knotenliste (Textknoten mit Marks, harte Umbrüche).
fn md_inline(node: &Value) -> String {
    let type_ = node.get("type").and_then(Value::as_str).unwrap_or("");
    if type_ == "text" {
        let text = node.get("text").and_then(Value::as_str).unwrap_or("");
        let mut s = md_escape(text);
        if let Some(marks) = node.get("marks").and_then(Value::as_array) {
            let mut strong = false;
            let mut em = false;
            let mut link_href: Option<String> = None;
            for mark in marks {
                match mark.get("type").and_then(Value::as_str).unwrap_or("") {
                    "strong" => strong = true,
                    "em" => em = true,
                    "link" => {
                        link_href = mark
                            .get("attrs")
                            .and_then(|a| a.get("href"))
                            .and_then(Value::as_str)
                            .map(String::from);
                    }
                    // underline & Co.: ohne Markdown-Äquivalent → Klartext.
                    _ => {}
                }
            }
            if em {
                s = format!("*{s}*");
            }
            if strong {
                s = format!("**{s}**");
            }
            if let Some(href) = link_href {
                s = format!("[{s}]({href})");
            }
        }
        s
    } else if type_ == "hard_break" {
        "  \n".to_string()
    } else {
        // Andere Knoten (sollte inline nicht vorkommen): Inhalt durchreichen.
        node.get("content")
            .and_then(Value::as_array)
            .map(|kids| kids.iter().map(md_inline).collect())
            .unwrap_or_default()
    }
}

/// Alle Inline-Kinder eines Knotens zu einer Zeile verbinden.
fn md_inline_all(content: &[Value]) -> String {
    content.iter().map(md_inline).collect()
}

/// Eine Liste (Kugel/Nummer) als Markdown-Block; verschachtelte Listen
/// werden eingerückt.
fn md_list(node: &Value, indent: &str, ordered: bool) -> String {
    let mut out = String::new();
    let items = node.get("content").and_then(Value::as_array);
    let Some(items) = items else { return out };
    for (i, item) in items.iter().enumerate() {
        let marker = if ordered {
            format!("{}.", i + 1)
        } else {
            "-".to_string()
        };
        let kids = item
            .get("content")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut first_line: Option<String> = None;
        let mut rest: Vec<String> = Vec::new();
        for kid in &kids {
            match kid.get("type").and_then(Value::as_str).unwrap_or("") {
                "paragraph" => {
                    let t = md_inline_all(
                        kid.get("content")
                            .and_then(Value::as_array)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]),
                    );
                    if t.trim().is_empty() {
                        continue;
                    }
                    match first_line {
                        None => first_line = Some(t),
                        Some(_) => rest.push(format!("{indent}  {t}")),
                    }
                }
                "bullet_list" | "ordered_list" => {
                    let nested_ordered =
                        kid.get("type").and_then(Value::as_str) == Some("ordered_list");
                    rest.push(md_list(kid, &format!("{indent}  "), nested_ordered));
                }
                _ => {}
            }
        }
        out.push_str(&format!("{indent}{marker} {}\n", first_line.unwrap_or_default()));
        for line in rest {
            out.push_str(&line);
            if !line.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    out
}

/// Zitattexte (bibleQuote mit Caption, blockquote ohne) als `> `-Block.
fn md_quote(node: &Value, has_caption: bool) -> String {
    let mut lines: Vec<String> = Vec::new();
    if has_caption {
        let attrs = node.get("attrs");
        let reference = attrs
            .and_then(|a| a.get("reference"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let translation = attrs
            .and_then(|a| a.get("translation"))
            .and_then(Value::as_str)
            .unwrap_or("NWT");
        if !reference.is_empty() {
            lines.push(format!("> *{reference} · {translation}*"));
            lines.push(">".to_string());
        }
    }
    // Zitatinhalt: Absätze je Zeile, Leerzeilen zwischen Absätzen im Zitat.
    let content = node
        .get("content")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut first_para = true;
    for kid in &content {
        if kid.get("type").and_then(Value::as_str) != Some("paragraph") {
            continue;
        }
        if !first_para {
            lines.push(">".to_string());
        }
        first_para = false;
        let text = md_inline_all(
            kid.get("content")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]),
        );
        for line in text.lines() {
            lines.push(format!("> {line}"));
        }
    }
    lines.join("\n")
}

/// Ein Einzelknoten als Markdown-Block (ohne Trenn-Leerzeilen).
fn md_block(node: &Value, indent: &str) -> Option<String> {
    let content = || {
        node.get("content")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    match node.get("type").and_then(Value::as_str).unwrap_or("") {
        "heading" => {
            let level = node
                .get("attrs")
                .and_then(|a| a.get("level"))
                .and_then(Value::as_i64)
                .unwrap_or(1)
                .clamp(1, 6) as usize;
            Some(format!("{} {}", "#".repeat(level), md_inline_all(&content())))
        }
        "paragraph" => {
            let text = md_inline_all(&content());
            if text.trim().is_empty() {
                None
            } else {
                Some(text)
            }
        }
        "bibleQuote" => Some(md_quote(node, true)),
        "blockquote" => Some(md_quote(node, false)),
        "bullet_list" => Some(md_list(node, indent, false)),
        "ordered_list" => Some(md_list(node, indent, true)),
        "horizontal_rule" => Some("---".to_string()),
        // Unbekannte Knoten: Kinder durchreichen, sonst nichts.
        _ => {
            let kids = content();
            if kids.is_empty() {
                None
            } else {
                Some(md_blocks(&kids, indent))
            }
        }
    }
}

/// Mehrere Blöcke, mit Leerzeilen getrennt.
fn md_blocks(nodes: &[Value], indent: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for node in nodes {
        if let Some(block) = md_block(node, indent) {
            if !block.trim().is_empty() {
                parts.push(block);
            }
        }
    }
    parts.join("\n\n")
}

/// ProseMirror-Dokument-JSON → Markdown-Body (ohne Frontmatter).
pub(crate) fn doc_to_markdown(doc: &Value) -> String {
    let body = match doc.get("content").and_then(Value::as_array) {
        Some(content) => md_blocks(content, ""),
        None => String::new(),
    };
    let body = body.trim_end();
    if body.is_empty() {
        String::new()
    } else {
        format!("{body}\n")
    }
}

/// YAML-Doppel-String escapen (Backslash und Anführungszeichen).
fn yaml_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

/// YAML-Frontmatter (title, tags, updated) — Spec: Markdown-Export. `tags`
/// ist immer vorhanden (YAML-Liste, leer als `[]`); die Kategoriernamen
/// stehen als maskierte, in Anführungszeichen gesetzte Strings in einer
/// Flow-Liste. Wird auch vom Einzel-Notiz-Export (export.rs) wiederverwendet.
pub(crate) fn front_matter(title: &str, tags: &[String], updated: &str) -> String {
    let tag_list = if tags.is_empty() {
        "[]".to_string()
    } else {
        let items: Vec<String> = tags
            .iter()
            .map(|t| format!("\"{}\"", yaml_escape(t)))
            .collect();
        format!("[{}]", items.join(", "))
    };
    format!(
        "---\ntitle: \"{}\"\ntags: {}\nupdated: {}\n---\n\n",
        yaml_escape(title),
        tag_list,
        updated
    )
}

/// Titel → sicherer Datei-Basisname: unsichere Zeichen und Steuerzeichen
/// werden durch `-` ersetzt, führende/nachfolgende Punkte und Leerzeichen
/// abgeschnitten, Länge auf 60 Zeichen begrenzt (Dateisystem-Limit 255
/// Bytes, Umlaute belegen bis zu 4 Bytes).
fn sanitize_filename_base(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || (c as u32) < 0x20 {
            out.push('-');
        } else {
            out.push(c);
        }
    }
    let trimmed = out.trim().trim_end_matches('.').trim().to_string();
    let capped: String = trimmed.chars().take(60).collect();
    if capped.trim().is_empty() {
        "notiz".to_string()
    } else {
        capped
    }
}

/// Dateiname aus dem Titel, mit `-2`/`-3`-Suffix bei Kollision (auch
/// innerhalb desselben Exports) — nichts wird überschrieben.
fn unique_filename(title: &str, dir: &Path, used: &mut HashSet<String>) -> String {
    let base = sanitize_filename_base(title);
    let mut candidate = format!("{base}.md");
    let mut n = 2u32;
    while used.contains(&candidate) || dir.join(&candidate).exists() {
        candidate = format!("{base}-{n}.md");
        n += 1;
    }
    used.insert(candidate.clone());
    candidate
}

/// Kern des Markdown-Exports: eine UTF-8-Datei pro (ausgewählter oder aller)
/// Notiz in `dir`.
pub(crate) fn markdown_export_core(
    conn: &rusqlite::Connection,
    dir: &Path,
    note_id: Option<&str>,
) -> Result<usize, AppError> {
    if !dir.is_dir() {
        return Err(invalid(
            "Das Zielverzeichnis wurde nicht gefunden.".into(),
        ));
    }
    let mut sql = String::from(
        "SELECT id, title, body_json, updated_at FROM notes",
    );
    if note_id.is_some() {
        sql.push_str(" WHERE id = ?1");
    }
    sql.push_str(" ORDER BY title");
    let mut stmt = conn.prepare(&sql)?;
    let rows: Vec<(String, String, String, String)> = if let Some(id) = note_id {
        stmt.query_map(params![id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?
    } else {
        stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?
    };
    if let Some(id) = note_id {
        if rows.is_empty() {
            return Err(AppError::NotFound(id.to_string()));
        }
    }
    // Tag-Namen pro Notiz gesammelt abfragen (sortiert nach Tag-Name für
    // deterministische Frontmatter-Reihenfolge).
    let mut link_stmt = conn.prepare(
        "SELECT nt.note_id, t.name FROM note_tags nt
         JOIN tags t ON t.id = nt.tag_id
         ORDER BY t.name",
    )?;
    let links = link_stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut tags_by_note: HashMap<String, Vec<String>> = HashMap::new();
    for (note_id, tag_name) in links {
        tags_by_note.entry(note_id).or_default().push(tag_name);
    }

    let mut used: HashSet<String> = HashSet::new();
    let mut count = 0usize;
    for (id, title, body_json, updated_at) in rows {
        let body: Value =
            serde_json::from_str(&body_json).unwrap_or(Value::Null);
        let tags = tags_by_note.get(&id).cloned().unwrap_or_default();
        let markdown = format!(
            "{}{}",
            front_matter(&title, &tags, &updated_at),
            doc_to_markdown(&body)
        );
        let name = unique_filename(&title, dir, &mut used);
        std::fs::write(dir.join(name), markdown.as_bytes())
            .map_err(|e| invalid(format!("Datei konnte nicht geschrieben werden: {e}")))?;
        count += 1;
    }
    Ok(count)
}

#[tauri::command]
pub fn markdown_export(
    db: tauri::State<Db>,
    dir: String,
    note_id: Option<String>,
) -> Result<MarkdownExportResult, AppError> {
    if dir.trim().is_empty() {
        return Err(invalid("Kein Zielverzeichnis übergeben.".into()));
    }
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    let file_count = markdown_export_core(&conn, Path::new(&dir), note_id.as_deref())?;
    Ok(MarkdownExportResult { file_count, dir })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;
    use std::path::PathBuf;

    // ----- Helfer --------------------------------------------------------

    fn test_db() -> Db {
        Db::open_in_memory().unwrap()
    }

    fn doc(text: &str) -> String {
        serde_json::json!({
            "type": "doc",
            "content": [
                {"type": "paragraph", "content": [{"type": "text", "text": text}]}
            ]
        })
        .to_string()
    }

    const ID_A: &str = "11111111-1111-4111-8111-111111111111";
    const ID_B: &str = "22222222-2222-4222-8222-222222222222";
    const ID_C: &str = "33333333-3333-4333-8333-333333333333";
    const ID_D: &str = "44444444-4444-4444-8444-444444444444";

    const T1: &str = "2026-01-01T10:00:00Z";
    const T2: &str = "2026-01-02T10:00:00Z";
    const T3: &str = "2026-01-03T10:00:00Z";

    fn make_note(id: &str, title: &str, updated: &str) -> BackupNote {
        BackupNote {
            id: id.to_string(),
            title: title.to_string(),
            body_json: doc(&format!("Inhalt von {title}")),
            category: None,
            source_kind: "manual".to_string(),
            created_at: T1.to_string(),
            updated_at: updated.to_string(),
            tags: Vec::new(),
        }
    }

    fn insert_local(db: &Db, note: &BackupNote) {
        let conn = db.0.lock().unwrap();
        insert_note_row(&conn, note).unwrap();
    }

    fn note_count(db: &Db) -> i64 {
        let conn = db.0.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
            .unwrap()
    }

    /// Liefert title, body_json, source_kind, created_at, updated_at.
    fn fetch_note(db: &Db, id: &str) -> (String, String, String, String, String) {
        let conn = db.0.lock().unwrap();
        conn.query_row(
            "SELECT title, body_json, source_kind, created_at, updated_at
             FROM notes WHERE id = ?1",
            params![id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap()
    }

    fn note_json(
        id: &str,
        title: &str,
        body: &str,
        source_kind: &str,
        created: &str,
        updated: &str,
    ) -> Value {
        serde_json::json!({
            "id": id,
            "title": title,
            "bodyJson": body,
            "sourceKind": source_kind,
            "createdAt": created,
            "updatedAt": updated,
        })
    }

    fn manifest_json(format: &str, schema_version: i32) -> String {
        serde_json::json!({
            "format": format,
            "schemaVersion": schema_version,
            "appVersion": "0.1.0",
            "exportedAt": "2026-01-01T00:00:00Z",
        })
        .to_string()
    }

    fn build_zip(entries: &[(&str, String)]) -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for (name, content) in entries {
                zip.start_file(*name, opts).unwrap();
                zip.write_all(content.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
        }
        buf.into_inner()
    }

    fn backup_bytes(notes: Vec<Value>, settings: Value) -> Vec<u8> {
        build_zip(&[
            ("manifest.json", manifest_json(BACKUP_FORMAT, SCHEMA_VERSION)),
            (
                "data.json",
                serde_json::json!({"notes": notes, "settings": settings}).to_string(),
            ),
        ])
    }

    /// Wie `backup_bytes`, aber mit expliziter Tag-Liste in `data.json`.
    fn backup_bytes_with_tags(notes: Vec<Value>, settings: Value, tags: Value) -> Vec<u8> {
        build_zip(&[
            ("manifest.json", manifest_json(BACKUP_FORMAT, SCHEMA_VERSION)),
            (
                "data.json",
                serde_json::json!({"notes": notes, "settings": settings, "tags": tags}).to_string(),
            ),
        ])
    }

    /// Backup im alten Format: Schema-Version 1, keine Tag-Liste in
    /// `data.json` — Notizen tragen stattdessen das `category`-Feld.
    fn legacy_backup_bytes(notes: Vec<Value>) -> Vec<u8> {
        build_zip(&[
            ("manifest.json", manifest_json(BACKUP_FORMAT, 1)),
            (
                "data.json",
                serde_json::json!({"notes": notes, "settings": {}}).to_string(),
            ),
        ])
    }

    /// Wie `note_json`, aber mit Legacy-`category`-Feld (Quell-Typ immer
    /// `manual`).
    fn legacy_note_json(
        id: &str,
        title: &str,
        body: &str,
        category: &str,
        created: &str,
        updated: &str,
    ) -> Value {
        serde_json::json!({
            "id": id,
            "title": title,
            "bodyJson": body,
            "category": category,
            "sourceKind": "manual",
            "createdAt": created,
            "updatedAt": updated,
        })
    }

    /// Legt einen Tag in der Datenbank an und liefert seine Kennung.
    fn insert_tag(db: &Db, name: &str) -> String {
        let conn = db.0.lock().unwrap();
        crate::tags::create_tag(&conn, name).unwrap().id
    }

    /// Ordnet einer Notiz einen Tag zu (direkt, ohne Command-Schicht).
    fn link_note_tag(db: &Db, note_id: &str, tag_id: &str) {
        let conn = db.0.lock().unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
            params![note_id, tag_id],
        )
        .unwrap();
    }

    /// Liefert die (Kennung, Name)-Paare aller Tags, sortiert nach Name.
    fn fetch_tags(db: &Db) -> Vec<(String, String)> {
        let conn = db.0.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, name FROM tags ORDER BY name").unwrap();
        stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }

    /// Liefert die Tag-Kennungen einer Notiz, sortiert.
    fn fetch_note_tags(db: &Db, note_id: &str) -> Vec<String> {
        let conn = db.0.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT nt.tag_id FROM note_tags nt JOIN tags t ON t.id = nt.tag_id
                 WHERE nt.note_id = ?1 ORDER BY t.name",
            )
            .unwrap();
        stmt.query_map(params![note_id], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }

    /// Liefert die Tag-Namen einer Notiz, sortiert nach Tag-Name.
    fn fetch_note_tag_names(db: &Db, note_id: &str) -> Vec<String> {
        let conn = db.0.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT t.name FROM note_tags nt JOIN tags t ON t.id = nt.tag_id
                 WHERE nt.note_id = ?1 ORDER BY t.name",
            )
            .unwrap();
        stmt.query_map(params![note_id], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }

    fn read_entry(bytes: &[u8], name: &str) -> String {
        let mut archive = ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
        let mut text = String::new();
        let mut file = archive.by_name(name).unwrap();
        file.read_to_string(&mut text).unwrap();
        text
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bnotes-test-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    // ----- Export ----------------------------------------------------------

    #[test]
    fn export_roundtrip_preserves_notes() {
        let db1 = test_db();
        let mut note = make_note(ID_A, "Eröffnung „Teil 1“", T2);
        note.source_kind = "paste".to_string();
        note.body_json = doc("Beispieltext mit Umlauten: äöüß").to_string();
        insert_local(&db1, &note);
        insert_local(&db1, &make_note(ID_B, "Zweite Notiz", T3));

        let dir = temp_dir("roundtrip");
        let path = dir.join("sicherung.bnotes");
        let count = {
            let conn = db1.0.lock().unwrap();
            backup_export_core(&conn, &path).unwrap()
        };
        assert_eq!(count, 2);

        let bytes = std::fs::read(&path).unwrap();
        // Das Archiv enthält genau manifest.json und data.json.
        let archive = ZipArchive::new(std::io::Cursor::new(bytes.clone())).unwrap();
        let mut names: Vec<String> = archive.file_names().map(String::from).collect();
        names.sort();
        assert_eq!(
            names,
            vec!["data.json".to_string(), "manifest.json".to_string()]
        );

        let manifest: Manifest = serde_json::from_str(&read_entry(&bytes, "manifest.json")).unwrap();
        assert_eq!(manifest.format, BACKUP_FORMAT);
        assert_eq!(manifest.schema_version, SCHEMA_VERSION);
        assert_eq!(
            manifest.app_version.as_deref(),
            Some(env!("CARGO_PKG_VERSION"))
        );
        assert!(DateTime::parse_from_rfc3339(manifest.exported_at.as_deref().unwrap()).is_ok());

        let data: Value = serde_json::from_str(&read_entry(&bytes, "data.json")).unwrap();
        let notes_out = data["notes"].as_array().unwrap();
        assert_eq!(notes_out.len(), 2);
        // bodyJson ist eine JSON-Zeichenkette (exakter Round-Trip).
        assert!(notes_out[0]["bodyJson"].is_string());
        // Neue Exporte tragen kein `category`-Feld mehr (Kategorien sind Tags).
        for note_out in notes_out {
            assert!(note_out.get("category").is_none());
        }
        // Einstellungen: alle Registry-Schlüssel mit Defaults aufgefüllt.
        let settings = data["settings"].as_object().unwrap();
        assert_eq!(settings.len(), 23);
        assert!(settings.get("defaultCategory").is_none());

        // Import in eine leere Datenbank: Notizen identisch.
        let db2 = test_db();
        let preview = {
            let conn = db2.0.lock().unwrap();
            backup_preview_core(&conn, &bytes).unwrap()
        };
        assert_eq!(preview.note_count, 2);
        assert_eq!(preview.new_count, 2);
        assert_eq!(preview.existing_count, 0);
        {
            let mut conn = db2.0.lock().unwrap();
            let staged = parse_backup(&bytes).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "replace").unwrap();
            assert_eq!(result.inserted, 2);
        }
        for id in [ID_A, ID_B] {
            assert_eq!(fetch_note(&db1, id), fetch_note(&db2, id), "Notiz {id}");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn export_excludes_bible_and_reading_state() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "Notiz", T1));
        {
            let conn = db.0.lock().unwrap();
            conn.execute("INSERT INTO bible_meta (key, value) VALUES ('quelle', 'test')", [])
                .unwrap();
            conn.execute(
                "INSERT INTO bible_verses (book, chapter, verse, text, text_fold)
                 VALUES (1, 1, 1, 'Testvers', 'testvers')",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO reading_state (id, book, chapter, verse, updated_at)
                 VALUES (1, 1, 1, 1, ?1)",
                params![T1],
            )
            .unwrap();
        }
        let dir = temp_dir("excludes");
        let path = dir.join("sicherung.bnotes");
        {
            let conn = db.0.lock().unwrap();
            backup_export_core(&conn, &path).unwrap();
        }
        let bytes = std::fs::read(&path).unwrap();
        let archive = ZipArchive::new(std::io::Cursor::new(bytes.clone())).unwrap();
        let mut names: Vec<String> = archive.file_names().map(String::from).collect();
        names.sort();
        assert_eq!(names, vec!["data.json".to_string(), "manifest.json".to_string()]);
        let data: Value = serde_json::from_str(&read_entry(&bytes, "data.json")).unwrap();
        let obj = data.as_object().unwrap();
        assert!(!obj.contains_key("bibleVerses"));
        assert!(!obj.contains_key("readingState"));
        assert!(!obj.contains_key("bibleMeta"));
        std::fs::remove_dir_all(&dir).ok();
    }

    // ----- Tags im Backup ---------------------------------------------------

    #[test]
    fn export_includes_tags_and_note_links() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "Notiz A", T2));
        insert_local(&db, &make_note(ID_B, "Notiz B", T3));
        let tag_studie = insert_tag(&db, "Studie");
        let tag_vortrag = insert_tag(&db, "Vortrag");
        link_note_tag(&db, ID_A, &tag_studie);
        link_note_tag(&db, ID_A, &tag_vortrag);

        let dir = temp_dir("tags-export");
        let path = dir.join("sicherung.bnotes");
        {
            let conn = db.0.lock().unwrap();
            backup_export_core(&conn, &path).unwrap();
        }
        let bytes = std::fs::read(&path).unwrap();
        let data: Value = serde_json::from_str(&read_entry(&bytes, "data.json")).unwrap();

        // Tag-Liste alphabetisch nach Name, mit Kennung und Name. Die drei
        // Seed-Kategorien der frischen Datenbank (v4) sind mit exportiert.
        let tags = data["tags"].as_array().unwrap();
        assert_eq!(tags.len(), 5);
        let studie = tags.iter().find(|t| t["name"] == serde_json::json!("Studie")).unwrap();
        assert_eq!(studie["id"], serde_json::json!(tag_studie));
        let vortrag = tags.iter().find(|t| t["name"] == serde_json::json!("Vortrag")).unwrap();
        assert_eq!(vortrag["id"], serde_json::json!(tag_vortrag));

        // Notiz A trägt beide Zuordnungen (nach Tag-Name sortiert),
        // Notiz B keine.
        let notes_out = data["notes"].as_array().unwrap();
        let note_a = notes_out
            .iter()
            .find(|n| n["id"] == serde_json::json!(ID_A))
            .unwrap();
        let note_b = notes_out
            .iter()
            .find(|n| n["id"] == serde_json::json!(ID_B))
            .unwrap();
        assert_eq!(
            note_a["tags"],
            serde_json::json!([tag_studie, tag_vortrag])
        );
        assert_eq!(note_b["tags"], serde_json::json!([]));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn backup_roundtrip_preserves_tags_and_links() {
        let db1 = test_db();
        insert_local(&db1, &make_note(ID_A, "Notiz A", T2));
        insert_local(&db1, &make_note(ID_B, "Notiz B", T3));
        let tag_studie = insert_tag(&db1, "Studie");
        let tag_vortrag = insert_tag(&db1, "Vortrag");
        link_note_tag(&db1, ID_A, &tag_studie);
        link_note_tag(&db1, ID_A, &tag_vortrag);

        let dir = temp_dir("tags-roundtrip");
        let path = dir.join("sicherung.bnotes");
        {
            let conn = db1.0.lock().unwrap();
            backup_export_core(&conn, &path).unwrap();
        }
        let bytes = std::fs::read(&path).unwrap();

        // Import in eine leere Datenbank (Ersetzen): Tags und Zuordnungen
        // bleiben erhalten.
        let db2 = test_db();
        {
            let mut conn = db2.0.lock().unwrap();
            let staged = parse_backup(&bytes).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "replace").unwrap();
            // 5 = drei Seed-Kategorien + Studie + Vortrag (alle aus dem
            // Backup; der Ersetzen-Import wirft vorher die lokalen Tags weg).
            assert_eq!(result.tags_restored, 5);
        }
        assert_eq!(fetch_tags(&db2), fetch_tags(&db1));
        assert_eq!(fetch_note_tags(&db2, ID_A), vec![tag_studie.clone(), tag_vortrag.clone()]);
        assert!(fetch_note_tags(&db2, ID_B).is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn merge_maps_tags_by_id_and_name() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "A alt", T1));
        insert_local(&db, &make_note(ID_B, "B nur lokal", T1));
        let local_studie = insert_tag(&db, "Studie");
        link_note_tag(&db, ID_A, &local_studie);
        link_note_tag(&db, ID_B, &local_studie);

        // Backup: „Vortrag“ ist neu; „studie“ hat eine andere Kennung,
        // faltet aber auf denselben Namen wie der lokale Tag „Studie“.
        let backup_vortrag = Uuid::new_v4().to_string();
        let backup_studie = Uuid::new_v4().to_string();
        let mut note_a_new = make_note(ID_A, "A aus Backup", T3);
        note_a_new.tags = vec![backup_vortrag.clone(), backup_studie.clone()];
        let mut note_c = make_note(ID_C, "C neu", T2);
        note_c.tags = vec![backup_studie.clone()];
        let backup = backup_bytes_with_tags(
            vec![
                serde_json::to_value(&note_a_new).unwrap(),
                serde_json::to_value(&note_c).unwrap(),
            ],
            serde_json::json!({}),
            serde_json::json!([
                {"id": backup_vortrag, "name": "Vortrag"},
                {"id": backup_studie, "name": "studie"},
            ]),
        );
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "merge").unwrap();
            assert_eq!(result.inserted, 1);
            assert_eq!(result.updated, 1);
            // Nur „Vortrag“ wird eingefügt; „studie“ mappt auf den lokalen Tag.
            assert_eq!(result.tags_restored, 1);
        }
        // Tag-Liste: die drei Seed-Kategorien + Studie (lokal, unverändert)
        // + Vortrag (neu aus Backup).
        let tags = fetch_tags(&db);
        assert_eq!(tags.len(), 5);
        assert!(tags.contains(&(local_studie.clone(), "Studie".to_string())));
        assert!(tags.contains(&(backup_vortrag.clone(), "Vortrag".to_string())));
        // Die Backup-Kennung von „studie“ wurde nicht eingefügt.
        assert!(!tags.iter().any(|(id, _)| *id == backup_studie));

        // A wurde aktualisiert und trägt die gemappten Zuordnungen
        // (sortiert nach Tag-Name: „Studie“, „Vortrag“).
        assert_eq!(
            fetch_note_tags(&db, ID_A),
            vec![local_studie.clone(), backup_vortrag.clone()]
        );
        // C wurde eingefügt und trägt den gemappten Tag.
        assert_eq!(fetch_note_tags(&db, ID_C), vec![local_studie.clone()]);
        // B (nur lokal, nicht im Backup) behält seine Zuordnung.
        assert_eq!(fetch_note_tags(&db, ID_B), vec![local_studie.clone()]);
    }

    #[test]
    fn replace_swaps_tags_completely() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "A lokal", T1));
        let local_tag = insert_tag(&db, "Studie");
        link_note_tag(&db, ID_A, &local_tag);

        let backup_tag = Uuid::new_v4().to_string();
        let mut note_c = make_note(ID_C, "C aus Backup", T2);
        note_c.tags = vec![backup_tag.clone()];
        let backup = backup_bytes_with_tags(
            vec![serde_json::to_value(&note_c).unwrap()],
            serde_json::json!({}),
            serde_json::json!([{"id": backup_tag, "name": "Neu"}]),
        );
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "replace").unwrap();
            assert_eq!(result.tags_restored, 1);
        }
        // Nur der Backup-Tag existiert; der lokale Tag ist weg.
        assert_eq!(fetch_tags(&db), vec![(backup_tag.clone(), "Neu".to_string())]);
        assert_eq!(fetch_note_tags(&db, ID_C), vec![backup_tag.clone()]);
        assert!(fetch_note_tags(&db, ID_A).is_empty());
    }

    #[test]
    fn old_backup_without_tags_leaves_tags_untouched() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "A alt", T1));
        let local_tag = insert_tag(&db, "Studie");
        link_note_tag(&db, ID_A, &local_tag);

        // Altes Backup ohne `tags`-Feld, aber mit neuerer Fassung von A.
        let backup = backup_bytes(
            vec![note_json(ID_A, "A aus Backup", &doc("A neu"), "manual", T1, T3)],
            serde_json::json!({}),
        );
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            assert!(staged.tags.is_none());
            let result = backup_import_commit_core(&mut conn, staged, "merge").unwrap();
            assert_eq!(result.updated, 1);
            assert_eq!(result.tags_restored, 0);
        }
        // Tag blieb erhalten und die lokale Zuordnung der aktualisierten
        // Notiz wurde nicht gelöscht. Dazu die drei Seed-Kategorien der
        // frischen Datenbank (alphabetisch nach Name sortiert).
        let tags = fetch_tags(&db);
        assert!(tags.contains(&(local_tag.clone(), "Studie".to_string())));
        let names: Vec<&str> = tags.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(names, ["Allgemein", "Arbeitsheft", "Kongress", "Studie"]);
        assert_eq!(fetch_note_tags(&db, ID_A), vec![local_tag.clone()]);

        // Ersetzen mit altem Backup: lokale Tags bleiben ebenfalls erhalten.
        let db2 = test_db();
        insert_local(&db2, &make_note(ID_B, "B lokal", T1));
        let tag2 = insert_tag(&db2, "Vortrag");
        link_note_tag(&db2, ID_B, &tag2);
        let backup2 = backup_bytes(
            vec![note_json(ID_C, "C neu", &doc("C"), "manual", T1, T2)],
            serde_json::json!({}),
        );
        {
            let mut conn = db2.0.lock().unwrap();
            let staged = parse_backup(&backup2).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "replace").unwrap();
            assert_eq!(result.tags_restored, 0);
        }
        // Auch im Ersetzen-Modus bleiben lokale Tags (ohne `tags`-Feld im
        // Backup) unberührt — plus die drei Seed-Kategorien.
        let tags2 = fetch_tags(&db2);
        assert!(tags2.contains(&(tag2, "Vortrag".to_string())));
        let names2: Vec<&str> = tags2.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(names2, ["Allgemein", "Arbeitsheft", "Kongress", "Vortrag"]);
    }

    #[test]
    fn rejects_invalid_tags() {
        let id_a = Uuid::new_v4().to_string();
        let id_b = Uuid::new_v4().to_string();
        // Doppelte Tag-Kennung.
        let bytes = backup_bytes_with_tags(
            vec![],
            serde_json::json!({}),
            serde_json::json!([
                {"id": id_a, "name": "Eins"},
                {"id": id_a, "name": "Zwei"},
            ]),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("doppelte Kennung"), "err: {err}");
        // Doppelter Tag-Name (Falt-Form: Umlaut/Großraum egal).
        let bytes = backup_bytes_with_tags(
            vec![],
            serde_json::json!({}),
            serde_json::json!([
                {"id": id_a, "name": "Studie"},
                {"id": id_b, "name": "STÜDIE"},
            ]),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("Kategorie-Name"), "err: {err}");
        // Leerer Tag-Name.
        let bytes = backup_bytes_with_tags(
            vec![],
            serde_json::json!({}),
            serde_json::json!([{"id": id_a, "name": "  "}]),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("Name"), "err: {err}");
        // Notiz verweist auf einen Tag, der nicht in der Liste steht.
        let mut note = make_note(ID_A, "T", T1);
        note.tags = vec![id_b.clone()];
        let bytes = backup_bytes_with_tags(
            vec![serde_json::to_value(&note).unwrap()],
            serde_json::json!({}),
            serde_json::json!([{"id": id_a, "name": "Vorhanden"}]),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("unbekannter Tag-Verweis"), "err: {err}");
        // Notizen ohne tags-Feld (altes Format) bleiben mit leerer Liste gültig.
        let bytes = backup_bytes(
            vec![note_json(ID_A, "T", &doc("x"), "manual", T1, T1)],
            serde_json::json!({}),
        );
        let staged = parse_backup(&bytes).unwrap();
        assert!(staged.notes[0].tags.is_empty());
    }

    // ----- Vorschau --------------------------------------------------------

    #[test]
    fn preview_counts_without_writing() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "A lokal", T1));
        insert_local(&db, &make_note(ID_B, "B lokal", T1));

        let backup = backup_bytes(
            vec![
                note_json(ID_A, "A neuer", &doc("A neu"), "manual", T1, T3),
                note_json(ID_B, "B gleich", &doc("B gleich"), "manual", T1, T1),
                note_json(ID_C, "C neu", &doc("C"), "manual", T1, T2),
            ],
            serde_json::json!({}),
        );
        let preview = {
            let conn = db.0.lock().unwrap();
            backup_preview_core(&conn, &backup).unwrap()
        };
        assert_eq!(preview.note_count, 3);
        assert_eq!(preview.new_count, 1);
        assert_eq!(preview.existing_count, 2);
        assert_eq!(preview.newer_count, 1);
        assert!(!preview.preview_id.is_empty());
        // Die Vorschau schreibt nichts.
        assert_eq!(note_count(&db), 2);
        let conn = db.0.lock().unwrap();
        let title: String = conn
            .query_row("SELECT title FROM notes WHERE id = ?1", params![ID_A], |r| r.get(0))
            .unwrap();
        assert_eq!(title, "A lokal");
    }

    #[test]
    fn preview_reports_manifest_info() {
        let db = test_db();
        let backup = build_zip(&[
            (
                "manifest.json",
                serde_json::json!({
                    "format": "bnotes",
                    "schemaVersion": 1,
                    "appVersion": "9.9.9",
                    "exportedAt": "2026-06-01T12:00:00Z",
                })
                .to_string(),
            ),
            (
                "data.json",
                serde_json::json!({"notes": [], "settings": {}}).to_string(),
            ),
        ]);
        let conn = db.0.lock().unwrap();
        let preview = backup_preview_core(&conn, &backup).unwrap();
        assert_eq!(preview.app_version, "9.9.9");
        assert_eq!(preview.exported_at.as_deref(), Some("2026-06-01T12:00:00Z"));
        assert_eq!(preview.note_count, 0);

        // Manifest ohne optionale Felder wird ebenfalls akzeptiert.
        let minimal = build_zip(&[
            (
                "manifest.json",
                serde_json::json!({"format": "bnotes", "schemaVersion": 1}).to_string(),
            ),
            (
                "data.json",
                serde_json::json!({"notes": [], "settings": {}}).to_string(),
            ),
        ]);
        let preview = backup_preview_core(&conn, &minimal).unwrap();
        assert_eq!(preview.app_version, "unbekannt");
        assert!(preview.exported_at.is_none());
    }

    // ----- Ablehnungen -----------------------------------------------------

    #[test]
    fn rejects_invalid_archives() {
        // Leere Datei.
        assert!(parse_backup(&[]).is_err());
        // Kein ZIP.
        assert!(parse_backup(b"keine zip-datei").is_err());
        // ZIP ohne manifest.json.
        let bytes = build_zip(&[("data.json", "{}".to_string())]);
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("manifest.json"), "err: {err}");
        // ZIP ohne data.json.
        let bytes = build_zip(&[("manifest.json", manifest_json("bnotes", 1))]);
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("data.json"), "err: {err}");
        // Falsches Format.
        let bytes = build_zip(&[
            ("manifest.json", manifest_json("andere-app", 1)),
            ("data.json", serde_json::json!({"notes": [], "settings": {}}).to_string()),
        ]);
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains(".bnotes-Backup"), "err: {err}");
        // Neuere Schema-Version: App muss zuerst aktualisiert werden.
        let bytes = build_zip(&[
            ("manifest.json", manifest_json("bnotes", SCHEMA_VERSION + 1)),
            ("data.json", serde_json::json!({"notes": [], "settings": {}}).to_string()),
        ]);
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("aktualisieren"), "err: {err}");
    }

    #[test]
    fn rejects_invalid_notes() {
        // Ungültige Kennung.
        let bytes = backup_bytes(
            vec![note_json("kein-uuid", "T", &doc("x"), "manual", T1, T1)],
            serde_json::json!({}),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("Kennung"), "err: {err}");
        // Unbekannter Quellen-Typ.
        let bytes = backup_bytes(
            vec![note_json(ID_A, "T", &doc("x"), "irc", T1, T1)],
            serde_json::json!({}),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("Quellen"), "err: {err}");
        // bodyJson ist kein JSON.
        let bytes = backup_bytes(
            vec![note_json(ID_A, "T", "{kein json", "manual", T1, T1)],
            serde_json::json!({}),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("bodyJson"), "err: {err}");
        // Leerer Titel.
        let bytes = backup_bytes(
            vec![note_json(ID_A, "   ", &doc("x"), "manual", T1, T1)],
            serde_json::json!({}),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("Titel"), "err: {err}");
        // Ungültiger Zeitstempel.
        let bytes = backup_bytes(
            vec![note_json(ID_A, "T", &doc("x"), "manual", "gestern", T1)],
            serde_json::json!({}),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("createdAt"), "err: {err}");
        // Doppelte Kennungen.
        let bytes = backup_bytes(
            vec![
                note_json(ID_A, "Eins", &doc("1"), "manual", T1, T1),
                note_json(ID_A, "Zwei", &doc("2"), "manual", T1, T1),
            ],
            serde_json::json!({}),
        );
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("doppelte Kennung"), "err: {err}");
        // settings ist kein Objekt.
        let bytes = build_zip(&[
            ("manifest.json", manifest_json("bnotes", 1)),
            (
                "data.json",
                serde_json::json!({"notes": [], "settings": "kaputt"}).to_string(),
            ),
        ]);
        let err = parse_backup(&bytes).unwrap_err().to_string();
        assert!(err.contains("Einstellungen"), "err: {err}");
    }

    // ----- Zusammenführen ----------------------------------------------------

    #[test]
    fn merge_updates_newer_inserts_new_keeps_local() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "A alt", T1));
        insert_local(&db, &make_note(ID_B, "B nur lokal", T1));

        let backup = backup_bytes(
            vec![
                note_json(
                    ID_A,
                    "A aus Backup",
                    &doc("A neuer Inhalt"),
                    "manual",
                    T1,
                    T3,
                ),
                note_json(ID_C, "C neu", &doc("C"), "paste", T1, T2),
            ],
            serde_json::json!({"themeMode": "dark"}),
        );
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "merge").unwrap();
            assert_eq!(result.inserted, 1);
            assert_eq!(result.updated, 1);
            assert_eq!(result.settings_restored, 0);
        }
        assert_eq!(note_count(&db), 3);
        // A wurde aus dem Backup aktualisiert.
        let (title, body_json, _, _, updated) = fetch_note(&db, ID_A);
        assert_eq!(title, "A aus Backup");
        assert_eq!(updated, T3);
        assert_eq!(body_json, doc("A neuer Inhalt"));
        // B (nur lokal) bleibt unverändert.
        let (title, _, _, _, _) = fetch_note(&db, ID_B);
        assert_eq!(title, "B nur lokal");
        // C wurde eingefügt.
        let (title, _, source_kind, _, _) = fetch_note(&db, ID_C);
        assert_eq!(title, "C neu");
        assert_eq!(source_kind, "paste");
        // Zusammenführen lässt die Einstellungen unberührt.
        let conn = db.0.lock().unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM settings", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    // ----- Ersetzen -----------------------------------------------------------

    #[test]
    fn replace_restores_notes_and_settings_keeps_bible() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "A lokal", T1));
        insert_local(&db, &make_note(ID_B, "B lokal", T1));
        {
            let conn = db.0.lock().unwrap();
            conn.execute(
                "INSERT INTO settings (key, value) VALUES ('fontSize', '14')",
                [],
            )
            .unwrap();
            conn.execute("INSERT INTO bible_meta (key, value) VALUES ('quelle', 'test')", [])
                .unwrap();
            conn.execute(
                "INSERT INTO bible_verses (book, chapter, verse, text, text_fold)
                 VALUES (1, 1, 1, 'Testvers', 'testvers')",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO reading_state (id, book, chapter, verse, updated_at)
                 VALUES (1, 2, 3, 4, ?1)",
                params![T1],
            )
            .unwrap();
        }

        let backup = backup_bytes(
            vec![
                note_json(ID_C, "C aus Backup", &doc("C"), "manual", T1, T2),
                note_json(ID_D, "D aus Backup", &doc("D"), "manual", T1, T2),
            ],
            serde_json::json!({
                "defaultCategory": "Kongress",
                "fontSize": 18,
                "themeMode": "defekt",
                "unbekannterSchluessel": "x",
            }),
        );
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "replace").unwrap();
            assert_eq!(result.inserted, 2);
            assert_eq!(result.updated, 0);
            // Nur der gültige bekannte Schlüssel wird übernommen
            // (defaultCategory ist seit der Kategorie-Vereinigung tot).
            assert_eq!(result.settings_restored, 1);
        }
        assert_eq!(note_count(&db), 2);
        let (title, _, _, _, _) = fetch_note(&db, ID_C);
        assert_eq!(title, "C aus Backup");
        let conn = db.0.lock().unwrap();
        let gone: Option<i64> = conn
            .query_row("SELECT 1 FROM notes WHERE id = ?1", params![ID_A], |r| r.get(0))
            .optional()
            .unwrap();
        assert!(gone.is_none());
        // Einstellungen wiederhergestellt; ungültige/unbekannte Werte und
        // der alte Kategorie-Schlüssel werden übersprungen.
        let value: String = conn
            .query_row("SELECT value FROM settings WHERE key = 'fontSize'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(value, "18");
        let theme: Option<i64> = conn
            .query_row("SELECT 1 FROM settings WHERE key = 'themeMode'", [], |r| r.get(0))
            .optional()
            .unwrap();
        assert!(theme.is_none());
        let dead: Option<i64> = conn
            .query_row("SELECT 1 FROM settings WHERE key = 'defaultCategory'", [], |r| {
                r.get(0)
            })
            .optional()
            .unwrap();
        assert!(dead.is_none());
        let unknown: Option<i64> = conn
            .query_row("SELECT 1 FROM settings WHERE key = 'unbekannterSchluessel'", [], |r| {
                r.get(0)
            })
            .optional()
            .unwrap();
        assert!(unknown.is_none());
        // Bibel-Datenbank und Lesestatus bleiben erhalten.
        let verses: i64 = conn
            .query_row("SELECT COUNT(*) FROM bible_verses", [], |r| r.get(0))
            .unwrap();
        assert_eq!(verses, 1);
        let (book, chapter): (i64, i64) = conn
            .query_row(
                "SELECT book, chapter FROM reading_state WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((book, chapter), (2, 3));
    }

    // ----- Legacy-Kategorien (v1-Backups) -----------------------------------

    #[test]
    fn legacy_category_becomes_tag_on_merge() {
        let db = test_db();
        // "kongress" (klein) findet das vorhandene Seed-Tag „Kongress";
        // „Briefe" gibt es nicht und wird neu angelegt. Das Backup trägt
        // Schema-Version 1 (altes Format) und wird trotzdem angenommen.
        let backup = legacy_backup_bytes(vec![
            legacy_note_json(ID_A, "A alt", &doc("A"), "kongress", T1, T1),
            legacy_note_json(ID_C, "C neu", &doc("C"), "Briefe", T1, T2),
        ]);
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "merge").unwrap();
            assert_eq!(result.inserted, 2);
            // Nur „Briefe" ist neu; „Kongress" wurde wiederverwendet.
            assert_eq!(result.tags_restored, 1);
        }
        // Kein Dubletten-Tag: die drei Seeds plus „Briefe".
        let names: Vec<String> = fetch_tags(&db).into_iter().map(|(_, n)| n).collect();
        assert_eq!(
            names,
            vec!["Allgemein", "Arbeitsheft", "Briefe", "Kongress"]
        );
        assert_eq!(fetch_note_tag_names(&db, ID_A), vec!["Kongress"]);
        assert_eq!(fetch_note_tag_names(&db, ID_C), vec!["Briefe"]);
    }

    #[test]
    fn legacy_category_becomes_tag_on_replace() {
        let db = test_db();
        insert_local(&db, &make_note(ID_B, "B lokal", T1));
        let backup = legacy_backup_bytes(vec![
            legacy_note_json(ID_C, "C aus Backup", &doc("C"), "Kongress", T1, T2),
            legacy_note_json(ID_D, "D aus Backup", &doc("D"), "Briefe", T1, T2),
        ]);
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "replace").unwrap();
            assert_eq!(result.inserted, 2);
            assert_eq!(result.tags_restored, 1); // nur „Briefe" neu
        }
        // Lokale Notiz B ist ersetzt; die lokalen Tag-Definitionen bleiben
        // (Backup ohne Tag-Liste), die Kategorien sind als Tags zugeordnet.
        assert_eq!(note_count(&db), 2);
        let names: Vec<String> = fetch_tags(&db).into_iter().map(|(_, n)| n).collect();
        assert_eq!(
            names,
            vec!["Allgemein", "Arbeitsheft", "Briefe", "Kongress"]
        );
        assert_eq!(fetch_note_tag_names(&db, ID_C), vec!["Kongress"]);
        assert_eq!(fetch_note_tag_names(&db, ID_D), vec!["Briefe"]);
    }

    #[test]
    fn legacy_category_is_assigned_in_addition_to_tags() {
        let db = test_db();
        // Lokale, ältere Fassung → das Backup aktualisiert die Notiz und
        // bringt Tag-Liste UND Legacy-Kategorie mit: die Kategorie kommt
        // zusätzlich zu den Tags aus dem Backup.
        insert_local(&db, &make_note(ID_A, "A lokal", T1));
        const TAG_STUDIE: &str = "77777777-7777-4777-8777-777777777777";
        let note = serde_json::json!({
            "id": ID_A,
            "title": "A aus Backup",
            "bodyJson": doc("A neu"),
            "category": "Kongress",
            "sourceKind": "manual",
            "createdAt": T1,
            "updatedAt": T3,
            "tags": [TAG_STUDIE],
        });
        let bytes = backup_bytes_with_tags(
            vec![note],
            serde_json::json!({}),
            serde_json::json!([{"id": TAG_STUDIE, "name": "Studie"}]),
        );
        {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&bytes).unwrap();
            let result = backup_import_commit_core(&mut conn, staged, "merge").unwrap();
            assert_eq!(result.updated, 1);
            assert_eq!(result.tags_restored, 1); // „Studie" neu, „Kongress" vorhanden
        }
        assert_eq!(fetch_note_tag_names(&db, ID_A), vec!["Kongress", "Studie"]);
    }

    #[test]
    fn legacy_category_over_length_limit_rolls_back() {
        let db = test_db();
        let long = "x".repeat(41);
        let backup = legacy_backup_bytes(vec![legacy_note_json(
            ID_A, "A", &doc("A"), &long, T1, T2,
        )]);
        let err = {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            backup_import_commit_core(&mut conn, staged, "merge").unwrap_err()
        };
        assert!(err.to_string().contains("Kategorie-Name"), "err: {err}");
        // Rollback: die Notiz wurde nicht eingefügt.
        assert_eq!(note_count(&db), 0);
    }

    // ----- Rollback und Modus --------------------------------------------------

    #[test]
    fn commit_rolls_back_on_invalid_title_merge() {
        let db = test_db();
        insert_local(&db, &make_note(ID_B, "B bleibt", T1));
        let long_title = "x".repeat(201);
        let backup = backup_bytes(
            vec![
                note_json(ID_A, "A würde passen", &doc("A"), "manual", T1, T2),
                note_json(ID_C, &long_title, &doc("C"), "manual", T1, T2),
            ],
            serde_json::json!({}),
        );
        let result = {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            backup_import_commit_core(&mut conn, staged, "merge")
        };
        assert!(result.is_err());
        // Nichts geschrieben: nur die ursprüngliche Notiz existiert.
        assert_eq!(note_count(&db), 1);
        let conn = db.0.lock().unwrap();
        let gone: Option<i64> = conn
            .query_row("SELECT 1 FROM notes WHERE id = ?1", params![ID_A], |r| r.get(0))
            .optional()
            .unwrap();
        assert!(gone.is_none());
    }

    #[test]
    fn commit_rolls_back_on_invalid_title_replace() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "A bleibt", T1));
        let long_title = "x".repeat(201);
        let backup = backup_bytes(
            vec![note_json(ID_C, &long_title, &doc("C"), "manual", T1, T2)],
            serde_json::json!({}),
        );
        let result = {
            let mut conn = db.0.lock().unwrap();
            let staged = parse_backup(&backup).unwrap();
            backup_import_commit_core(&mut conn, staged, "replace")
        };
        assert!(result.is_err());
        assert_eq!(note_count(&db), 1);
        let (title, _, _, _, _) = fetch_note(&db, ID_A);
        assert_eq!(title, "A bleibt");
    }

    #[test]
    fn commit_rejects_unknown_mode() {
        let db = test_db();
        let backup = backup_bytes(vec![], serde_json::json!({}));
        let mut conn = db.0.lock().unwrap();
        let staged = parse_backup(&backup).unwrap();
        let result = backup_import_commit_core(&mut conn, staged, "loschen");
        assert!(result.is_err());
    }

    // ----- Markdown-Konvertierung ----------------------------------------------

    #[test]
    fn markdown_converts_all_block_types() {
        let doc_json = serde_json::json!({
            "type": "doc",
            "content": [
                {"type": "heading", "attrs": {"level": 2}, "content": [
                    {"type": "text", "text": "Überschrift"}
                ]},
                {"type": "paragraph", "content": [
                    {"type": "text", "text": "normal "},
                    {"type": "text", "text": "wichtig", "marks": [{"type": "strong"}]},
                    {"type": "text", "text": " "},
                    {"type": "text", "text": "kursiv", "marks": [{"type": "em"}]},
                    {"type": "text", "text": " "},
                    {"type": "text", "text": "unterstrichen", "marks": [{"type": "underline"}]},
                    {"type": "text", "text": " "},
                    {"type": "text", "text": "Link", "marks": [
                        {"type": "link", "attrs": {"href": "https://example.org"}}
                    ]}
                ]},
                {"type": "bullet_list", "content": [
                    {"type": "list_item", "content": [
                        {"type": "paragraph", "content": [{"type": "text", "text": "eins"}]}
                    ]},
                    {"type": "list_item", "content": [
                        {"type": "paragraph", "content": [{"type": "text", "text": "zwei"}]},
                        {"type": "bullet_list", "content": [
                            {"type": "list_item", "content": [
                                {"type": "paragraph", "content": [
                                    {"type": "text", "text": "verschachtelt"}
                                ]}
                            ]}
                        ]}
                    ]}
                ]},
                {"type": "ordered_list", "content": [
                    {"type": "list_item", "content": [
                        {"type": "paragraph", "content": [{"type": "text", "text": "erste"}]}
                    ]},
                    {"type": "list_item", "content": [
                        {"type": "paragraph", "content": [{"type": "text", "text": "zweite"}]}
                    ]}
                ]},
                {"type": "bibleQuote", "attrs": {"reference": "Psalm 23:1", "translation": "NWT"},
                 "content": [
                    {"type": "paragraph", "content": [
                        {"type": "text", "text": "Jehova ist mein Hirte."}
                    ]}
                ]},
                {"type": "blockquote", "content": [
                    {"type": "paragraph", "content": [{"type": "text", "text": "Zitat ohne Quelle"}]}
                ]},
                {"type": "horizontal_rule"}
            ]
        });
        let md = doc_to_markdown(&doc_json);
        assert!(md.starts_with("## Überschrift\n\n"), "md: {md}");
        assert!(
            md.contains("normal **wichtig** *kursiv* unterstrichen [Link](https://example.org)"),
            "md: {md}"
        );
        assert!(md.contains("- eins\n- zwei\n  - verschachtelt"), "md: {md}");
        assert!(md.contains("1. erste\n2. zweite"), "md: {md}");
        assert!(
            md.contains("> *Psalm 23:1 · NWT*\n>\n> Jehova ist mein Hirte."),
            "md: {md}"
        );
        assert!(md.contains("> Zitat ohne Quelle"), "md: {md}");
        assert!(md.ends_with("---\n"), "md: {md}");
    }

    #[test]
    fn markdown_escapes_special_characters() {
        let doc_json = serde_json::json!({
            "type": "doc",
            "content": [
                {"type": "paragraph", "content": [
                    {"type": "text", "text": r"a*b_c[d]e<f>g\h`i`"}
                ]}
            ]
        });
        let md = doc_to_markdown(&doc_json);
        assert!(md.contains(r"a\*b\_c\[d\]e\<f\>g\\h\`i\`"), "md: {md}");
    }

    #[test]
    fn markdown_empty_doc_has_no_body() {
        let doc_json = serde_json::json!({"type": "doc", "content": []});
        assert_eq!(doc_to_markdown(&doc_json), "");
    }

    #[test]
    fn markdown_filename_sanitization() {
        assert_eq!(
            sanitize_filename_base("a/b\\c:d*e?f\"g<h>i|j"),
            "a-b-c-d-e-f-g-h-i-j"
        );
        assert_eq!(sanitize_filename_base("  Titel  "), "Titel");
        assert_eq!(sanitize_filename_base("Ende..."), "Ende");
        assert_eq!(sanitize_filename_base(""), "notiz");
        assert_eq!(sanitize_filename_base("..."), "notiz");
        assert_eq!(
            sanitize_filename_base("Gemeinnötig – Kongress"),
            "Gemeinnötig – Kongress"
        );
        assert_eq!(sanitize_filename_base(&format!("x{}", '\u{1}')), "x-");
        let long = "y".repeat(80);
        assert_eq!(sanitize_filename_base(&long).chars().count(), 60);
    }

    #[test]
    fn unique_filename_appends_suffix_on_collision() {
        let dir = temp_dir("collision");
        std::fs::write(dir.join("Titel.md"), "alt").unwrap();
        let mut used = HashSet::new();
        assert_eq!(unique_filename("Titel", &dir, &mut used), "Titel-2.md");
        assert_eq!(unique_filename("Titel", &dir, &mut used), "Titel-3.md");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn frontmatter_escapes_quotes_in_title() {
        let fm = front_matter(
            "Sag \"Hallo\"",
            &["Allgemein".to_string(), "Stadt \"Heil\"".to_string()],
            T1,
        );
        assert!(
            fm.contains("title: \"Sag \\\"Hallo\\\"\""),
            "fm: {fm}"
        );
        // Tag-Namen werden ebenfalls gequotet und maskiert.
        assert!(
            fm.contains("tags: [\"Allgemein\", \"Stadt \\\"Heil\\\"\"]"),
            "fm: {fm}"
        );
        // Leere Tag-Liste: `tags` ist trotzdem immer vorhanden.
        let fm_empty = front_matter("Ohne Tags", &[], T1);
        assert!(fm_empty.contains("tags: []\n"), "fm: {fm_empty}");
    }

    // ----- Markdown-Export ------------------------------------------------------

    #[test]
    fn markdown_export_writes_utf8_files_with_frontmatter() {
        let db = test_db();
        let mut note = make_note(ID_A, "Gemeinnötig „Teil 1“", T2);
        note.body_json = doc("Erster Absatz mit äöü.").to_string();
        insert_local(&db, &note);
        // Gleicher Titel → Kollision, Suffix -2.
        insert_local(&db, &make_note(ID_B, "Gemeinnötig „Teil 1“", T3));
        // Beide Notizen bekommen denselben Tag → identische Frontmatter.
        let tag_studie = insert_tag(&db, "Studie");
        link_note_tag(&db, ID_A, &tag_studie);
        link_note_tag(&db, ID_B, &tag_studie);

        let dir = temp_dir("md-export");
        let count = {
            let conn = db.0.lock().unwrap();
            markdown_export_core(&conn, &dir, None).unwrap()
        };
        assert_eq!(count, 2);
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        assert_eq!(names.len(), 2);
        let first = std::fs::read_to_string(dir.join(&names[0])).unwrap();
        let second = std::fs::read_to_string(dir.join(&names[1])).unwrap();
        // Frontmatter in beiden Dateien (Reihenfolge der Notizen ist stabil
        // nach Titel, hier identisch — beide tragen denselben Titel).
        for content in [&first, &second] {
            assert!(
                content.starts_with("---\ntitle: \"Gemeinnötig „Teil 1“\"\ntags: [\"Studie\"]\nupdated: "),
                "content: {content}"
            );
            assert!(content.contains("\n---\n\n"), "content: {content}");
        }
        // bodies: eine Datei trägt A, die andere B.
        let both = format!("{first}{second}");
        assert!(both.contains("Erster Absatz mit äöü."), "both: {both}");
        assert!(both.contains("Inhalt von Gemeinnötig „Teil 1“"), "both: {both}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn markdown_export_single_note() {
        let db = test_db();
        insert_local(&db, &make_note(ID_A, "Eine", T2));
        insert_local(&db, &make_note(ID_B, "Zwei", T3));
        let dir = temp_dir("md-single");
        let count = {
            let conn = db.0.lock().unwrap();
            markdown_export_core(&conn, &dir, Some(ID_B)).unwrap()
        };
        assert_eq!(count, 1);
        assert!(dir.join("Zwei.md").exists());
        assert!(!dir.join("Eine.md").exists());
        // Unbekannte Kennung → Fehler.
        let conn = db.0.lock().unwrap();
        let err = markdown_export_core(
            &conn,
            &dir,
            Some("99999999-9999-4999-8999-999999999999"),
        )
        .unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)), "err: {err}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn markdown_export_requires_existing_directory() {
        let db = test_db();
        let dir = std::env::temp_dir().join(format!("bnotes-test-fehlt-{}", Uuid::new_v4()));
        let conn = db.0.lock().unwrap();
        let err = markdown_export_core(&conn, &dir, None).unwrap_err();
        assert!(err.to_string().contains("Zielverzeichnis"), "err: {err}");
    }
}
