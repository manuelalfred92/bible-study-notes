//! Import eigener EPUB-Dateien (Task-Gruppe 10, OpenSpec content-import).
//!
//! Zwei Importarten, beide komplett lokal und in zwei Phasen (Vorschau →
//! Bestätigung → Commit):
//!
//! - **NWT**: baut die lokale Bibel-Datenbank. Die Vorschau prüft die
//!   Struktur (66 Bücher und 1.189 Kapitel als harte Anforderungen; die
//!   Vers-Zahl wird aus der Datei abgeleitet und nur auf Plausibilität
//!   geprüft — keine feste Gesamtsumme) und legt die Verse zeitlich
//!   begrenzt zwischen ab. Der Commit ersetzt vorhandene Verse in einer
//!   einzigen Transaktion (Rollback bei Fehlern).
//! - **MWB (Arbeitsheft)**: erkennt wöchentliche Abschnitte in den
//!   Spine-Dokumenten (Bilder, CSS und `-extracted.xhtml`-Seiten werden
//!   ignoriert); der Commit legt pro ausgewählter Woche eine bearbeitbare
//!   Notiz mit dem Tag „Arbeitsheft" (`source_kind: workbook`) an. Das Tag
//!   wird bei Bedarf neu angelegt (Get-or-Create), auch wenn die Nutzerin
//!   es zuvor gelöscht hat.
//! - **Generisch (beliebige eigene EPUBs)**: jedes inhaltliche
//!   Spine-Dokument wird zu einer bearbeitbaren Notiz (Formatierung über
//!   `document_body_json` erhalten); Navigations-, Deckblatt- und
//!   `-extracted`-Dokumente entfallen. Der Commit trägt die vom Nutzer
//!   gewählten Tags auf (leer = ohne Tags).
//!
//! Original-Dateien werden nie kopiert; gelesen wird ausschließlich, was die
//! Nutzerin/der Nutzer selbst über den Datewähler bereitstellt.

use std::collections::{BTreeMap, HashSet};
use std::io::{Cursor, Read};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use roxmltree::Document;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zip::ZipArchive;

use crate::books;
use crate::db::Db;
use crate::notes::{
    create_note_in_tx, extract_body_text, fold_text as fold, now_rfc3339, NoteCreateInput,
};
use crate::tags::get_or_create_tag;
use crate::AppError;

/// Voller Text eines Elementbaums (für Titel und Überschriften).
///
/// Achtung roxmltree: `descendants()` enthält den Knoten selbst, und `text()`
/// auf einem Element liefert nur den Text seines ersten Text-Kind-Knotens.
/// Deshalb nur Text-Knoten sammeln (und den eigenen Element-Knoten verwerfen).
fn element_text(node: roxmltree::Node) -> String {
    node.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect::<String>()
}

/// Harte Struktur-Anforderungen der NWT (Spec: content-import).
const REQUIRED_BOOKS: usize = 66;
const REQUIRED_CHAPTERS: usize = 1189;
/// Plausibilität: Verse pro Kapitel (realer Höchstwert: Psalm 119 mit 176).
const MAX_VERSES_PER_CHAPTER: u32 = 300;
/// Vorbereitete Importe verfallen nach dieser Zeit (Task 10.2 „cancel/expiry").
const STAGE_TTL: Duration = Duration::from_secs(30 * 60);

fn invalid(msg: String) -> AppError {
    AppError::InvalidInput(msg)
}

// ---------------------------------------------------------------------------
// EPUB-Container, OPF und Spine
// ---------------------------------------------------------------------------

struct ManifestItem {
    href: String,
    media_type: String,
    /// EPUB3-`properties`-Attribute (z. B. „nav", „cover"); leer, wenn
    /// keine Angaben gemacht wurden. Der generische Import nutzt es, um
    /// Navigations- und Deckblatt-Dokumente zu überspringen.
    properties: String,
}

struct Opf {
    /// Manifest-Einträge nach id (Spine verweist nur auf IDs).
    manifest: BTreeMap<String, ManifestItem>,
    /// idref-Liste des Spine in Lesereihenfolge.
    spine_hrefs: Vec<String>,
    title: Option<String>,
    language: Option<String>,
    date: Option<String>,
}

/// Ein Spine-Dokument: Archivpfad, Media-Typ und vollständiger Text.
struct SpineDoc {
    path: String,
    media_type: String,
    text: String,
    /// EPUB3-`properties` des Manifest-Eintrags (leer, wenn keine).
    properties: String,
}

struct EpubStructure {
    spine: Vec<SpineDoc>,
    title: Option<String>,
    language: Option<String>,
    date: Option<String>,
}

fn read_entry_text(zip: &mut ZipArchive<Cursor<&[u8]>>, path: &str) -> Result<String, AppError> {
    let mut file = zip
        .by_name(path)
        .map_err(|_| invalid(format!("Datei fehlt im EPUB: {path}")))?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)
        .map_err(|e| invalid(format!("Datei {path} ist nicht lesbar: {e}")))?;
    Ok(buf)
}

/// Lösen eines (relativen) Manifest-href gegen das OPF-Verzeichnis auf.
fn resolve_href(base_dir: &str, href: &str) -> String {
    let href = href.trim_start_matches('/');
    if base_dir.is_empty() {
        return href.to_string();
    }
    let mut parts: Vec<&str> = base_dir.trim_end_matches('/').split('/').collect();
    for seg in href.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn parse_opf(text: &str) -> Result<Opf, AppError> {
    let doc = Document::parse(text)
        .map_err(|e| invalid(format!("Die OPF-Datei ist kein gültiges XML: {e}")))?;
    let mut manifest = BTreeMap::new();
    let mut spine_hrefs = Vec::new();
    let mut title = None;
    let mut language = None;
    let mut date = None;
    for node in doc.descendants() {
        if !node.is_element() {
            continue;
        }
        match node.tag_name().name() {
            "item" => {
                let id = node.attribute("id").unwrap_or("");
                let href = node.attribute("href");
                let media = node.attribute("media-type").unwrap_or("");
                if !id.is_empty() {
                    if let Some(href) = href {
                        manifest.insert(
                            id.to_string(),
                            ManifestItem {
                                href: href.to_string(),
                                media_type: media.to_string(),
                                properties: node
                                    .attribute("properties")
                                    .unwrap_or("")
                                    .to_string(),
                            },
                        );
                    }
                }
            }
            "itemref" => {
                if let Some(idref) = node.attribute("idref") {
                    spine_hrefs.push(idref.to_string());
                }
            }
            "title" => {
                if title.is_none() {
                    let t = element_text(node);
                    let t = t.trim().to_string();
                    if !t.is_empty() {
                        title = Some(t);
                    }
                }
            }
            "language" => {
                if language.is_none() {
                    let t = element_text(node);
                    let t = t.trim().to_string();
                    if !t.is_empty() {
                        language = Some(t);
                    }
                }
            }
            "date" => {
                if date.is_none() {
                    let t = element_text(node);
                    let t = t.trim().to_string();
                    if !t.is_empty() {
                        date = Some(t);
                    }
                }
            }
            _ => {}
        }
    }
    if spine_hrefs.is_empty() {
        return Err(invalid("Der EPUB enthält keinen Lesereihenfolge-Eintrag (Spine).".into()));
    }
    Ok(Opf {
        manifest,
        spine_hrefs,
        title,
        language,
        date,
    })
}

/// Container.xml → rootfile → OPF → Spine-Dokumente aus dem Archiv lesen.
fn epub_structure(bytes: &[u8]) -> Result<EpubStructure, AppError> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| invalid(format!("EPUB konnte nicht geöffnet werden: {e}")))?;
    let container_text = read_entry_text(&mut zip, "META-INF/container.xml")?;
    let container = Document::parse(&container_text)
        .map_err(|e| invalid(format!("container.xml ist ungültig: {e}")))?;
    let rootfile = container
        .descendants()
        .find(|n| {
            n.is_element() && n.tag_name().name() == "rootfile" && n.attribute("full-path").is_some()
        })
        .ok_or_else(|| invalid("container.xml enthält keinen rootfile-Eintrag.".to_string()))?;
    let opf_path = rootfile.attribute("full-path").unwrap().to_string();
    let opf_text = read_entry_text(&mut zip, &opf_path)?;
    let opf = parse_opf(&opf_text)?;
    let opf_dir = match opf_path.rfind('/') {
        Some(i) => &opf_path[..=i],
        None => "",
    };
    let mut spine = Vec::new();
    for idref in &opf.spine_hrefs {
        let item = opf
            .manifest
            .get(idref)
            .ok_or_else(|| invalid(format!("Spine-Verweis {idref} fehlt im Manifest.")))?;
        let path = resolve_href(opf_dir, &item.href);
        let text = read_entry_text(&mut zip, &path)?;
        spine.push(SpineDoc {
            path,
            media_type: item.media_type.clone(),
            text,
            properties: item.properties.clone(),
        });
    }
    Ok(EpubStructure {
        spine,
        title: opf.title,
        language: opf.language,
        date: opf.date,
    })
}

fn file_stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name).to_string()
}

// ---------------------------------------------------------------------------
// Text-Sammlung aus XHTML (Vers-Parser, Fußnoten-/Navigations-/Seitenzahlen-
// Bereinigung, mehrteilige Verse)
// ---------------------------------------------------------------------------

/// Elemente, die nie zu Notiz- oder Vers-Text gehören (Fußnoten-Marker,
/// Navigation, Bilder, Style/Script, Kopfdaten).
const SKIP_TAGS: [&str; 9] = [
    "sup", "nav", "img", "style", "script", "head", "link", "meta", "audio",
];

/// Blockelemente: erzeugen Absatzgrenzen (Luft im Vers-Text) und werden auf
/// „Seitenzahl-Absatz" geprüft.
const BLOCK_TAGS: [&str; 13] = [
    "p",
    "div",
    "li",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "td",
    "section",
    "article",
];

/// wahr, wenn das Element übersprungen werden soll (Fußnote, Navigation,
/// Seitenzahl-Marker, Bilder, Style/Script …).
fn is_skipped(node: roxmltree::Node) -> bool {
    if !node.is_element() {
        return false;
    }
    let name = node.tag_name().name();
    if SKIP_TAGS.contains(&name) {
        return true;
    }
    if let Some(t) = node.attribute("epub:type") {
        if matches!(t, "footnote" | "noteref" | "reftext" | "pagination") {
            return true;
        }
    }
    for attr in ["class", "id", "role"] {
        if let Some(v) = node.attribute(attr) {
            for token in v.split_whitespace() {
                let t = token.to_ascii_lowercase();
                if t.contains("footnote")
                    || t.contains("fussnote")
                    || t.contains("pagenum")
                    || t == "page-number"
                    || t.contains("pagebreak")
                    || t == "nav"
                    || t == "navigation"
                    || t == "toc"
                {
                    return true;
                }
            }
        }
    }
    false
}

/// `chapterN_verseM`-Anker deuten (Groß-/Kleinschreibung egal, optionale
/// Trenner): „chapter12_verse34", „Chapter1_Verse2", „chapter1verse5".
fn parse_chapter_verse_anchor(value: &str) -> Option<(u32, u32)> {
    let lower = value.trim().to_ascii_lowercase();
    let ci = lower.find("chapter")?;
    let (chapter, rest) = take_leading_digits(&lower[ci + "chapter".len()..])?;
    let vi = rest.find("verse")?;
    let (verse, _) = take_leading_digits(&rest[vi + "verse".len()..])?;
    if chapter == 0 || verse == 0 {
        return None;
    }
    Some((chapter, verse))
}

fn take_leading_digits(s: &str) -> Option<(u32, &str)> {
    let end = s
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(s.len());
    if end == 0 {
        return None;
    }
    let n: u32 = s[..end].parse().ok()?;
    Some((n, &s[end..]))
}

/// Vers-Anker eines Elements: `id`/`name`/`data-verse`/`data-anchor`.
fn anchor_of(node: roxmltree::Node) -> Option<(u32, u32)> {
    for attr in ["id", "name", "data-verse", "data-anchor"] {
        if let Some(v) = node.attribute(attr) {
            if let Some(cv) = parse_chapter_verse_anchor(v) {
                return Some(cv);
            }
        }
    }
    None
}

/// Reiner Text eines Teilbaums (für die Seitenzahl-Prüfung).
fn subtree_text(node: roxmltree::Node, out: &mut String) {
    if is_skipped(node) {
        return;
    }
    if node.is_text() {
        if let Some(t) = node.text() {
            out.push_str(t);
        }
        return;
    }
    for child in node.children() {
        subtree_text(child, out);
    }
}

/// wahr, wenn der Text ausschließlich aus Ziffern (und Trennern) besteht —
/// Seitenzahlen im Fließtext.
fn is_numeric_page(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty()
        && t
            .chars()
            .all(|ch| ch.is_ascii_digit() || ch == '-' || ch == '.' || ch.is_whitespace())
}

/// Sammelt Verse eines Kapiteldokuments in Dokumentreihenfolge.
struct VerseCollector {
    /// Vers-Text-Aufbau des aktuellen Verses.
    buf: String,
    current: Option<(u32, u32)>,
    /// Fertige Verse: (Kapitel, Vers, Text).
    verses: Vec<(u32, u32, String)>,
}

impl VerseCollector {
    fn new() -> Self {
        Self {
            buf: String::new(),
            current: None,
            verses: Vec::new(),
        }
    }

    fn push_text(&mut self, text: &str) {
        // Interne Whitespace-Läufe (XHTML-Einrückung, Zeilenumbrüche) auf ein
        // einzelnes Leerzeichen falten; führende/abschließende verwerfen.
        let mut collapsed = String::with_capacity(text.len());
        let mut in_ws = false;
        for ch in text.chars() {
            if ch.is_whitespace() {
                in_ws = true;
            } else {
                if in_ws && !collapsed.is_empty() {
                    collapsed.push(' ');
                }
                in_ws = false;
                collapsed.push(ch);
            }
        }
        if collapsed.is_empty() {
            return;
        }
        if !self.buf.is_empty() && !self.buf.ends_with(' ') {
            self.buf.push(' ');
        }
        self.buf.push_str(&collapsed);
    }

    fn flush(&mut self) {
        if let Some((chapter, verse)) = self.current.take() {
            let text = self.buf.trim().to_string();
            self.buf.clear();
            // Leere Anker (z. B. Kapiteltitel) erzeugen keinen Vers.
            if !text.is_empty() {
                self.verses.push((chapter, verse, text));
            }
        }
    }

    fn collect(&mut self, node: roxmltree::Node) {
        if node.is_text() {
            if self.current.is_some() {
                if let Some(t) = node.text() {
                    self.push_text(t);
                }
            }
            return;
        }
        if !node.is_element() || is_skipped(node) {
            return;
        }
        if let Some((chapter, verse)) = anchor_of(node) {
            self.flush();
            self.current = Some((chapter, verse));
            // Inline-Marker (Versnummer in a/span/sup …) selbst nicht als
            // Text sammeln; geschachtelte Anker darin schon.
            let inline_marker = matches!(
                node.tag_name().name(),
                "a" | "span" | "sup" | "sub" | "em" | "strong" | "b" | "i" | "u"
            );
            for child in node.children() {
                if inline_marker && child.is_text() {
                    continue;
                }
                self.collect(child);
            }
            return;
        }
        if BLOCK_TAGS.contains(&node.tag_name().name()) {
            // Seitenzahlen-Absätze verwerfen (ganze Blöcke nur aus Ziffern).
            let mut probe = String::new();
            subtree_text(node, &mut probe);
            if is_numeric_page(&probe) {
                return;
            }
            if !self.buf.is_empty() {
                self.buf.push(' ');
            }
            for child in node.children() {
                self.collect(child);
            }
            return;
        }
        for child in node.children() {
            self.collect(child);
        }
    }

    fn finish(mut self) -> Vec<(u32, u32, String)> {
        self.flush();
        self.verses
    }
}

// ---------------------------------------------------------------------------
// NWT-Parser und -Validierung
// ---------------------------------------------------------------------------

/// Ein Wort für den Buch-Match: nur Buchstaben/Ziffern, klein, Umlaute
/// gefaltet (Zeilenumbrüche und Satzzeichen zählen nicht).
fn clean_word(w: &str) -> String {
    fold(&w.chars().filter(|c| c.is_alphanumeric() || c.is_ascii_digit()).collect::<String>())
}

/// Trennt eine führende Zifferngruppe samt optionalem Trennzeichen ab:
/// „62_1joh" → „1joh", „01_mose" → „mose". Innere Ziffern bleiben erhalten
/// („1joh" ≠ „joh": 1. Johannes vs. Johannes-Evangelium). Ohne führende
/// Ziffern (oder wenn nichts bleibt): None.
fn strip_leading_number_group(s: &str) -> Option<&str> {
    let after_digits = s.trim_start_matches(|c: char| c.is_ascii_digit());
    if after_digits.len() == s.len() {
        return None;
    }
    let after_sep = after_digits.trim_start_matches(|c: char| c == '_' || c == '-' || c == '.');
    if after_sep.is_empty() {
        None
    } else {
        Some(after_sep)
    }
}

/// Buch eines Dokuments erkennen: erst Dateiname, dann Titel/Überschrift
/// (ganz, dann Wortpaare — „1. Mose" vor dem Einzelwort „Mose" —, dann
/// Einzelwörter). `None` = Dokument gehört zu keiner Buch-Spalte (Cover …).
fn detect_book(doc: &Document, stem: &str) -> Option<u8> {
    let stem_lower = stem.to_ascii_lowercase();
    let mut candidates: Vec<String> = vec![stem_lower.clone()];
    // Führende Buchnummer abtrennen, interne Ziffern behalten.
    if let Some(stripped) = strip_leading_number_group(&stem_lower) {
        if !candidates.contains(&stripped.to_string()) {
            candidates.push(stripped.to_string());
        }
    }
    // Laufende Ziffern am Ende entfernen: „1mo001" → „1mo".
    let trimmed: String = stem_lower
        .trim_end_matches(|c: char| c.is_ascii_digit() || c == '_' || c == '-')
        .to_string();
    if !trimmed.is_empty() && !candidates.contains(&trimmed) {
        candidates.push(trimmed);
    }
    let alpha: String = stem_lower.chars().take_while(|c| c.is_alphabetic()).collect();
    if !alpha.is_empty() && !candidates.contains(&alpha) {
        candidates.push(alpha);
    }
    for c in &candidates {
        if let Some(b) = books::resolve_folded(&fold(c)) {
            return Some(b);
        }
    }
    // Titel/Überschriften des Dokuments.
    for node in doc.descendants() {
        if !node.is_element() {
            continue;
        }
        if matches!(node.tag_name().name(), "title" | "h1" | "h2") {
            let raw = element_text(node);
            let raw = raw.trim();
            if raw.is_empty() {
                continue;
            }
            if let Some(b) = books::resolve_folded(&fold(raw)) {
                return Some(b);
            }
            let words: Vec<String> = raw
                .split_whitespace()
                .map(clean_word)
                .filter(|w| !w.is_empty())
                .collect();
            // Wortpaare zuerst: „1. Mose" muss vor „Mose" gewinnen.
            for pair in words.windows(2) {
                let joined = format!("{} {}", pair[0], pair[1]);
                if let Some(b) = books::resolve_folded(&joined) {
                    return Some(b);
                }
            }
            for w in &words {
                if let Some(b) = books::resolve_folded(w) {
                    return Some(b);
                }
            }
        }
    }
    None
}

/// Rohe NWT-Daten: Buch → Kapitel → Verse (Vers-Nummer, Text).
type NwtBooks = BTreeMap<u8, BTreeMap<u16, Vec<(u16, String)>>>;

/// Parst alle Spine-Dokumente und liefert die geordneten Buch-Daten.
fn parse_nwt(structure: &EpubStructure) -> Result<NwtBooks, AppError> {
    let mut books_map: NwtBooks = BTreeMap::new();
    for doc_entry in &structure.spine {
        let doc = Document::parse(&doc_entry.text).map_err(|e| {
            invalid(format!("{} ist kein gültiges XHTML: {e}", doc_entry.path))
        })?;
        let stem = file_stem(&doc_entry.path);
        let Some(book_no) = detect_book(&doc, &stem) else {
            continue; // Dokumente ohne Buchzuordnung (Cover, Impressum).
        };
        let mut collector = VerseCollector::new();
        collector.collect(doc.root_element());
        for (chapter, verse, text) in collector.finish() {
            if chapter > u16::MAX as u32 || verse > u16::MAX as u32 {
                return Err(invalid(format!(
                    "Anker chapter{chapter}_verse{verse} in {} ist außerhalb des gültigen Bereichs.",
                    doc_entry.path
                )));
            }
            let chapters = books_map.entry(book_no).or_default();
            let list = chapters.entry(chapter as u16).or_default();
            if list.iter().any(|(v, _)| *v == verse as u16) {
                return Err(invalid(format!(
                    "Doppelter Vers-Anker in {}: Kapitel {chapter}, Vers {verse}.",
                    doc_entry.path
                )));
            }
            list.push((verse as u16, text));
        }
    }
    // Verse je Kapitel in Vers-Reihenfolge bringen (Dateien können streuen).
    for chapters in books_map.values_mut() {
        for verses in chapters.values_mut() {
            verses.sort_by_key(|(v, _)| *v);
        }
    }
    Ok(books_map)
}

/// Harte Struktur-Prüfung + abgeleitete Verse-Zahl mit Plausibilitäts-
/// bandbreite (keine feste Gesamtsumme; Spec: content-import).
fn validate_nwt(books_map: &NwtBooks) -> Result<(usize, usize, usize), AppError> {
    if books_map.len() != REQUIRED_BOOKS {
        return Err(invalid(format!(
            "Erwartet {REQUIRED_BOOKS} Bücher, erkannt: {}.",
            books_map.len()
        )));
    }
    let mut chapter_total = 0usize;
    let mut verse_total = 0usize;
    for (no, chapters) in books_map {
        let book = books::book(*no).ok_or_else(|| invalid(format!("Unbekanntes Buch: {no}")))?;
        if chapters.len() != book.chapters as usize {
            return Err(invalid(format!(
                "{}: erwartet {} Kapitel, erkannt {}.",
                book.name,
                book.chapters,
                chapters.len()
            )));
        }
        for c in 1..=book.chapters as u16 {
            let verses = chapters.get(&c).ok_or_else(|| {
                invalid(format!("{}: Kapitel {c} fehlt.", book.name))
            })?;
            if verses.is_empty() {
                return Err(invalid(format!("{} {}: kein Vers erkannt.", book.name, c)));
            }
            if verses.len() as u32 > MAX_VERSES_PER_CHAPTER {
                return Err(invalid(format!(
                    "{} {}: {} Verse überschreiten die Plausibilitätsgrenze.",
                    book.name,
                    c,
                    verses.len()
                )));
            }
        }
        chapter_total += chapters.len();
        verse_total += chapters.values().map(|v| v.len()).sum::<usize>();
    }
    if chapter_total != REQUIRED_CHAPTERS {
        return Err(invalid(format!(
            "Erwartet {REQUIRED_CHAPTERS} Kapitel, erkannt: {chapter_total}."
        )));
    }
    // Plausibilität: mindestens ein Vers pro Kapitel (oben geprüft), hoch
    // gerechnet weit über der realen NWT (≈ 26 Verse pro Kapitel im Schnitt).
    if verse_total < chapter_total || verse_total > chapter_total * 250 {
        return Err(invalid(format!(
            "Die abgeleitete Vers-Zahl ({verse_total}) ist für {chapter_total} Kapitel nicht plausibel."
        )));
    }
    Ok((books_map.len(), chapter_total, verse_total))
}

/// Alle Verse flach für den Commit: (Buch, Kapitel, Vers, Text).
fn flatten_verses(books_map: &NwtBooks) -> Vec<(u8, u16, u16, String)> {
    let mut out = Vec::new();
    for (b, chapters) in books_map {
        for (c, verses) in chapters {
            for (v, text) in verses {
                out.push((*b, *c, *v, text.clone()));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Zwei-Phasen-Staging (Vorschau → Commit), Task 10.2
// ---------------------------------------------------------------------------

/// Zwischenablage des NWT-Imports: nur was der Commit braucht (Verse und
/// Verse-Zählung für die Bestätigungsmeldung). Metadaten für die Vorschau
/// stehen unabhängig in `NwtPreview`.
struct NwtStaged {
    verses: Vec<(u8, u16, u16, String)>,
    verse_count: usize,
}

struct StagedWeek {
    week_id: usize,
    title: String,
    /// ProseMirror-Dokument-JSON (Formatierung erhalten).
    body_json: serde_json::Value,
}

enum Staged {
    Nwt(NwtStaged),
    Mwb(Vec<StagedWeek>),
    Generic(Vec<StagedDoc>),
}

/// Ein Dokument des generischen EPUB-Imports (Vorschau → Commit).
struct StagedDoc {
    doc_id: usize,
    title: String,
    /// ProseMirror-Dokument-JSON (Formatierung erhalten).
    body_json: serde_json::Value,
}

struct StagedEntry {
    staged: Staged,
    created: Instant,
}

fn stage_store() -> &'static Mutex<Vec<(String, StagedEntry)>> {
    static STORE: OnceLock<Mutex<Vec<(String, StagedEntry)>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(Vec::new()))
}

fn stage_put(staged: Staged) -> Result<String, AppError> {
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

/// Holt (und entfernt) einen vorbereiteten Import; abgelaufene Einträge
/// werden verworfen („cancel/expiry").
fn stage_take(id: &str, ttl: Duration) -> Result<Staged, AppError> {
    let mut store = stage_store().lock().map_err(|_| AppError::Locked)?;
    let now = Instant::now();
    store.retain(|(_, e)| now.duration_since(e.created) < ttl);
    let pos = store
        .iter()
        .position(|(k, _)| k == id)
        .ok_or_else(|| {
            invalid("Die Import-Vorschau ist abgelaufen. Bitte erneut vorschauen.".to_string())
        })?;
    Ok(store.remove(pos).1.staged)
}

/// Erstes Vorkommen von 4 Ziffern im Datum (Jahresangabe der Ausgabe).
fn extract_year(date: &str) -> Option<String> {
    let digits: String = date.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 4 {
        Some(digits[..4].to_string())
    } else {
        None
    }
}

fn read_epub_file(path: &str) -> Result<Vec<u8>, AppError> {
    if path.trim().is_empty() {
        return Err(invalid("Kein Dateipfad übergeben.".into()));
    }
    let bytes = std::fs::read(path)
        .map_err(|e| invalid(format!("Datei konnte nicht gelesen werden: {e}")))?;
    if bytes.is_empty() {
        return Err(invalid("Die ausgewählte Datei ist leer.".into()));
    }
    Ok(bytes)
}

// ---------------------------------------------------------------------------
// NWT: Vorschau und Commit
// ---------------------------------------------------------------------------

/// Vorschau-Daten für die UI (camelCase wie das Frontend-Interface).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NwtPreview {
    pub preview_id: String,
    pub title: Option<String>,
    pub language: Option<String>,
    pub year: Option<String>,
    pub book_count: usize,
    pub chapter_count: usize,
    pub verse_count: usize,
    /// Wahr, wenn schon eine Bibel-Datenbank existiert (Ersetzungswarnung).
    pub existing_bible: bool,
    pub existing_imported_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NwtCommitResult {
    pub preview_id: String,
    pub verse_count: usize,
}

/// Kern der Vorschau: parsen, validieren, zwischenablegen — ohne Daten-
/// schreibvorgänge (Spec: „returns preview data without writes").
pub(crate) fn nwt_preview_core(
    conn: &rusqlite::Connection,
    bytes: &[u8],
) -> Result<NwtPreview, AppError> {
    let structure = epub_structure(bytes)?;
    let books_map = parse_nwt(&structure)?;
    let (book_count, chapter_count, verse_count) = validate_nwt(&books_map)?;
    let verses = flatten_verses(&books_map);
    // Vorhandenen Stand für die Ersetzungswarnung mitnehmen.
    let status = crate::status::app_status_for(conn)?;
    let year = structure.date.as_deref().and_then(extract_year);
    let id = stage_put(Staged::Nwt(NwtStaged {
        verses,
        verse_count,
    }))?;
    Ok(NwtPreview {
        preview_id: id,
        title: structure.title,
        language: structure.language,
        year,
        book_count,
        chapter_count,
        verse_count,
        existing_bible: status.has_bible,
        existing_imported_at: status.bible_imported_at,
    })
}

/// Kern des NWT-Commits: ersetzt alle Verse in EINER Transaktion. Schlägt
/// eine Anweisung fehl, rollt SQLite vollständig zurück (alte Daten bleiben).
pub(crate) fn nwt_commit_core(
    conn: &mut rusqlite::Connection,
    preview_id: &str,
) -> Result<NwtCommitResult, AppError> {
    let staged = stage_take(preview_id, STAGE_TTL)?;
    let Staged::Nwt(nwt) = staged else {
        return Err(invalid("Diese Vorschau gehört nicht zum NWT-Import.".into()));
    };
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM bible_verses", [])?;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO bible_verses (book, chapter, verse, text, text_fold) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for (book, chapter, verse, text) in &nwt.verses {
            stmt.execute(params![book, chapter, verse, text, fold(text)])?;
        }
    }
    tx.execute(
        "INSERT OR REPLACE INTO bible_meta (key, value) VALUES ('imported_at', ?1)",
        params![now_rfc3339()],
    )?;
    tx.commit()?;
    Ok(NwtCommitResult {
        preview_id: preview_id.to_string(),
        verse_count: nwt.verse_count,
    })
}

/// Async, damit die eventuelle blockierende URI-Brücke (Android) nicht auf
/// dem UI-Thread läuft — derselbe Grund, warum der Dialog-Plugin-Befehl
/// async ist. Der Rumpf selbst ist durchgehend synchron.
#[tauri::command]
pub async fn nwt_import_preview(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    path: String,
) -> Result<NwtPreview, AppError> {
    // Android: `content://`-URIs werden über die URI-Brücke in den Cache
    // kopiert; Desktop-Pfade gehen unverändert durch.
    let resolved = crate::uri_bridge::resolve_input_path(&app, &path)?;
    let bytes = read_epub_file(&resolved.to_string_lossy())?;
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    nwt_preview_core(&conn, &bytes)
}

#[tauri::command]
pub fn nwt_import_commit(
    app: tauri::AppHandle,
    db: tauri::State<Db>,
    preview_id: String,
) -> Result<NwtCommitResult, AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    let result = nwt_commit_core(&mut conn, &preview_id)?;
    // Import-Kopien im Cache sind nach dem Commit nicht mehr nötig (das
    // Staging hält den geparsten Inhalt); Originale bleiben unberührt.
    crate::uri_bridge::clean_import_cache(&app);
    Ok(result)
}

// ---------------------------------------------------------------------------
// MWB (Arbeitsheft): Parser, Vorschau, Commit
// ---------------------------------------------------------------------------

/// Was ein Dokument über seine Wochen-Natur aussagt: entweder eine
/// explizite Nummer („Woche 12", `week3.xhtml`) oder eine Datums-Range
/// („4.–10. Januar"). Letztere haben keine Nummer; ihre ID ergibt sich
/// aus der Dokumentreihenfolge im Spine.
enum WeekMarker {
    Numbered { number: usize, title: String },
    DateRange { title: String },
}

/// Wochen-Erkennung aus Dateiname oder Überschrift („Woche 3", „week 12")
/// oder aus einer Datums-Range-Überschrift („4.-10. Januar",
/// „29. März–4. April").
fn detect_week(doc: &Document, path: &str) -> Option<WeekMarker> {
    // Dateiname: week3 / woche-12 / kw_5.
    let stem = file_stem(path).to_ascii_lowercase();
    for prefix in ["week", "woche", "kw"] {
        if let Some(rest) = stem.strip_prefix(prefix) {
            let digits: String = rest
                .chars()
                .skip_while(|c| !c.is_ascii_digit())
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                if let Ok(n) = digits.parse::<usize>() {
                    return Some(WeekMarker::Numbered {
                        number: n,
                        title: format!("Woche {n}"),
                    });
                }
            }
        }
    }
    // Überschrift: erstes title/h1/h2 mit Wochen-Nummer oder Datums-Range.
    // Die Dokumentreihenfolge setzt <title> vor <h1>, daher bekommen
    // Range-Wochen den sauber geschriebenen Titel („4.-10. Januar")
    // statt der Versalien-Überschrift („4.-10. JANUAR").
    for node in doc.descendants() {
        if !node.is_element() {
            continue;
        }
        if matches!(node.tag_name().name(), "title" | "h1" | "h2") {
            let text = element_text(node);
            if let Some(n) = week_number_from_text(&text) {
                return Some(WeekMarker::Numbered {
                    number: n,
                    title: format!("Woche {n}"),
                });
            }
            if is_date_range_week(&text) {
                return Some(WeekMarker::DateRange { title: text });
            }
        }
    }
    None
}

/// Deutsche Monatsnamen (kleingeschrieben) für die Range-Erkennung.
const MONTHS_DE: [&str; 12] = [
    "januar", "februar", "märz", "april", "mai", "juni", "juli", "august",
    "september", "oktober", "november", "dezember",
];

/// Wahr für Überschriften wie „4.-10. Januar" oder „29. März–4. April"
/// (auch Versalien wie „22.-28. FEBRUAR"): der Text beginnt mit einer
/// Ziffer und enthält einen Monatsnamen. Einleitungs-Seiten
/// („Arbeitsheft, Januar–Februar 2027") und Sonderseiten beginnen nicht
/// mit einer Ziffer und werden daher nicht als Woche gewertet.
fn is_date_range_week(text: &str) -> bool {
    let trimmed = text.trim();
    if !trimmed.starts_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    let lower = trimmed.to_lowercase();
    MONTHS_DE.iter().any(|m| lower.contains(m))
}

/// Zieht die Wochen-Nummer aus einem Text („Woche 12", „week 3:", „KW 7").
fn week_number_from_text(text: &str) -> Option<usize> {
    let lower = text.to_ascii_lowercase();
    for prefix in ["woche", "week", "kw"] {
        if let Some(pos) = lower.find(prefix) {
            let rest = &lower[pos + prefix.len()..];
            let digits: String = rest
                .chars()
                .skip_while(|c| !(c.is_ascii_digit()))
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                if let Ok(n) = digits.parse::<usize>() {
                    return Some(n);
                }
            }
        }
    }
    None
}

/// Erste nicht-leere Überschrift (h1/h2 vor dem Dokumenttitel) eines Dokuments.
fn heading_title(doc: &Document) -> Option<String> {
    for pass in 0..2 {
        for node in doc.descendants() {
            if !node.is_element() {
                continue;
            }
            let name = node.tag_name().name();
            let wanted = if pass == 0 {
                matches!(name, "h1" | "h2")
            } else {
                name == "title"
            };
            if wanted {
                let t = element_text(node);
                let t = t.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// MWB-Rich-Text-Import: XHTML → ProseMirror-Dokument-JSON (Formatierung
// bleibt erhalten: Überschriften, Absätze, Listen, stark/kursiv/unterstrichen)
// ---------------------------------------------------------------------------

/// Ein Stück Inline-Text mit seinen Marks (strong/em/underline).
struct InlineRun {
    text: String,
    marks: Vec<serde_json::Value>,
}

/// Überspring-Entscheidung für den MWB-Rich-Text-Import: wie `is_skipped`,
/// aber `noteref`-Anker (Bibelstellen wie „Hes 35:12, 13“) bleiben als
/// Klartext erhalten — die Referenz-Engine im Editor erkennt sie und
/// macht sie anklickbar. Zusätzlich fallen Bild-Platzhalter (`figure`),
/// Antwort-Felder (`gen-field`, `label`/`textarea`), Kopf/Fuß/Aside und
/// Formular-/Medien-Elemente weg.
fn is_skipped_mwb(node: roxmltree::Node) -> bool {
    if !node.is_element() {
        return false;
    }
    let name = node.tag_name().name();
    if SKIP_TAGS.contains(&name) {
        return true;
    }
    if matches!(
        name,
        "header" | "footer" | "aside" | "figure" | "label" | "textarea" | "input" | "select"
            | "button" | "form" | "video" | "iframe"
    ) {
        return true;
    }
    if let Some(t) = node.attribute("epub:type") {
        if matches!(t, "footnote" | "reftext" | "pagination") {
            return true;
        }
    }
    for attr in ["class", "id", "role"] {
        if let Some(v) = node.attribute(attr) {
            for token in v.split_whitespace() {
                let t = token.to_ascii_lowercase();
                if t == "gen-field"
                    || t.contains("footnote")
                    || t.contains("fussnote")
                    || t.contains("pagenum")
                    || t == "page-number"
                    || t.contains("pagebreak")
                    || t == "nav"
                    || t == "navigation"
                    || t == "toc"
                {
                    return true;
                }
            }
        }
    }
    false
}

/// Whitespace-Läufe auf ein einzelnes Leerzeichen zusammenfassen. Führende
/// Whitespace entfällt (Blockränder glättet `merge_inline_runs` anyway);
/// abschließende und innere Whitespace bleibt als ein Leerzeichen erhalten,
/// damit Ränder zwischen unterschiedlichen Marks nicht verschmelzen.
fn collapse_ws(raw: &str) -> String {
    let mut out = String::new();
    let mut pending_ws = false;
    for c in raw.chars() {
        if c.is_whitespace() {
            pending_ws = true;
        } else {
            if pending_ws && !out.is_empty() {
                out.push(' ');
            }
            out.push(c);
            pending_ws = false;
        }
    }
    if pending_ws && !out.is_empty() {
        out.push(' ');
    }
    out
}

/// Inline-Inhalt eines Elements sammeln (Text mit Marks), Whitespace
/// zusammenfassen. Whitespace zwischen zwei Runs bleibt als Leerzeichen
/// erhalten; Blockränder glättet `merge_inline_runs`.
fn collect_inline(
    node: roxmltree::Node,
    marks: &mut Vec<serde_json::Value>,
    out: &mut Vec<InlineRun>,
) {
    if node.is_text() {
        if let Some(raw) = node.text() {
            let collapsed = collapse_ws(raw);
            if !collapsed.is_empty() {
                out.push(InlineRun {
                    text: collapsed,
                    marks: marks.clone(),
                });
            } else if !out.is_empty() {
                // Whitespace-Zwischenraum (z. B. zwischen zwei Marks) als
                // Leerzeichen-Run erhalten.
                out.push(InlineRun {
                    text: " ".to_string(),
                    marks: marks.clone(),
                });
            }
        }
        return;
    }
    if !node.is_element() || is_skipped_mwb(node) {
        return;
    }
    let mark = match node.tag_name().name() {
        "strong" | "b" => Some(serde_json::json!({ "type": "strong" })),
        "em" | "i" => Some(serde_json::json!({ "type": "em" })),
        "u" => Some(serde_json::json!({ "type": "underline" })),
        _ => None,
    };
    if let Some(m) = mark {
        marks.push(m);
        for child in node.children() {
            collect_inline(child, marks, out);
        }
        marks.pop();
    } else {
        for child in node.children() {
            collect_inline(child, marks, out);
        }
    }
}

/// Benachbarte Runs mit gleichen Marks mergen; Ränder glätten; leere Runts
/// verwerfen.
fn merge_inline_runs(runs: Vec<InlineRun>) -> Vec<InlineRun> {
    let mut out: Vec<InlineRun> = Vec::new();
    for run in runs {
        match out.last_mut() {
            Some(last) if last.marks == run.marks => last.text.push_str(&run.text),
            _ => out.push(run),
        }
    }
    if let Some(first) = out.first_mut() {
        first.text = first.text.trim_start().to_string();
    }
    if let Some(last) = out.last_mut() {
        last.text = last.text.trim_end().to_string();
    }
    out.retain(|r| !r.text.is_empty());
    out
}

fn inline_runs_to_json(runs: Vec<InlineRun>) -> Vec<serde_json::Value> {
    runs.into_iter()
        .map(|r| {
            let mut node = serde_json::json!({ "type": "text", "text": r.text });
            if !r.marks.is_empty() {
                node["marks"] = serde_json::Value::Array(r.marks);
            }
            node
        })
        .collect()
}

fn paragraph_node(runs: Vec<InlineRun>) -> serde_json::Value {
    let content = inline_runs_to_json(runs);
    if content.is_empty() {
        serde_json::json!({ "type": "paragraph" })
    } else {
        serde_json::json!({ "type": "paragraph", "content": content })
    }
}

fn heading_node(level: u16, runs: Vec<InlineRun>) -> serde_json::Value {
    serde_json::json!({
        "type": "heading",
        "attrs": { "level": level },
        "content": inline_runs_to_json(runs),
    })
}

/// Heading-Level aus dem Tag-Namen (0 = kein Heading).
fn heading_level(name: &str) -> u16 {
    match name {
        "h1" => 1,
        "h2" => 2,
        "h3" => 3,
        "h4" => 4,
        "h5" => 5,
        "h6" => 6,
        _ => 0,
    }
}

/// Text, der direkt in einem Block steht (ohne `<p>`), wird als eigener
/// Absatz nachgeführt.
fn flush_loose_paragraph(loose: &mut Vec<InlineRun>, out: &mut Vec<serde_json::Value>) {
    let runs = merge_inline_runs(std::mem::take(loose));
    if !runs.is_empty() {
        out.push(paragraph_node(runs));
    }
}

/// Block-Knoten aus den Kindern von `node` sammeln; transparente Container
/// (`div`, `section`, `article`, …) werden durchgereicht.
fn collect_body_blocks(node: roxmltree::Node, out: &mut Vec<serde_json::Value>) {
    let mut loose: Vec<InlineRun> = Vec::new();
    let mut loose_marks = Vec::new();
    for child in node.children() {
        if child.is_text() {
            collect_inline(child, &mut loose_marks, &mut loose);
            continue;
        }
        if !child.is_element() || is_skipped_mwb(child) {
            continue;
        }
        let name = child.tag_name().name();
        let level = heading_level(name);
        if level > 0 {
            flush_loose_paragraph(&mut loose, out);
            let mut runs = Vec::new();
            let mut marks = Vec::new();
            collect_inline(child, &mut marks, &mut runs);
            out.push(heading_node(level, merge_inline_runs(runs)));
            continue;
        }
        match name {
            "p" => {
                flush_loose_paragraph(&mut loose, out);
                let mut runs = Vec::new();
                let mut marks = Vec::new();
                collect_inline(child, &mut marks, &mut runs);
                out.push(paragraph_node(merge_inline_runs(runs)));
            }
            "hr" => {
                flush_loose_paragraph(&mut loose, out);
                out.push(serde_json::json!({ "type": "horizontal_rule" }));
            }
            "blockquote" => {
                flush_loose_paragraph(&mut loose, out);
                let mut blocks = Vec::new();
                collect_body_blocks(child, &mut blocks);
                if !blocks.is_empty() {
                    out.push(serde_json::json!({ "type": "blockquote", "content": blocks }));
                }
            }
            "ul" | "ol" => {
                flush_loose_paragraph(&mut loose, out);
                if let Some(list) = list_node(child) {
                    out.push(list);
                }
            }
            "li" => {
                // Fehlerhaft (Listeneintrag ohne Liste): als Absatz behandeln.
                flush_loose_paragraph(&mut loose, out);
                let mut runs = Vec::new();
                let mut marks = Vec::new();
                collect_inline(child, &mut marks, &mut runs);
                out.push(paragraph_node(merge_inline_runs(runs)));
            }
            _ => {
                // Transparenter Container: Kinder durchsuchen.
                collect_body_blocks(child, out);
            }
        }
    }
    flush_loose_paragraph(&mut loose, out);
}

/// `ul`/`ol` → Listen-Knoten; Listeneinträge mit Absatz-Inhalten
/// (verschachtelte Listen werden zu weiteren Blöcken im Item).
fn list_node(list: roxmltree::Node) -> Option<serde_json::Value> {
    let list_type = if list.tag_name().name() == "ul" {
        "bullet_list"
    } else {
        "ordered_list"
    };
    let mut items: Vec<serde_json::Value> = Vec::new();
    for child in list.children() {
        if !child.is_element()
            || child.tag_name().name() != "li"
            || is_skipped_mwb(child)
        {
            continue;
        }
        let mut blocks: Vec<serde_json::Value> = Vec::new();
        collect_li_blocks(child, &mut blocks);
        if blocks.is_empty() {
            blocks.push(serde_json::json!({ "type": "paragraph" }));
        }
        items.push(serde_json::json!({ "type": "list_item", "content": blocks }));
    }
    if items.is_empty() {
        return None;
    }
    Some(serde_json::json!({ "type": list_type, "content": items }))
}

/// Block-Knoten innerhalb eines Listeneintrags: direkte Absätze und
/// verschachtelte Listen; Inline-Inhalt außerhalb eines `<p>` wird zu einem
/// Absatz. Wrapper ohne Block-Inhalte (span, strong, a …) bleiben inline.
fn collect_li_blocks(li: roxmltree::Node, out: &mut Vec<serde_json::Value>) {
    let mut loose: Vec<InlineRun> = Vec::new();
    let mut loose_marks = Vec::new();
    for child in li.children() {
        if child.is_text() {
            collect_inline(child, &mut loose_marks, &mut loose);
            continue;
        }
        if !child.is_element() || is_skipped_mwb(child) {
            continue;
        }
        let name = child.tag_name().name();
        let level = heading_level(name);
        if level > 0 {
            flush_loose_paragraph(&mut loose, out);
            let mut runs = Vec::new();
            let mut marks = Vec::new();
            collect_inline(child, &mut marks, &mut runs);
            out.push(heading_node(level, merge_inline_runs(runs)));
            continue;
        }
        match name {
            "p" => {
                flush_loose_paragraph(&mut loose, out);
                let mut runs = Vec::new();
                let mut marks = Vec::new();
                collect_inline(child, &mut marks, &mut runs);
                out.push(paragraph_node(merge_inline_runs(runs)));
            }
            "ul" | "ol" => {
                flush_loose_paragraph(&mut loose, out);
                if let Some(nested) = list_node(child) {
                    out.push(nested);
                }
            }
            "hr" => {
                flush_loose_paragraph(&mut loose, out);
                out.push(serde_json::json!({ "type": "horizontal_rule" }));
            }
            "blockquote" => {
                flush_loose_paragraph(&mut loose, out);
                let mut blocks = Vec::new();
                collect_body_blocks(child, &mut blocks);
                if !blocks.is_empty() {
                    out.push(serde_json::json!({ "type": "blockquote", "content": blocks }));
                }
            }
            _ => {
                if contains_block_element(child) {
                    flush_loose_paragraph(&mut loose, out);
                    collect_body_blocks(child, out);
                } else {
                    collect_inline(child, &mut loose_marks, &mut loose);
                }
            }
        }
    }
    flush_loose_paragraph(&mut loose, out);
}

/// Wahr, wenn unter `node` (ohne ihn selbst) ein Block-Element steckt.
fn contains_block_element(node: roxmltree::Node) -> bool {
    node.descendants().any(|d| {
        d.is_element()
            && !is_skipped_mwb(d)
            && matches!(
                d.tag_name().name(),
                "p" | "div" | "ul" | "ol" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
                    | "blockquote" | "hr" | "section" | "article"
            )
    })
}

/// MWB-Dokument → ProseMirror-Dokument-JSON: Überschriften, Absätze, Listen
/// und Zitate mit stark/kursiv/unterstrichen-Marks. Bild-Platzhalter,
/// Antwort-Felder und Fußnoten entfallen; Bibelstellen (`noteref`) bleiben
/// als Klartext stehen, damit der Editor sie highlighten kann.
fn document_body_json(doc: &Document) -> serde_json::Value {
    let mut blocks: Vec<serde_json::Value> = Vec::new();
    collect_body_blocks(doc.root_element(), &mut blocks);
    if blocks.is_empty() {
        blocks.push(serde_json::json!({ "type": "paragraph" }));
    }
    serde_json::json!({ "type": "doc", "content": blocks })
}

/// Erkennt die Wochen-Abschnitte eines Arbeitsheft-EPUBs. Bilder, CSS und
/// `-extracted.xhtml`-Seiten werden ignoriert (Task 10.4).
fn parse_mwb(structure: &EpubStructure) -> Result<Vec<StagedWeek>, AppError> {
    let mut weeks: Vec<StagedWeek> = Vec::new();
    // Laufende Nummer für Range-Wochen (ohne explizite Nummer);
    // Dokumentreihenfolge = Lesereihenfolge = Wochenreihenfolge.
    let mut date_range_seq = 0usize;
    for doc_entry in &structure.spine {
        let lower_path = doc_entry.path.to_ascii_lowercase();
        if lower_path.contains("-extracted") {
            continue; // Ableite-Seiten des EPUBs ignorieren.
        }
        if !matches!(
            doc_entry.media_type.as_str(),
            "application/xhtml+xml" | "text/html"
        ) {
            continue; // Bilder, CSS, Skripte …
        }
        let doc = Document::parse(&doc_entry.text).map_err(|e| {
            invalid(format!("{} ist kein gültiges XHTML: {e}", doc_entry.path))
        })?;
        let Some(marker) = detect_week(&doc, &doc_entry.path) else {
            continue;
        };
        // Range-Wochen behalten ihren Titel aus der Überschrift (gemischte
        // Schreibweise); nummerierte Wochen dürfen eine ausführlichere
        // h1/h2-Überschrift bekommen.
        let (week_id, title) = match marker {
            WeekMarker::Numbered { number, title } => {
                (number, heading_title(&doc).unwrap_or(title))
            }
            WeekMarker::DateRange { title } => {
                date_range_seq += 1;
                (date_range_seq, title)
            }
        };
        let body_json = document_body_json(&doc);
        weeks.push(StagedWeek {
            week_id,
            title,
            body_json,
        });
    }
    if weeks.is_empty() {
        return Err(invalid(
            "Im EPUB wurden keine Wochen-Abschnitte erkannt.".to_string(),
        ));
    }
    weeks.sort_by_key(|w| w.week_id);
    Ok(weeks)
}

/// Eine Woche der MWB-Vorschau (camelCase). `exists` ist true, wenn zu
/// diesem Titel bereits eine Arbeitsheft-Notiz in der App steht (Issue
/// #13): der Dialog zeigt dann einen Hinweis und deaktiviert die
/// Kontrollfeld-Option, damit nichts doppelt angelegt wird.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MwbWeekPreview {
    pub week_id: usize,
    pub title: String,
    pub exists: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MwbPreview {
    pub preview_id: String,
    pub week_count: usize,
    pub weeks: Vec<MwbWeekPreview>,
}

pub(crate) fn mwb_preview_core(
    conn: &rusqlite::Connection,
    bytes: &[u8],
) -> Result<MwbPreview, AppError> {
    let structure = epub_structure(bytes)?;
    let weeks = parse_mwb(&structure)?;
    // Bereits vorhandene Arbeitsheft-Notizen (Issue #13): Wochen mit
    // gleichem Titel wurden schon importiert und werden im Dialog
    // deaktiviert (Hinweis + Kontrollfeld vorgeschaltet aus).
    let mut existing_titles = HashSet::new();
    {
        let mut stmt =
            conn.prepare("SELECT title FROM notes WHERE source_kind = 'workbook'")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        for title in rows {
            existing_titles.insert(title?);
        }
    }
    let preview_weeks: Vec<MwbWeekPreview> = weeks
        .iter()
        .map(|w| MwbWeekPreview {
            week_id: w.week_id,
            title: w.title.clone(),
            exists: existing_titles.contains(&w.title),
        })
        .collect();
    let id = stage_put(Staged::Mwb(weeks))?;
    Ok(MwbPreview {
        preview_id: id,
        week_count: preview_weeks.len(),
        weeks: preview_weeks,
    })
}

/// Auswahl einer Woche beim Commit (Titel ist vom Nutzer editierbar).
#[derive(Debug, Deserialize)]
pub struct MwbWeekCommit {
    pub week_id: usize,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MwbCommitResult {
    pub note_count: usize,
}

/// Kern des MWB-Commits: eine Notiz je ausgewählter Woche, in EINER
/// Transaktion (Rollback bei Fehlern).
pub(crate) fn mwb_commit_core(
    conn: &mut rusqlite::Connection,
    preview_id: &str,
    weeks: &[MwbWeekCommit],
) -> Result<MwbCommitResult, AppError> {
    if weeks.is_empty() {
        return Err(invalid("Keine Woche ausgewählt.".into()));
    }
    let staged = stage_take(preview_id, STAGE_TTL)?;
    let Staged::Mwb(staged_weeks) = staged else {
        return Err(invalid("Diese Vorschau gehört nicht zum Arbeitsheft-Import.".into()));
    };
    let tx = conn.transaction()?;
    // Tag „Arbeitsheft" per Get-or-Create: existiert es (noch) nicht —
    // etwa weil die Nutzerin es gelöscht hat — wird es neu angelegt,
    // statt den Import abzulehnen (Spec: content-import).
    let arbeitsheft = get_or_create_tag(&tx, "Arbeitsheft")?;
    let mut note_count = 0usize;
    for sel in weeks {
        let Some(w) = staged_weeks.iter().find(|w| w.week_id == sel.week_id) else {
            return Err(invalid(format!(
                "Woche {} ist in dieser Vorschau nicht enthalten.",
                sel.week_id
            )));
        };
        let title = sel.title.trim();
        if title.is_empty() {
            return Err(invalid(format!(
                "Der Titel für Woche {} darf nicht leer sein.",
                w.week_id
            )));
        }
        // Sicherheitsnetz zu Issue #13: liegt zu diesem Titel schon eine
        // Arbeitsheft-Notiz in der App (z. B. weil die Woche trotz
        // Hinweis erneut ausgewählt wurde oder der Titel manuell darauf
        // geändert wurde), wird sie nicht doppelt angelegt.
        let duplicate: Option<String> = tx
            .query_row(
                "SELECT id FROM notes WHERE title = ?1 AND source_kind = 'workbook' LIMIT 1",
                params![title],
                |r| r.get(0),
            )
            .optional()?;
        if duplicate.is_some() {
            continue;
        }
        let input = NoteCreateInput {
            title: title.to_string(),
            body_json: w.body_json.clone(),
            source_kind: Some("workbook".to_string()),
            tags: Some(vec![arbeitsheft.id.clone()]),
        };
        create_note_in_tx(&tx, input)?;
        note_count += 1;
    }
    tx.commit()?;
    Ok(MwbCommitResult { note_count })
}

#[tauri::command]
pub async fn mwb_import_preview(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    path: String,
) -> Result<MwbPreview, AppError> {
    let resolved = crate::uri_bridge::resolve_input_path(&app, &path)?;
    let bytes = read_epub_file(&resolved.to_string_lossy())?;
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    mwb_preview_core(&conn, &bytes)
}

#[tauri::command]
pub fn mwb_import_commit(
    app: tauri::AppHandle,
    db: tauri::State<Db>,
    preview_id: String,
    weeks: Vec<MwbWeekCommit>,
) -> Result<MwbCommitResult, AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    let result = mwb_commit_core(&mut conn, &preview_id, &weeks)?;
    crate::uri_bridge::clean_import_cache(&app);
    Ok(result)
}

// ---------------------------------------------------------------------------
// Generischer EPUB-Import (Task 6.2/6.3, OpenSpec content-import): beliebige
// eigene EPUBs werden pro Dokument in eine bearbeitbare Notiz überführt.
// Formatierung (Überschriften, Listen, stark/kursiv/unterstrichen) bleibt
// über `document_body_json` erhalten; Navigations-, Deckblatt- und
// `-extracted`-Dokumente entfallen. Der Commit wählt die Tags der Nutzerin
// aus (leer = ohne Tags) und legt alle Notizen in EINER Transaktion an.
// ---------------------------------------------------------------------------

/// EPUB3-`properties`, die ein Dokument für den Import unbrauchbar machen
/// (Navigation, Inhaltsverzeichnis, Deckblatt).
fn is_non_content_properties(properties: &str) -> bool {
    properties.split_whitespace().any(|p| {
        matches!(
            p.to_ascii_lowercase().as_str(),
            "nav" | "toc" | "cover" | "scripted"
        )
    })
}

/// Titel für ein Dokument ohne Überschrift: der erste Fließtext, gekürzt.
/// Dokumente ganz ohne Text werden übersprungen (None).
fn fallback_title(body: &serde_json::Value) -> Option<String> {
    const MAX_CHARS: usize = 100;
    let text = extract_body_text(body);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().count() <= MAX_CHARS {
        return Some(trimmed.to_string());
    }
    let mut cut: String = trimmed.chars().take(MAX_CHARS).collect();
    cut.push('…');
    Some(cut)
}

/// Parst alle inhaltlichen Spine-Dokumente zu staged Notizen (Reihenfolge:
/// Lesereihenfolge). XHTML-Fehler einzelner Dokumente brechen den Import ab
/// (klare Meldung mit Dateipfad), wie beim MWB-Import.
fn parse_generic(structure: &EpubStructure) -> Result<Vec<StagedDoc>, AppError> {
    let mut docs: Vec<StagedDoc> = Vec::new();
    for entry in &structure.spine {
        let lower_path = entry.path.to_ascii_lowercase();
        if lower_path.contains("-extracted") {
            continue; // Ableite-Seiten des EPUBs ignorieren.
        }
        if is_non_content_properties(&entry.properties) {
            continue; // Navigation, Verzeichnis, Deckblatt …
        }
        if !matches!(
            entry.media_type.as_str(),
            "application/xhtml+xml" | "text/html"
        ) {
            continue; // Bilder, CSS, Skripte …
        }
        let doc = Document::parse(&entry.text).map_err(|e| {
            invalid(format!("{} ist kein gültiges XHTML: {e}", entry.path))
        })?;
        let body_json = document_body_json(&doc);
        // Dokumente ganz ohne Text (nur Bilder/Fußzeilen) sind leer →
        // überspringen, auch wenn ein <title>-Element existiert. Ohne
        // Überschrift wird der erste Fließtext (gekürzt) zum Titel.
        let Some(fallback) = fallback_title(&body_json) else {
            continue;
        };
        let title = heading_title(&doc).unwrap_or(fallback);
        docs.push(StagedDoc {
            doc_id: docs.len() + 1,
            title,
            body_json,
        });
    }
    if docs.is_empty() {
        return Err(invalid(
            "Im EPUB wurden keine importierbaren Dokumente erkannt.".to_string(),
        ));
    }
    Ok(docs)
}

/// Ein Dokument der generischen Vorschau (camelCase).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericDocPreview {
    pub doc_id: usize,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericPreview {
    pub preview_id: String,
    pub doc_count: usize,
    pub docs: Vec<GenericDocPreview>,
}

pub(crate) fn generic_preview_core(bytes: &[u8]) -> Result<GenericPreview, AppError> {
    let structure = epub_structure(bytes)?;
    let docs = parse_generic(&structure)?;
    let previews: Vec<GenericDocPreview> = docs
        .iter()
        .map(|d| GenericDocPreview {
            doc_id: d.doc_id,
            title: d.title.clone(),
        })
        .collect();
    let id = stage_put(Staged::Generic(docs))?;
    Ok(GenericPreview {
        preview_id: id,
        doc_count: previews.len(),
        docs: previews,
    })
}

/// Ein Dokument beim Commit (Titel ist vom Nutzer editierbar).
#[derive(Debug, Deserialize)]
pub struct GenericDocCommit {
    pub doc_id: usize,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericCommitResult {
    pub note_count: usize,
}

/// Kern des generischen Commits: eine Notiz je ausgewähltem Dokument, in
/// EINER Transaktion (Rollback bei Fehlern). `tag_ids` sind die vom Nutzer
/// gewählten Tags (IDs); unbekannte IDs werden abgelehnt, bevor Notizen
/// entstehen.
pub(crate) fn generic_commit_core(
    conn: &mut rusqlite::Connection,
    preview_id: &str,
    docs: &[GenericDocCommit],
    tag_ids: &[String],
) -> Result<GenericCommitResult, AppError> {
    if docs.is_empty() {
        return Err(invalid("Kein Dokument ausgewählt.".into()));
    }
    let staged = stage_take(preview_id, STAGE_TTL)?;
    let Staged::Generic(staged_docs) = staged else {
        return Err(invalid(
            "Diese Vorschau gehört nicht zum EPUB-Import.".into(),
        ));
    };
    let tx = conn.transaction()?;
    // Gewählte Tags validieren (klare Meldung statt FK-Abbruch) und
    // Duplikate entfernen; Reihenfolge bleibt erhalten.
    let mut resolved_tags: Vec<String> = Vec::new();
    for id in tag_ids {
        if resolved_tags.contains(id) {
            continue;
        }
        let exists: Option<String> = tx
            .query_row(
                "SELECT id FROM tags WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Err(invalid(format!(
                "Ein gewähltes Tag existiert nicht mehr (ID {id})."
            )));
        }
        resolved_tags.push(id.clone());
    }
    let mut note_count = 0usize;
    for sel in docs {
        let Some(d) = staged_docs.iter().find(|d| d.doc_id == sel.doc_id) else {
            return Err(invalid(format!(
                "Dokument {} ist in dieser Vorschau nicht enthalten.",
                sel.doc_id
            )));
        };
        let title = sel.title.trim();
        if title.is_empty() {
            return Err(invalid(format!(
                "Der Titel für Dokument {} darf nicht leer sein.",
                d.doc_id
            )));
        }
        let input = NoteCreateInput {
            title: title.to_string(),
            body_json: d.body_json.clone(),
            // Quelle bleibt "manual": ein eigener Typ "epub" würde eine
            // Migration der notes-Tabelle (CHECK-Constraint) brauchen —
            // bisher ohne funktionalen Nutzen (Spec verlangt kein Herkunfts-
            // feld für den generischen Import).
            source_kind: Some("manual".to_string()),
            tags: if resolved_tags.is_empty() {
                None
            } else {
                Some(resolved_tags.clone())
            },
        };
        create_note_in_tx(&tx, input)?;
        note_count += 1;
    }
    tx.commit()?;
    Ok(GenericCommitResult { note_count })
}

#[tauri::command]
pub async fn generic_import_preview(
    app: tauri::AppHandle,
    path: String,
) -> Result<GenericPreview, AppError> {
    let resolved = crate::uri_bridge::resolve_input_path(&app, &path)?;
    let bytes = read_epub_file(&resolved.to_string_lossy())?;
    generic_preview_core(&bytes)
}

#[tauri::command]
pub fn generic_import_commit(
    app: tauri::AppHandle,
    db: tauri::State<Db>,
    preview_id: String,
    docs: Vec<GenericDocCommit>,
    tag_ids: Option<Vec<String>>,
) -> Result<GenericCommitResult, AppError> {
    let mut conn = db.0.lock().map_err(|_| AppError::Locked)?;
    let result = generic_commit_core(
        &mut conn,
        &preview_id,
        &docs,
        &tag_ids.unwrap_or_default(),
    )?;
    crate::uri_bridge::clean_import_cache(&app);
    Ok(result)
}

// ---------------------------------------------------------------------------
// Tests (synthetische EPUBs, keine echten Publikationsinhalte)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;
    use zip::write::{FileOptions, ZipWriter};

    /// Baut ein minimales EPUB-Archiv aus den angegebenen Einträgen.
    fn build_epub(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut cursor);
            let opts: FileOptions<'_, ()> = FileOptions::default();
            for (name, content) in entries {
                zip.start_file(*name, opts).unwrap();
                zip.write_all(content.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn container_xml(opf_path: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendcontainer:1"><rootfiles><rootfile full-path="{opf_path}" media-type="application/oebps-package+xml"/></rootfiles></container>"#
        )
    }

    /// Minimal-OPF mit Manifest + Spine über die übergebenen hrefs.
    fn opf_xml(items: &[(&str, &str, &str)]) -> String {
        let mut manifest = String::new();
        let mut spine = String::new();
        for (id, href, media) in items {
            manifest.push_str(&format!(
                r#"<item id="{id}" href="{href}" media-type="{media}"/>"#
            ));
            if *media == "application/xhtml+xml" {
                spine.push_str(&format!(r#"<itemref idref="{id}"/>"#));
            }
        }
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Testausgabe</dc:title><dc:language>de</dc:language><dc:date>2024-05-01</dc:date></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
        )
    }

    fn xhtml(body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Test</title></head><body>{body}</body></html>"#
        )
    }

    /// Synthetische Voll-NWT: ein Dokument je Buch, alle Kapitel mit
    /// 3 Versen. Nutzt den Katalog aus books.rs (keine Publikationsdaten).
    fn synthetic_full_nwt() -> Vec<u8> {
        let mut items: Vec<(String, String, String)> = Vec::new();
        let mut entries: Vec<(String, String)> = Vec::new();
        for b in books::BOOKS.iter() {
            let mut body = format!("<h1>{}</h1>", b.name);
            for c in 1..=b.chapters {
                for v in 1..=3 {
                    body.push_str(&format!(
                        r#"<p id="chapter{c}_verse{v}">Vers {v} von Kapitel {c} in {}.</p>"#,
                        b.name
                    ));
                }
            }
            // Dateiname „NN_Kürzel“: strip_leading_number_group trennt die
            // Buchnummer ab, das Kürzel selbst ist immer ein Alias.
            let href = format!("text/{:02}_{}.xhtml", b.number, b.abbrev.to_ascii_lowercase());
            items.push((
                format!("chap{}", b.number),
                href.clone(),
                "application/xhtml+xml".into(),
            ));
            // Archivpfad = OPF-Verzeichnis + href (resolve_href).
            entries.push((format!("OEBPS/{href}"), xhtml(&body)));
        }
        let opf = opf_xml_from_items(&items);
        let mut all = vec![
            ("META-INF/container.xml".to_string(), container_xml("OEBPS/content.opf")),
            ("OEBPS/content.opf".to_string(), opf),
        ];
        all.extend(entries);
        build_epub_entries(&all)
    }

    fn opf_xml_from_items(items: &[(String, String, String)]) -> String {
        let mut manifest = String::new();
        let mut spine = String::new();
        for (id, href, media) in items {
            manifest.push_str(&format!(
                r#"<item id="{id}" href="{href}" media-type="{media}"/>"#
            ));
            spine.push_str(&format!(r#"<itemref idref="{id}"/>"#));
        }
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Synthetische NWT</dc:title><dc:language>de</dc:language><dc:date>2024</dc:date></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
        )
    }

    fn build_epub_entries(entries: &[(String, String)]) -> Vec<u8> {
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut cursor);
            let opts: FileOptions<'_, ()> = FileOptions::default();
            for (name, content) in entries {
                zip.start_file(name.as_str(), opts).unwrap();
                zip.write_all(content.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn mem_conn() -> rusqlite::Connection {
        let db = crate::db::Db::open_in_memory().unwrap();
        db.0.into_inner().unwrap()
    }

    // -- Anker-Parsing ------------------------------------------------------

    #[test]
    fn anchor_parses_variants() {
        assert_eq!(parse_chapter_verse_anchor("chapter12_verse34"), Some((12, 34)));
        assert_eq!(parse_chapter_verse_anchor("Chapter1_Verse2"), Some((1, 2)));
        assert_eq!(parse_chapter_verse_anchor("chapter1verse5"), Some((1, 5)));
        assert_eq!(parse_chapter_verse_anchor("CHAPTER3_VERSE7-extra"), Some((3, 7)));
        assert_eq!(parse_chapter_verse_anchor("keine-anker"), None);
        assert_eq!(parse_chapter_verse_anchor("chapter0_verse1"), None);
        assert_eq!(parse_chapter_verse_anchor("chapter5_verseno"), None);
    }

    #[test]
    fn detect_book_from_filename_and_title() {
        let src1 = xhtml(r#"<h1>1. Mose</h1><p id="chapter1_verse1">Text</p>"#);
        let doc = Document::parse(&src1).unwrap();
        assert_eq!(detect_book(&doc, "1mo001"), Some(1));
        let src2 = xhtml(r#"<h1>Römer</h1>"#);
        let doc2 = Document::parse(&src2).unwrap();
        assert_eq!(detect_book(&doc2, "irgendwas"), Some(45));
        let src3 = xhtml(r#"<p>Kein Buch</p>"#);
        let doc3 = Document::parse(&src3).unwrap();
        assert_eq!(detect_book(&doc3, "cover"), None);
    }

    // -- Vers-Sammlung und Bereinigung -------------------------------------

    #[test]
    fn collector_joins_paragraphs_and_skips_noise() {
        let src = xhtml(
            r#"
            <div>
              <p id="chapter1_verse1">Erster Teil
                zweiter Absatz</p>
              <p class="pagenum">42</p>
              <p>42</p>
              <sup class="footnote">Fußnotentext</sup>
              <nav>Inhaltsverzeichnis</nav>
              <p id="chapter1_verse2">Zweiter Vers</p>
            </div>"#,
        );
        let doc = Document::parse(&src).unwrap();
        let mut collector = VerseCollector::new();
        collector.collect(doc.root_element());
        let verses = collector.finish();
        assert_eq!(verses.len(), 2);
        assert_eq!(verses[0], (1, 1, "Erster Teil zweiter Absatz".into()));
        assert_eq!(verses[1], (1, 2, "Zweiter Vers".into()));
    }

    #[test]
    fn collector_ignores_anchor_without_text() {
        // Leerer Vers-Anker (z. B. Kapiteltitel-Platzhalter) erzeugt keinen Vers.
        let src = xhtml(r#"<h1>Kapitelüberschrift</h1><p id="chapter1_verse1"></p>"#);
        let doc = Document::parse(&src).unwrap();
        let mut collector = VerseCollector::new();
        collector.collect(doc.root_element());
        let verses = collector.finish();
        assert!(verses.is_empty());
    }

    // -- NWT-Vorschau und -Commit ------------------------------------------

    #[test]
    fn nwt_preview_needs_66_books() {
        // Nur ein Buch im EPUB → harte Ablehnung.
        let bytes = build_epub(&[
            ("META-INF/container.xml", &container_xml("content.opf")),
            ("content.opf", &opf_xml(&[("c1", "gen.xhtml", "application/xhtml+xml")])),
            (
                "gen.xhtml",
                &xhtml(
                    r#"<h1>1. Mose</h1><p id="chapter1_verse1">a</p><p id="chapter1_verse2">b</p>"#,
                ),
            ),
        ]);
        let conn = mem_conn();
        let err = nwt_preview_core(&conn, &bytes).unwrap_err();
        assert!(err.to_string().contains("66 Bücher"));
    }

    #[test]
    fn nwt_full_synthetic_passes_and_commits() {
        let bytes = synthetic_full_nwt();
        let mut conn = mem_conn();
        let preview = nwt_preview_core(&conn, &bytes).unwrap();
        assert_eq!(preview.book_count, 66);
        assert_eq!(preview.chapter_count, 1189);
        assert_eq!(preview.verse_count, 1189 * 3);
        assert_eq!(preview.title.as_deref(), Some("Synthetische NWT"));
        assert_eq!(preview.language.as_deref(), Some("de"));
        assert_eq!(preview.year.as_deref(), Some("2024"));
        assert!(!preview.existing_bible);

        // Vorschau schreibt nichts.
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM bible_verses", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);

        let result = nwt_commit_core(&mut conn, &preview.preview_id).unwrap();
        assert_eq!(result.verse_count, 1189 * 3);
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM bible_verses", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1189 * 3);

        // Commit verbraucht die Vorschau (zweiter Versuch schlägt fehl).
        let err = nwt_commit_core(&mut conn, &preview.preview_id).unwrap_err();
        assert!(err.to_string().contains("abgelaufen"));
    }

    #[test]
    fn nwt_commit_replaces_existing_verses() {
        let mut conn = mem_conn();
        // Alter Stand: ein Vers.
        conn.execute(
            "INSERT INTO bible_verses (book, chapter, verse, text, text_fold) VALUES (1, 1, 1, 'alter Text', 'alter text')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO bible_meta (key, value) VALUES ('imported_at', '2000-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        let preview = nwt_preview_core(&conn, &synthetic_full_nwt()).unwrap();
        assert!(preview.existing_bible);
        nwt_commit_core(&mut conn, &preview.preview_id).unwrap();

        let old: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM bible_verses WHERE text = 'alter Text'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(old, 0);
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM bible_verses", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total, 1189 * 3);
    }

    #[test]
    fn nwt_preview_rejects_missing_book() {
        // Ein Buch fehlt komplett (Nummer 65 wird übersprungen) → Ablehnung.
        let mut items: Vec<(String, String, String)> = Vec::new();
        let mut entries: Vec<(String, String)> = Vec::new();
        for b in books::BOOKS.iter() {
            if b.number == 65 {
                continue;
            }
            let mut body = format!("<h1>{}</h1>", b.name);
            for c in 1..=b.chapters {
                for v in 1..=3 {
                    body.push_str(&format!(
                        r#"<p id="chapter{c}_verse{v}">x</p>"#
                    ));
                }
            }
            let href = format!("text/{:02}.xhtml", b.number);
            items.push((format!("chap{}", b.number), href.clone(), "application/xhtml+xml".into()));
            // Archivpfad = OPF-Verzeichnis + href (resolve_href).
            entries.push((format!("OEBPS/{href}"), xhtml(&body)));
        }
        let opf = opf_xml_from_items(&items);
        let mut all = vec![
            ("META-INF/container.xml".to_string(), container_xml("OEBPS/content.opf")),
            ("OEBPS/content.opf".to_string(), opf),
        ];
        all.extend(entries);
        let bytes = build_epub_entries(&all);
        let conn = mem_conn();
        let err = nwt_preview_core(&conn, &bytes).unwrap_err();
        assert!(err.to_string().contains("66 Bücher"), "Fehlertext: {err}");
    }

    // -- MWB-Parser ---------------------------------------------------------

    fn mwb_epub() -> Vec<u8> {
        let week3 = xhtml(
            r#"<h1>Woche 3 — Gideon</h1><p>Erster Abschnitt.</p><p>Zweiter Abschnitt.</p>"#,
        );
        let week1 = xhtml(
            r#"<h1>Woche 1 — Introduction</h1><p>Nur ein Absatz.</p>"#,
        );
        let noise = xhtml(r#"<p>Woche 99?</p><p>Das ist nur ein Hinweis ohne Wochen-Struktur.</p>"#);
        let extracted =
            xhtml(r#"<h1>week 3-extracted</h1><p>Ableite-Seite, muss ignoriert werden.</p>"#);
        build_epub(&[
            ("META-INF/container.xml", &container_xml("OEBPS/content.opf")),
            (
                "OEBPS/content.opf",
                // hrefs sind relativ zum OPF-Verzeichnis OEBPS/.
                &opf_xml(&[
                    ("w1", "week1.xhtml", "application/xhtml+xml"),
                    ("w3", "week3.xhtml", "application/xhtml+xml"),
                    ("noise", "info.xhtml", "application/xhtml+xml"),
                    ("ex", "week3-extracted.xhtml", "application/xhtml+xml"),
                    ("img", "cover.jpg", "image/jpeg"),
                    ("css", "style.css", "text/css"),
                ]),
            ),
            ("OEBPS/week1.xhtml", &week1),
            ("OEBPS/week3.xhtml", &week3),
            ("OEBPS/info.xhtml", &noise),
            ("OEBPS/week3-extracted.xhtml", &extracted),
            ("OEBPS/cover.jpg", "nicht ein Bild, aber egal"),
            ("OEBPS/style.css", "body { margin: 0; }"),
        ])
    }

    #[test]
    fn mwb_detects_weeks_and_ignores_noise() {
        let conn = mem_conn();
        let preview = mwb_preview_core(&conn, &mwb_epub()).unwrap();
        // week1, week3 erkannt; info.xhtml hat „Woche 99?“ im Fließtext
        // (keine Überschrift) → keine Woche; extracted ignoriert.
        assert_eq!(preview.week_count, 2);
        assert_eq!(preview.weeks[0].week_id, 1);
        assert_eq!(preview.weeks[1].week_id, 3);
        assert!(preview.weeks[0].title.contains("Woche 1"));
    }

    /// Synthetische EPUB-Seite mit eigenem Dokumenttitel (Range-Wochen
    /// tragen ihre Range im `<title>`).
    fn xhtml_titled(title: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title></head><body>{body}</body></html>"#
        )
    }

    /// Synthetisches Arbeitsheft in Kapitel-Struktur mit Datums-Range-
    /// Überschriften (ohne „Woche N"): Einleitung und Sonderseite werden
    /// nicht als Woche gewertet, monatsübergreifende Range ohne Leerzeichen
    /// und `-extracted`-Seiten korrekt behandelt. Nur generische Daten —
    /// keine Publikationsinhalte.
    fn mwb_date_range_epub() -> Vec<u8> {
        let intro = xhtml_titled(
            "Arbeitsheft, Juni–Juli 2027",
            r#"<h1>Arbeitsheft, Juni–Juli 2027</h1><p>Einleitung ohne Range.</p>"#,
        );
        let week_a = xhtml_titled(
            "3.-9. Juni",
            r#"<h1>3.-9. JUNI</h1><p>Erster Abschnitt.</p><p>Zweiter Abschnitt.</p>"#,
        );
        let week_b = xhtml_titled(
            "28. Juni–4. Juli",
            r#"<h1>28. JUNI–4. JULI</h1><p>Nur ein Absatz.</p>"#,
        );
        let special = xhtml_titled(
            "Programm für eine Sonderveranstaltung",
            r#"<h1>Programm für eine Sonderveranstaltung</h1><p>Keine Range im Titel.</p>"#,
        );
        let extracted = xhtml_titled(
            "3.-9. Juni",
            r#"<h1>3.-9. JUNI</h1><p>Ableite-Seite, muss ignoriert werden.</p>"#,
        );
        build_epub(&[
            ("META-INF/container.xml", &container_xml("OEBPS/content.opf")),
            (
                "OEBPS/content.opf",
                // Kapitel-Dateinamen wie bei echten Arbeitsheften: keine
                // „week/woche/kw"-Präfixe, die Erkennung läuft über die
                // Überschrift.
                &opf_xml(&[
                    ("intro", "202706080.xhtml", "application/xhtml+xml"),
                    ("a", "202706081.xhtml", "application/xhtml+xml"),
                    ("b", "202706082.xhtml", "application/xhtml+xml"),
                    ("special", "202706083.xhtml", "application/xhtml+xml"),
                    ("ex", "202706081-extracted.xhtml", "application/xhtml+xml"),
                ]),
            ),
            ("OEBPS/202706080.xhtml", &intro),
            ("OEBPS/202706081.xhtml", &week_a),
            ("OEBPS/202706082.xhtml", &week_b),
            ("OEBPS/202706083.xhtml", &special),
            ("OEBPS/202706081-extracted.xhtml", &extracted),
        ])
    }

    #[test]
    fn mwb_detects_date_range_weeks() {
        let conn = mem_conn();
        let preview = mwb_preview_core(&conn, &mwb_date_range_epub()).unwrap();
        // Einleitung + Sonderseite haben keine Range; extracted ignoriert.
        // IDs laufen über die Dokumentreihenfolge, Titel stehen in
        // gemischter Schreibweise aus dem <title> (nicht Versalien).
        assert_eq!(preview.week_count, 2);
        assert_eq!(preview.weeks[0].week_id, 1);
        assert_eq!(preview.weeks[0].title, "3.-9. Juni");
        assert_eq!(preview.weeks[1].week_id, 2);
        assert_eq!(preview.weeks[1].title, "28. Juni–4. Juli");
    }

    #[test]
    fn date_range_detection_boundaries() {
        // Positiv: Range mit Bindestrich, mit Gedankenstrich, in Versalien.
        assert!(is_date_range_week("4.-10. Januar"));
        assert!(is_date_range_week("29. März–4. April"));
        assert!(is_date_range_week("22.-28. FEBRUAR"));
        // Negativ: Monatsnamen nur im Fließtext-Titel, Sonderseite,
        // Nummerntext ohne Range.
        assert!(!is_date_range_week("Arbeitsheft, Januar–Februar 2027"));
        assert!(!is_date_range_week("Programm für eine Sonderveranstaltung 2027"));
        assert!(!is_date_range_week("Woche 3 — Gideon"));
        assert!(!is_date_range_week("Test"));
    }

    /// Synthetische Woche mit Rich-Formatierung: Überschriften, fett/kursiv/
    /// unterstrichen, Listen (inkl. verschachtelt), Bibelstelle als
    /// `noteref`-Anker, Antwort-Feld, Bild und Fußnote. Nur generische
    /// Daten — keine Publikationsinhalte.
    fn mwb_rich_week_xhtml() -> String {
        // Eigenes Wrapper-Element: deklariert das `epub`-Namespace (wie echte
        // Arbeitshefte), damit `epub:type`-Attribute gültiges XHTML sind.
        format!(
            r##"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Woche 4</title></head><body>{body}</body></html>"##,
            body = r##"<h1>Woche 4 — Test</h1>
<h2>Erster Abschnitt</h2>
<p>Ein <strong>fetter</strong> und ein <em>kursiver</em> Text mit
<u>Unterstrichenem</u>.</p>
<p>Bibelstelle: <a epub:type="noteref" href="#citation1">Hes 35:12, 13</a> zum Nachlesen.</p>
<ul class="du-listStyleType--none">
  <li><p>Erster Punkt</p></li>
  <li><p>Zweiter Punkt mit <strong>Markierung</strong></p>
    <ul><li><p>verschachtelt</p></li></ul>
  </li>
</ul>
<ol><li><p>Nummer eins</p></li></ol>
<blockquote><p>Zitattext</p></blockquote>
<div class="gen-field"><div class="label">Deine Antwort</div><div class="textarea">Antwortfreifeld, darf nicht importiert werden.</div></div>
<figure><img src="bild.jpg"/><figcaption>Bildunterschrift</figcaption></figure>
<aside epub:type="footnote">Fußnote mit Quellenangabe, entfällt.</aside>"##
        )
    }

    fn mwb_rich_epub() -> Vec<u8> {
        let week4 = mwb_rich_week_xhtml();
        build_epub(&[
            ("META-INF/container.xml", &container_xml("OEBPS/content.opf")),
            (
                "OEBPS/content.opf",
                &opf_xml(&[("w4", "week4.xhtml", "application/xhtml+xml")]),
            ),
            ("OEBPS/week4.xhtml", &week4),
        ])
    }

    #[test]
    fn mwb_preserves_rich_formatting() {
        let structure = epub_structure(&mwb_rich_epub()).unwrap();
        let weeks = parse_mwb(&structure).unwrap();
        assert_eq!(weeks.len(), 1);
        let body = &weeks[0].body_json;
        assert_eq!(body["type"], "doc");
        let blocks = body["content"].as_array().unwrap();

        // h1/h2 → heading-Knoten mit level.
        assert_eq!(blocks[0]["type"], "heading");
        assert_eq!(blocks[0]["attrs"]["level"], 1);
        assert_eq!(blocks[1]["type"], "heading");
        assert_eq!(blocks[1]["attrs"]["level"], 2);

        // Absatz mit strong/em/underline-Marks; Whitespace zwischen den
        // Runs bleibt erhalten (Ränder werden am Blockrand geglättet).
        let para = &blocks[2];
        assert_eq!(para["type"], "paragraph");
        let runs = para["content"].as_array().unwrap();
        assert_eq!(runs[0]["text"].as_str().unwrap().trim(), "Ein");
        assert!(runs[0].get("marks").is_none());
        assert_eq!(runs[1]["text"], "fetter");
        assert_eq!(runs[1]["marks"][0]["type"], "strong");
        assert!(runs.iter().any(|r| r["marks"][0]["type"] == "em"));
        assert!(runs.iter().any(|r| r["marks"][0]["type"] == "underline"));
        // Der Zeilenumbruch zwischen „mit" und „Unterstrichenem" wurde zu
        // einem Leerzeichen.
        assert!(runs[4]["text"].as_str().unwrap().contains("mit"));

        // Bibelstelle (noteref-Anker) bleibt als Klartext erhalten.
        let flat = serde_json::to_string(body).unwrap();
        assert!(flat.contains("Hes 35:12, 13"));

        // Aufzählungsliste mit verschachtelter Liste im zweiten Item.
        let list_idx = blocks
            .iter()
            .position(|b| b["type"] == "bullet_list")
            .unwrap();
        let item = &blocks[list_idx]["content"][1];
        assert_eq!(item["type"], "list_item");
        assert_eq!(item["content"][0]["type"], "paragraph");
        assert_eq!(item["content"][1]["type"], "bullet_list");
        // Nummerierte Liste und Zitat sind enthalten.
        assert!(blocks.iter().any(|b| b["type"] == "ordered_list"));
        assert!(blocks.iter().any(|b| b["type"] == "blockquote"));

        // Antwort-Feld, Bild/Fußzeile und Fußnote entfallen.
        assert!(!flat.contains("Deine Antwort"));
        assert!(!flat.contains("Antwortfreifeld"));
        assert!(!flat.contains("Bildunterschrift"));
        assert!(!flat.contains("Fußnote mit Quellenangabe"));
        assert!(!flat.contains("bild.jpg"));
    }

    #[test]
    fn mwb_rich_body_is_searchable() {
        // Der Suchindex (extract_body_text) erfasst den Rich-Text: Marks
        // und Listeninhalte fließen durch, Antwort-Felder nicht.
        let mut conn = mem_conn();
        let preview = mwb_preview_core(&conn, &mwb_rich_epub()).unwrap();
        let weeks = vec![MwbWeekCommit {
            week_id: 4,
            title: "Woche 4 — Test".into(),
        }];
        mwb_commit_core(&mut conn, &preview.preview_id, &weeks).unwrap();
        let body_text: String = conn
            .prepare("SELECT body_text FROM notes")
            .unwrap()
            .query_row([], |r| r.get(0))
            .unwrap();
        assert!(body_text.contains("fetter"));
        assert!(body_text.contains("Hes 35:12, 13"));
        assert!(body_text.contains("Erster Punkt"));
        assert!(body_text.contains("verschachtelt"));
        assert!(!body_text.contains("Deine Antwort"));
        assert!(!body_text.contains("Fußnote mit Quellenangabe"));
    }

    #[test]
    fn mwb_commit_creates_workbook_notes_with_editable_title() {
        let mut conn = mem_conn();
        let preview = mwb_preview_core(&conn, &mwb_epub()).unwrap();
        let weeks = vec![
            MwbWeekCommit { week_id: 1, title: "Mein Wochen-Titel".into() },
            MwbWeekCommit { week_id: 3, title: "Gideon — Woche 3".into() },
        ];
        let result = mwb_commit_core(&mut conn, &preview.preview_id, &weeks).unwrap();
        assert_eq!(result.note_count, 2);
        // Beide Notizen tragen das Tag „Arbeitsheft" (Kategorien sind
        // normale Tags — keine eigene Spalte mehr).
        let notes: Vec<(String, String, String)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT n.title, n.source_kind, t.name
                     FROM notes n
                     JOIN note_tags nt ON nt.note_id = n.id
                     JOIN tags t ON t.id = nt.tag_id
                     ORDER BY n.title",
                )
                .unwrap();
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].1, "workbook");
        assert!(notes.iter().all(|(_, _, tag)| tag == "Arbeitsheft"));
        // Editierbarer Titel wurde übernommen.
        assert!(notes.iter().any(|(t, _, _)| t == "Gideon — Woche 3"));
        assert!(notes.iter().any(|(t, _, _)| t == "Mein Wochen-Titel"));
        // Kein leerer Titel möglich.
        let bad = vec![MwbWeekCommit { week_id: 1, title: "   ".into() }];
        let mut conn2 = mem_conn();
        let preview2 = mwb_preview_core(&conn2, &mwb_epub()).unwrap();
        let err = mwb_commit_core(&mut conn2, &preview2.preview_id, &bad).unwrap_err();
        assert!(err.to_string().contains("leer"));
    }

    #[test]
    fn mwb_preview_flags_existing_weeks_and_commit_skips_them() {
        // Issue #13: zweiter Import desselben Arbeitshefts. Die Vorschau
        // markiert vorhandene Wochen (`exists`), der Commit legt sie
        // nicht doppelt an — auch wenn sie trotzdem ausgewählt werden.
        let mut conn = mem_conn();
        let preview1 = mwb_preview_core(&conn, &mwb_epub()).unwrap();
        assert!(preview1.weeks.iter().all(|w| !w.exists));
        let first = vec![MwbWeekCommit {
            week_id: 1,
            title: preview1.weeks[0].title.clone(),
        }];
        mwb_commit_core(&mut conn, &preview1.preview_id, &first).unwrap();

        // Zweite Vorschau: Woche 1 existiert schon, Woche 3 nicht.
        let preview2 = mwb_preview_core(&conn, &mwb_epub()).unwrap();
        assert!(preview2.weeks[0].exists);
        assert!(!preview2.weeks[1].exists);

        // Beide Wochen auswählen: die vorhandene wird übersprungen.
        let again = vec![
            MwbWeekCommit {
                week_id: 1,
                title: preview2.weeks[0].title.clone(),
            },
            MwbWeekCommit {
                week_id: 3,
                title: preview2.weeks[1].title.clone(),
            },
        ];
        let result = mwb_commit_core(&mut conn, &preview2.preview_id, &again).unwrap();
        assert_eq!(result.note_count, 1); // nur Woche 3 neu angelegt
        let workbook_notes: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM notes WHERE source_kind = 'workbook'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(workbook_notes, 2);
    }

    #[test]
    fn mwb_commit_recreates_workbook_tag_if_deleted() {
        // Selbstheilung: wurde das Tag „Arbeitsheft" gelöscht, legt der
        // Commit es beim nächsten Import automatisch wieder an.
        let mut conn = mem_conn();
        conn.execute("DELETE FROM tags WHERE name = 'Arbeitsheft'", [])
            .unwrap();
        let preview = mwb_preview_core(&conn, &mwb_epub()).unwrap();
        let weeks = vec![MwbWeekCommit { week_id: 1, title: "Woche 1".into() }];
        mwb_commit_core(&mut conn, &preview.preview_id, &weeks).unwrap();
        let tagged: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM notes n
                 JOIN note_tags nt ON nt.note_id = n.id
                 JOIN tags t ON t.id = nt.tag_id
                 WHERE t.name = 'Arbeitsheft'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(tagged, 1);
    }

    #[test]
    fn mwb_commit_without_selection_fails() {
        let mut conn = mem_conn();
        let preview = mwb_preview_core(&conn, &mwb_epub()).unwrap();
        let err = mwb_commit_core(&mut conn, &preview.preview_id, &[]).unwrap_err();
        assert!(err.to_string().contains("Keine Woche"));
    }

    // -- Generischer EPUB-Import (Task 6.2/6.3) ------------------------------

    /// OPF mit `properties`-Attributen pro Manifest-Eintrag (id, href,
    /// media-type, properties); der Spine-relevanten XHTML-Einträge wegen
    /// wird alles in den Spine aufgenommen (Ausfilterung macht der Parser).
    fn opf_xml_with_props(items: &[(&str, &str, &str, &str)]) -> String {
        let mut manifest = String::new();
        let mut spine = String::new();
        for (id, href, media, props) in items {
            let props_attr = if props.is_empty() {
                String::new()
            } else {
                format!(r#" properties="{props}""#)
            };
            manifest.push_str(&format!(
                r#"<item id="{id}" href="{href}" media-type="{media}"{props_attr}/>"#
            ));
            spine.push_str(&format!(r#"<itemref idref="{id}"/>"#));
        }
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Testausgabe</dc:title><dc:language>de</dc:language><dc:date>2024-05-01</dc:date></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
        )
    }

    /// Synthetisches „Buch" mit drei inhaltlichen Dokumenten — eines mit
    /// Überschrift (h1), eines ohne Überschrift aber eigenem `<title>`,
    /// eines ganz ohne Kopf-Informationen (Titel aus dem Fließtext) — plus
    /// Navigation, Deckblatt, leerer Seite und `-extracted`-Ableiter. Nur
    /// die drei Inhaltsdokumente dürfen ergeben werden. Nur generische
    /// Daten.
    fn generic_epub() -> Vec<u8> {
        let ch1 = xhtml(
            r#"<h1>Introduction</h1><p>Text mit <strong>fett</strong> und Kursivtext.</p><ul><li>Erster Punkt</li><li>Zweiter Punkt</li></ul>"#,
        );
        let ch2 = xhtml_titled(
            "Weite des Meeres",
            r#"<p>Ein Absatz ohne Überschrift.</p>"#,
        );
        // Ohne Überschrift und ohne <title>: der erste Fließtext wird Titel.
        let ch3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><head></head><body><p>Erster Absatz als Titel.</p></body></html>"#
            .to_string();
        let nav = xhtml(r#"<nav><ul><li>Introduction</li></ul></nav>"#);
        let cover = xhtml(r#"<h1>Deckblatt</h1><p>Nur ein Hinweis.</p>"#);
        let empty = xhtml(r#"<footer><p>Fußzeile ohne Inhalt</p></footer>"#);
        let extracted = xhtml(r#"<h1>Introduction (extracted)</h1><p>Ableiter.</p>"#);
        build_epub(&[
            ("META-INF/container.xml", &container_xml("OEBPS/content.opf")),
            (
                "OEBPS/content.opf",
                &opf_xml_with_props(&[
                    ("nav", "nav.xhtml", "application/xhtml+xml", "nav"),
                    ("cover", "cover.xhtml", "application/xhtml+xml", "cover"),
                    ("ch1", "ch1.xhtml", "application/xhtml+xml", ""),
                    ("ch2", "ch2.xhtml", "application/xhtml+xml", ""),
                    ("ch3", "ch3.xhtml", "application/xhtml+xml", ""),
                    ("empty", "empty.xhtml", "application/xhtml+xml", ""),
                    ("ex", "ch1-extracted.xhtml", "application/xhtml+xml", ""),
                    ("img", "cover.jpg", "image/jpeg", ""),
                ]),
            ),
            ("OEBPS/nav.xhtml", &nav),
            ("OEBPS/cover.xhtml", &cover),
            ("OEBPS/ch1.xhtml", &ch1),
            ("OEBPS/ch2.xhtml", &ch2),
            ("OEBPS/ch3.xhtml", &ch3),
            ("OEBPS/empty.xhtml", &empty),
            ("OEBPS/ch1-extracted.xhtml", &extracted),
            ("OEBPS/cover.jpg", "nicht ein Bild, aber egal"),
        ])
    }

    #[test]
    fn generic_preview_lists_only_content_docs() {
        let preview = generic_preview_core(&generic_epub()).unwrap();
        // Navigation, Deckblatt, leere Seite und Ableiter entfallen;
        // Lesereihenfolge bleibt erhalten, IDs laufen fortlaufend.
        assert_eq!(preview.doc_count, 3);
        assert_eq!(preview.docs[0].doc_id, 1);
        // Quelle 1: Überschrift (h1) gewinnt.
        assert_eq!(preview.docs[0].title, "Introduction");
        // Quelle 2: ohne Überschrift der Dokumenttitel (<title>).
        assert_eq!(preview.docs[1].doc_id, 2);
        assert_eq!(preview.docs[1].title, "Weite des Meeres");
        // Quelle 3: ganz ohne Kopf-Informationen der erste Fließtext.
        assert_eq!(preview.docs[2].doc_id, 3);
        assert_eq!(preview.docs[2].title, "Erster Absatz als Titel.");
    }

    #[test]
    fn generic_commit_keeps_formatting_and_applies_chosen_tags() {
        let mut conn = mem_conn();
        let bibliothek = get_or_create_tag(&conn, "Bibliothek").unwrap();
        let preview = generic_preview_core(&generic_epub()).unwrap();
        let docs = vec![
            GenericDocCommit { doc_id: 1, title: "Introduction".into() },
            GenericDocCommit { doc_id: 2, title: "Mein Kapitel-Titel".into() },
        ];
        let result =
            generic_commit_core(&mut conn, &preview.preview_id, &docs, &[bibliothek.id.clone()])
                .unwrap();
        assert_eq!(result.note_count, 2);
        // Beide Notizen tragen das gewählte Tag „Bibliothek" …
        let tagged: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM note_tags nt JOIN tags t ON t.id = nt.tag_id WHERE t.name = 'Bibliothek'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(tagged, 2);
        // … und die Formatierung ist erhalten: fette Runs und Liste.
        let body: String = conn
            .query_row(
                "SELECT body_json FROM notes WHERE title = 'Introduction'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let flat = json.to_string();
        assert!(flat.contains(r#""type":"strong""#) || flat.contains(r#""type": "strong""#));
        assert!(flat.contains("bullet_list") && flat.contains("list_item"));
        assert!(flat.contains("fett") && flat.contains("Erster Punkt"));
        // Editierbarer Titel wurde übernommen.
        let titles: Vec<String> = {
            let mut stmt = conn.prepare("SELECT title FROM notes ORDER BY title").unwrap();
            stmt.query_map([], |r| r.get(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        assert_eq!(titles, vec!["Introduction".to_string(), "Mein Kapitel-Titel".to_string()]);
    }

    #[test]
    fn generic_commit_without_tags_creates_untagged_notes() {
        let mut conn = mem_conn();
        let preview = generic_preview_core(&generic_epub()).unwrap();
        let docs = vec![GenericDocCommit { doc_id: 1, title: "Introduction".into() }];
        let result = generic_commit_core(&mut conn, &preview.preview_id, &docs, &[]).unwrap();
        assert_eq!(result.note_count, 1);
        let links: i64 = conn
            .query_row("SELECT COUNT(*) FROM note_tags", [], |r| r.get(0))
            .unwrap();
        assert_eq!(links, 0);
    }

    #[test]
    fn generic_commit_rejects_unknown_tags_and_empty_selection() {
        let mut conn = mem_conn();
        let preview = generic_preview_core(&generic_epub()).unwrap();
        let docs = vec![GenericDocCommit { doc_id: 1, title: "Introduction".into() }];
        let err = generic_commit_core(&mut conn, &preview.preview_id, &docs, &["falsch".into()])
            .unwrap_err();
        assert!(err.to_string().contains("Tag existiert nicht"));
        // Leere Auswahl wird abgelehnt, bevor staged Daten verbraucht werden.
        let err = generic_commit_core(&mut conn, &preview.preview_id, &[], &[]).unwrap_err();
        assert!(err.to_string().contains("Kein Dokument"));
        // Unbekannter Dokument-Tag im Commit: Fehler, keine Notiz.
        let preview2 = generic_preview_core(&generic_epub()).unwrap();
        let bad = vec![GenericDocCommit { doc_id: 99, title: "X".into() }];
        let err = generic_commit_core(&mut conn, &preview2.preview_id, &bad, &[]).unwrap_err();
        assert!(err.to_string().contains("nicht enthalten"));
    }

    #[test]
    fn commit_rejects_wrong_staging_type() {
        // MWB-Vorschau kann nicht als NWT committet werden.
        let mut conn = mem_conn();
        let mwb = mwb_preview_core(&conn, &mwb_epub()).unwrap();
        let err = nwt_commit_core(&mut conn, &mwb.preview_id).unwrap_err();
        assert!(err.to_string().contains("NWT"));
    }

    #[test]
    fn missing_file_is_reported() {
        // Bewusst ohne Publikations-Endung (Content-Regel): die Datei
        // existiert nicht, der Endung fehlt es hier nur zur Veranschaulichung.
        let err = read_epub_file("/definitiv/gibt/es/nicht/band12345").unwrap_err();
        assert!(err.to_string().contains("konnte nicht gelesen werden"));
        let err = read_epub_file("   ").unwrap_err();
        assert!(err.to_string().contains("Kein Dateipfad"));
    }

    #[test]
    fn non_epub_is_reported() {
        let err = nwt_preview_core(&mem_conn(), b"kein zip").unwrap_err();
        assert!(err.to_string().contains("EPUB konnte nicht geöffnet werden"));
    }
}
