//! Export einer einzelnen Notiz in txt, md, doc, rtf und pdf (Issue #18).
//!
//! Der Frontend-Button „Notiz exportieren …“ fragt zuerst das Format und dann
//! den Zielpfad ab (Desktop: Dateisystem-Pfad, Android: `content://`-URI aus
//! dem Systempicker). Der Befehl schreibt die gerenderte Datei direkt — auf
//! Android über die URI-Brücke (Cache-Temp-Datei → `writeFromCache`), wie bei
//! `backup::backup_export`. Markdown wiederverwendet `backup::doc_to_markdown`
//! und `backup::front_matter`; Klartext nutzt `notes::extract_body_text`.

use std::path::Path;

use rusqlite::{params, OptionalExtension};
use serde_json::Value;

use crate::db::Db;
use crate::{backup, notes};
use crate::AppError;

fn invalid(msg: String) -> AppError {
    AppError::InvalidInput(msg)
}

/// Die fünf Exportformate (Issue #18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Txt,
    Md,
    Doc,
    Rtf,
    Pdf,
}

impl ExportFormat {
    /// Tolerantes Parsen (Groß-/Kleinschreibung egal); unbekannte Formate
    /// geben eine deutsche Meldung.
    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "txt" => Ok(Self::Txt),
            "md" => Ok(Self::Md),
            "doc" => Ok(Self::Doc),
            "rtf" => Ok(Self::Rtf),
            "pdf" => Ok(Self::Pdf),
            other => Err(invalid(format!("Unbekanntes Exportformat: „{other}“"))),
        }
    }

    /// Dateiendung ohne Punkt (`cache_temp_path` hängt einen Punkt davor).
    pub fn extension(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Md => "md",
            Self::Doc => "doc",
            Self::Rtf => "rtf",
            Self::Pdf => "pdf",
        }
    }
}

/// Alles, was ein Export aus einer Notiz braucht.
#[derive(Debug)]
pub(crate) struct ExportNote {
    title: String,
    body: Value,
    updated_at: String,
    tags: Vec<String>,
}

/// Liest Titel, Dokument-JSON, Zeitstempel und Kategorie-Namen einer Notiz.
fn load_note(conn: &rusqlite::Connection, note_id: &str) -> Result<ExportNote, AppError> {
    let row = conn
        .query_row(
            "SELECT title, body_json, updated_at FROM notes WHERE id = ?1",
            params![note_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let (title, body_json, updated_at) =
        row.ok_or_else(|| AppError::NotFound(note_id.to_string()))?;
    let body: Value = serde_json::from_str(&body_json).unwrap_or(Value::Null);
    let mut stmt = conn.prepare(
        "SELECT t.name FROM note_tags nt JOIN tags t ON t.id = nt.tag_id
         WHERE nt.note_id = ?1 ORDER BY t.name",
    )?;
    let tags = stmt
        .query_map(params![note_id], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ExportNote {
        title,
        body,
        updated_at,
        tags,
    })
}

/// Rendert die Notiz im gewünschten Format (reine Funktion — die Tests
/// prüfen die Inhalte ohne Datenbank).
pub(crate) fn render_note(
    note: &ExportNote,
    format: ExportFormat,
) -> Result<Vec<u8>, AppError> {
    match format {
        ExportFormat::Txt => Ok(render_txt(note).into_bytes()),
        ExportFormat::Md => {
            let md = format!(
                "{}{}",
                backup::front_matter(&note.title, &note.tags, &note.updated_at),
                backup::doc_to_markdown(&note.body)
            );
            Ok(md.into_bytes())
        }
        ExportFormat::Doc => Ok(render_doc(note).into_bytes()),
        ExportFormat::Rtf => Ok(render_rtf(note).into_bytes()),
        ExportFormat::Pdf => render_pdf(note),
    }
}

/// Klartext: Titel, optional die Schlagwörter, dann der Fließtext (Bibel-
/// stellen als Klartext, Absätze mit Zeilenumbruch getrennt).
fn render_txt(note: &ExportNote) -> String {
    let mut out = String::new();
    out.push_str(note.title.trim_end());
    out.push('\n');
    if !note.tags.is_empty() {
        out.push_str(&format!("Schlagwörter: {}\n", note.tags.join(", ")));
    }
    let body = notes::extract_body_text(&note.body);
    let body = body.trim();
    if !body.is_empty() {
        out.push('\n');
        out.push_str(body);
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------------------
// DOC: Word-kompatibles HTML mit DOC-Endung (offline, ohne OLE2-Binärformat)
// ---------------------------------------------------------------------------

/// HTML-Sonderzeichen escapen.
fn html_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// Word-kompatibles HTML-Dokument: Titel, Schlagwörter, dann der Inhalt mit
/// Überschriften, Listen, Zitaten und Inline-Marks.
fn render_doc(note: &ExportNote) -> String {
    let mut out = String::new();
    out.push_str(
        "<html xmlns:o=\"urn:schemas-microsoft-com:office:office\" \
         xmlns:w=\"urn:schemas-microsoft-com:office:word\">\n<head>\n\
         <meta charset=\"utf-8\">\n",
    );
    out.push_str(&format!("<title>{}</title>\n", html_escape(&note.title)));
    out.push_str(
        "<style>body { font-family: Georgia, serif; line-height: 1.5; } \
         h1, h2, h3, h4, h5, h6 { font-family: Arial, sans-serif; } \
         blockquote { margin-left: 2em; font-style: italic; } \
         .quote-ref { font-style: italic; color: #555555; } \
         ul, ol { margin-left: 1.5em; }</style>\n</head>\n<body>\n",
    );
    out.push_str(&format!("<h1>{}</h1>\n", html_escape(&note.title)));
    if !note.tags.is_empty() {
        out.push_str(&format!(
            "<p><em>Schlagwörter: {}</em></p>\n",
            html_escape(&note.tags.join(", "))
        ));
    }
    out.push_str(&doc_children(&note.body));
    out.push_str("</body>\n</html>\n");
    out
}

/// Kindknoten eines Dokuments (oder eines Listenpunkts) als HTML-Blöcke.
fn doc_children(node: &Value) -> String {
    match node.get("content").and_then(Value::as_array) {
        Some(content) => content.iter().map(doc_block).collect(),
        None => String::new(),
    }
}

/// Ein Einzelknoten als HTML-Block.
fn doc_block(node: &Value) -> String {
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
            let inner = doc_inline_all(&content());
            format!("<h{level}>{inner}</h{level}>\n")
        }
        "paragraph" => {
            let inner = doc_inline_all(&content());
            if inner.trim().is_empty() {
                String::new()
            } else {
                format!("<p>{inner}</p>\n")
            }
        }
        "bibleQuote" => doc_quote(node, true),
        "blockquote" => doc_quote(node, false),
        "bullet_list" => doc_list(node, false),
        "ordered_list" => doc_list(node, true),
        "horizontal_rule" => "<hr>\n".to_string(),
        // Unbekannte Knoten: Kinder durchreichen, sonst nichts.
        _ => content().iter().map(doc_block).collect(),
    }
}

/// Zitatblock mit optionaler Caption (Bibelstelle · Übersetzung).
fn doc_quote(node: &Value, has_caption: bool) -> String {
    let mut out = String::new();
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
            out.push_str(&format!(
                "<p class=\"quote-ref\">{} · {}</p>\n",
                html_escape(reference),
                html_escape(translation)
            ));
        }
    }
    out.push_str("<blockquote>\n");
    for kid in node.get("content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
        if kid.get("type").and_then(Value::as_str) != Some("paragraph") {
            continue;
        }
        let inner = doc_inline_all(
            kid.get("content")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]),
        );
        out.push_str(&format!("<p>{inner}</p>\n"));
    }
    out.push_str("</blockquote>\n");
    out
}

/// Liste (Kugel/Nummer) als HTML; verschachtelte Listen werden verschachtelt.
fn doc_list(node: &Value, ordered: bool) -> String {
    let tag = if ordered { "ol" } else { "ul" };
    let mut out = format!("<{tag}>\n");
    if let Some(items) = node.get("content").and_then(Value::as_array) {
        for (i, item) in items.iter().enumerate() {
            let mut first: Option<String> = None;
            let mut rest = String::new();
            for kid in item
                .get("content")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                match kid.get("type").and_then(Value::as_str).unwrap_or("") {
                    "paragraph" => {
                        let t = doc_inline_all(
                            kid.get("content")
                                .and_then(Value::as_array)
                                .map(Vec::as_slice)
                                .unwrap_or(&[]),
                        );
                        if t.trim().is_empty() {
                            continue;
                        }
                        match &first {
                            None => first = Some(t),
                            Some(_) => rest.push_str(&format!("<p>{t}</p>\n")),
                        }
                    }
                    "bullet_list" | "ordered_list" => {
                        rest.push_str(&doc_list(kid, kid.get("type").and_then(Value::as_str) == Some("ordered_list")));
                    }
                    _ => {}
                }
            }
            let _ = i;
            out.push_str(&format!(
                "<li>{}{}</li>\n",
                first.unwrap_or_default(),
                rest
            ));
        }
    }
    out.push_str(&format!("</{tag}>\n"));
    out
}

/// Inline-Inhalt einer Knotenliste (Text mit Marks, harte Umbrüche).
fn doc_inline_all(content: &[Value]) -> String {
    content.iter().map(doc_inline).collect()
}

fn doc_inline(node: &Value) -> String {
    let type_ = node.get("type").and_then(Value::as_str).unwrap_or("");
    if type_ == "text" {
        let text = html_escape(node.get("text").and_then(Value::as_str).unwrap_or(""));
        let mut s = text;
        if let Some(marks) = node.get("marks").and_then(Value::as_array) {
            for mark in marks {
                let mark_type = mark.get("type").and_then(Value::as_str).unwrap_or("");
                match mark_type {
                    "strong" => s = format!("<strong>{s}</strong>"),
                    "em" => s = format!("<em>{s}</em>"),
                    "underline" => s = format!("<u>{s}</u>"),
                    "link" => {
                        let href = mark
                            .get("attrs")
                            .and_then(|a| a.get("href"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        s = format!("<a href=\"{}\">{s}</a>", html_escape(href));
                    }
                    "textColor" => {
                        let color = mark
                            .get("attrs")
                            .and_then(|a| a.get("color"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        s = format!("<span style=\"color:{}\">{s}</span>", html_escape(color));
                    }
                    "textBackground" => {
                        let color = mark
                            .get("attrs")
                            .and_then(|a| a.get("color"))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        s = format!(
                            "<span style=\"background-color:{}\">{s}</span>",
                            html_escape(color)
                        );
                    }
                    "textSize" => {
                        let size = mark
                            .get("attrs")
                            .and_then(|a| a.get("size"))
                            .and_then(Value::as_i64)
                            .unwrap_or(0);
                        s = format!("<span style=\"font-size:{}px\">{s}</span>", size);
                    }
                    _ => {}
                }
            }
        }
        s
    } else if type_ == "hard_break" {
        "<br>\n".to_string()
    } else {
        node.get("content")
            .and_then(Value::as_array)
            .map(|kids| kids.iter().map(doc_inline).collect())
            .unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// RTF: RTF 1.0 mit ansicpg1252; Nicht-ASCII-Zeichen als \uN?-Escapes
// ---------------------------------------------------------------------------

/// Kleiner RTF-Schreiber. Steuerwörter bekommen ein abschließendes Trenner-
/// Leerzeichen (ein Leerzeichen nach einem Steuerwort verschlingt der
/// Parser); ein echtes Leerzeichen im Text danach steht dadurch erhalten
/// daneben. Nicht-ASCII-Zeichen werden als `\uN?` (vorzeichenbehaftetes
/// 16-Bit-Zeichenplus Platzhalter) geschrieben.
struct RtfWriter {
    out: String,
}

impl RtfWriter {
    fn new() -> Self {
        Self {
            out: String::from(
                "{\\rtf1\\ansi\\ansicpg1252\\deff0\n{\\fonttbl{\\f0\\fnil Arial;}}\n\\pard\\f0\n",
            ),
        }
    }

    /// Steuerwort mit Trenner-Leerzeichen, z. B. `b`, `i`, `ul`, `par`, `line`.
    fn word(&mut self, w: &str) {
        self.out.push('\\');
        self.out.push_str(w);
        self.out.push(' ');
    }

    /// Literaltext; `\\`, `{`, `}` werden escapet, Nicht-ASCII als `\uN?`.
    fn text(&mut self, t: &str) {
        for c in t.chars() {
            match c {
                '\\' => self.out.push_str("\\\\"),
                '{' => self.out.push_str("\\{"),
                '}' => self.out.push_str("\\}"),
                '\n' => self.word("par"),
                c if (c as u32) < 128 => self.out.push(c),
                c => {
                    let cp = c as u32;
                    if cp > 0xFFFF {
                        // Astral-Ebene: Surrogatpaar als zwei \u-Escapes.
                        let v = cp - 0x10000;
                        let hi = 0xD800 + (v >> 10);
                        let lo = 0xDC00 + (v & 0x3FF);
                        self.out.push_str(&format!("\\u{}?\\u{}?", hi as i16, lo as i16));
                    } else {
                        self.out.push_str(&format!("\\u{}?", cp as i16));
                    }
                }
            }
        }
    }

    fn push(&mut self, s: &str) {
        self.out.push_str(s);
    }

    fn finish(mut self) -> String {
        self.out.push_str("}\n");
        self.out
    }
}

/// RTF-Dokument: Titel fett, Schlagwörter kursiv, dann Inhalt mit
/// Überschriften, Listen und Zitaten; Fett/Kursiv/Unterstrichen als Marks.
fn render_rtf(note: &ExportNote) -> String {
    let mut w = RtfWriter::new();
    // Titel als eigener Absatz: \b an, Text, \b aus — über Gruppen gekapselt,
    // damit der Fett-Schalter nicht in den Fließtext überläuft.
    w.push("{\\b ");
    w.text(&note.title);
    w.push("}\\par\\par\n");
    if !note.tags.is_empty() {
        w.push("{\\i ");
        w.text(&format!("Schlagwörter: {}", note.tags.join(", ")));
        w.push("}\\par\\par\n");
    }
    rtf_blocks(&note.body, &mut w);
    w.finish()
}

/// Inhalts-Walk eines Dokuments (Titel/Schlagwörter setzt `render_rtf` selbst).
fn rtf_blocks(doc: &Value, w: &mut RtfWriter) {
    if let Some(content) = doc.get("content").and_then(Value::as_array) {
        rtf_collect(content, w);
    }
}

fn rtf_collect(nodes: &[Value], w: &mut RtfWriter) {
    for node in nodes {
        let type_ = node.get("type").and_then(Value::as_str).unwrap_or("");
        let content = || {
            node.get("content")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        match type_ {
            "heading" => {
                let level = node
                    .get("attrs")
                    .and_then(|a| a.get("level"))
                    .and_then(Value::as_i64)
                    .unwrap_or(1)
                    .clamp(1, 6);
                let fs = match level {
                    1 => 32,
                    2 => 28,
                    _ => 24,
                };
                w.word("b");
                w.word(&format!("fs{fs}"));
                rtf_inline_all(&content(), w);
                // Fett und Schriftgröße explizit zurücksetzen (\b0 statt
                // zweitem \b — sonst hängt Fett je nach Parser im Fließtext).
                w.word("b0");
                w.word("fs22");
                w.word("par");
            }
            "paragraph" => {
                rtf_inline_all(&content(), w);
                w.word("par");
            }
            "bibleQuote" => {
                let attrs = node.get("attrs");
                let reference = attrs
                    .and_then(|a| a.get("reference"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let translation = attrs
                    .and_then(|a| a.get("translation"))
                    .and_then(Value::as_str)
                    .unwrap_or("NWT");
                if !reference.is_empty() {
                    w.push("{\\i ");
                    w.text(&format!("{reference} · {translation}"));
                    w.push("}\\par\n");
                }
                w.word("li720");
                for kid in content() {
                    if kid.get("type").and_then(Value::as_str) == Some("paragraph") {
                        rtf_inline_all(
                            kid.get("content")
                                .and_then(Value::as_array)
                                .map(Vec::as_slice)
                                .unwrap_or(&[]),
                            w,
                        );
                        w.word("par");
                    }
                }
                w.word("li0");
            }
            "blockquote" => {
                w.word("li720");
                for kid in content() {
                    if kid.get("type").and_then(Value::as_str) == Some("paragraph") {
                        rtf_inline_all(
                            kid.get("content")
                                .and_then(Value::as_array)
                                .map(Vec::as_slice)
                                .unwrap_or(&[]),
                            w,
                        );
                        w.word("par");
                    }
                }
                w.word("li0");
            }
            "bullet_list" => rtf_list(node, w, false),
            "ordered_list" => rtf_list(node, w, true),
            "horizontal_rule" => {}
            _ => rtf_collect(&content(), w),
        }
    }
}

/// Liste: Kugel (`•` als \u8226?) oder Nummer, je Punkt ein Absatz.
fn rtf_list(node: &Value, w: &mut RtfWriter, ordered: bool) {
    if let Some(items) = node.get("content").and_then(Value::as_array) {
        for (i, item) in items.iter().enumerate() {
            let mut first = true;
            for kid in item
                .get("content")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                match kid.get("type").and_then(Value::as_str).unwrap_or("") {
                    "paragraph" => {
                        if first {
                            if ordered {
                                w.text(&format!("{}. ", i + 1));
                            } else {
                                // Roh puschen: \u8226? darf nicht als Text
                                // gescapt werden (text() verdoppelt \\).
                                w.push("\\u8226? ");
                            }
                            first = false;
                        } else {
                            w.word("par");
                        }
                        rtf_inline_all(
                            kid.get("content")
                                .and_then(Value::as_array)
                                .map(Vec::as_slice)
                                .unwrap_or(&[]),
                            w,
                        );
                    }
                    "bullet_list" | "ordered_list" => {
                        rtf_list(kid, w, kid.get("type").and_then(Value::as_str) == Some("ordered_list"));
                    }
                    _ => {}
                }
            }
            w.word("par");
        }
    }
}

/// Inline-Kinder: Textknoten mit Fett/Kursiv/Unterstrichen (Schalter je Mark
/// an und aus), harte Umbrüche als `\line`.
fn rtf_inline_all(content: &[Value], w: &mut RtfWriter) {
    for node in content {
        rtf_inline(node, w);
    }
}

fn rtf_inline(node: &Value, w: &mut RtfWriter) {
    let type_ = node.get("type").and_then(Value::as_str).unwrap_or("");
    if type_ == "text" {
        let mut strong = false;
        let mut em = false;
        let mut underline = false;
        if let Some(marks) = node.get("marks").and_then(Value::as_array) {
            for mark in marks {
                match mark.get("type").and_then(Value::as_str).unwrap_or("") {
                    "strong" => strong = true,
                    "em" => em = true,
                    "underline" | "link" => underline = true,
                    _ => {}
                }
            }
        }
        if strong {
            w.word("b");
        }
        if em {
            w.word("i");
        }
        if underline {
            w.word("ul");
        }
        w.text(node.get("text").and_then(Value::as_str).unwrap_or(""));
        // Aus-Schalter explizit (b0/i0/ul0), damit keine Marks überlifen.
        if underline {
            w.word("ul0");
        }
        if em {
            w.word("i0");
        }
        if strong {
            w.word("b0");
        }
    } else if type_ == "hard_break" {
        w.word("line");
    } else {
        node.get("content")
            .and_then(Value::as_array)
            .map(|kids| {
                for kid in kids {
                    rtf_inline(kid, w);
                }
            });
    }
}

// ---------------------------------------------------------------------------
// PDF: Minimal-Schreiber (PDF 1.4, Helvetica + Helvetica-Bold, WinAnsi,
// A4 mit 2 cm-Rändern, mehrseitig, ohne externe Crates)
// ---------------------------------------------------------------------------

const PDF_PAGE_W: f64 = 595.28; // A4 in pt
const PDF_PAGE_H: f64 = 841.89;
const PDF_MARGIN: f64 = 56.69; // 2 cm

/// Helvetica-Zeichenbreiten (AFM, Tausendstel Em) für ASCII 32..=126.
static HELV_REG: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722,
    722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722,
    667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556,
    556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500,
    500, 334, 260, 334, 584,
];

/// Helvetica-Bold-Zeichenbreiten (AFM, Tausendstel Em) für ASCII 32..=126.
static HELV_BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722,
    722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722,
    667, 944, 667, 667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611,
    611, 278, 278, 556, 278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556,
    500, 389, 280, 389, 584,
];

/// Unicode → WinAnsi-Byte (None = nicht abbildbar).
fn winansi_byte(c: char) -> Option<u8> {
    let cp = c as u32;
    if cp < 0x80 {
        return Some(cp as u8);
    }
    if (0xA0..=0xFF).contains(&cp) {
        return Some(cp as u8);
    }
    match cp {
        0x20AC => Some(0x80), // €
        0x201A => Some(0x82), // ‚
        0x0192 => Some(0x83), // ƒ
        0x201E => Some(0x84), // „
        0x2026 => Some(0x85), // …
        0x2020 => Some(0x86), // †
        0x2021 => Some(0x87), // ‡
        0x02C6 => Some(0x88), // ˆ
        0x2030 => Some(0x89), // ‰
        0x0160 => Some(0x8A), // Š
        0x2039 => Some(0x8B), // ‹
        0x0152 => Some(0x8C), // Œ
        0x017D => Some(0x8E), // Ž
        0x2018 => Some(0x91), // '
        0x2019 => Some(0x92), // '
        0x201C => Some(0x93), // “
        0x201D => Some(0x94), // ”
        0x2022 => Some(0x95), // •
        0x2013 => Some(0x96), // –
        0x2014 => Some(0x97), // —
        0x02DC => Some(0x98), // ˜
        0x2122 => Some(0x99), // ™
        0x0161 => Some(0x9A), // š
        0x203A => Some(0x9B), // ›
        0x0153 => Some(0x9C), // œ
        0x017E => Some(0x9E), // ž
        0x0178 => Some(0x9F), // Ÿ
        _ => None,
    }
}

/// Breite eines Zeichens in pt (Tabelle für ASCII, sonst Schätzwert).
fn pdf_char_width(c: char, bold: bool, size: f64) -> f64 {
    let units = if (32..=126).contains(&(c as u32)) {
        let table = if bold { &HELV_BOLD } else { &HELV_REG };
        table[(c as u32 - 32) as usize] as f64
    } else if winansi_byte(c).is_some() {
        556.0
    } else {
        333.0
    };
    units / 1000.0 * size
}

fn pdf_text_width(text: &str, bold: bool, size: f64) -> f64 {
    text.chars().map(|c| pdf_char_width(c, bold, size)).sum()
}

/// PDF-String-Werte als WinAnsi-Bytes escapen; nicht abbildbare Zeichen
/// werden zu `?`. Rückgabe ist ein Byte-Vektor, weil WinAnsi-Bytes (z. B.
/// 0xC4 für Ä) kein gültiges UTF-8 sind und roh in den Stream müssen.
fn pdf_escape_text(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars() {
        match winansi_byte(c) {
            Some(byte @ (b'\\' | b'(' | b')')) => {
                out.push(b'\\');
                out.push(byte);
            }
            Some(byte) => out.push(byte),
            None => out.push(b'?'),
        }
    }
    out
}

/// Ein Absatz als Liste von Runs (bold-Flag + Text); harte Umbrüche werden
/// als "\u{0}"-Markierung übergeben und später als Zeilenende behandelt.
fn pdf_runs(content: &[Value]) -> Vec<(bool, String)> {
    fn collect(nodes: &[Value], out: &mut Vec<(bool, String)>) {
        for node in nodes {
            let type_ = node.get("type").and_then(Value::as_str).unwrap_or("");
            if type_ == "text" {
                let mut bold = false;
                if let Some(marks) = node.get("marks").and_then(Value::as_array) {
                    for mark in marks {
                        if mark.get("type").and_then(Value::as_str) == Some("strong") {
                            bold = true;
                        }
                    }
                }
                let text = node.get("text").and_then(Value::as_str).unwrap_or("");
                match out.last_mut() {
                    Some((last_bold, last_text)) if *last_bold == bold => {
                        last_text.push_str(text);
                    }
                    _ => out.push((bold, text.to_string())),
                }
            } else if type_ == "hard_break" {
                out.push((false, "\u{0}".to_string()));
            } else {
                collect(
                    node.get("content")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                    out,
                );
            }
        }
    }
    let mut runs = Vec::new();
    collect(content, &mut runs);
    runs
}

/// Zeilen-/PDF-Schreiber: sammelt pro Seite einen Inhalts-Stream. Die
/// Streams sind Byte-Vektoren, weil WinAnsi-Textbytes kein UTF-8 sind.
struct PdfWriter {
    pages: Vec<Vec<u8>>,
    cur: Vec<u8>,
    y: f64,
}

impl PdfWriter {
    fn new() -> Self {
        Self {
            pages: Vec::new(),
            cur: Vec::new(),
            y: PDF_PAGE_H - PDF_MARGIN,
        }
    }

    fn new_page(&mut self) {
        if !self.cur.is_empty() {
            self.pages.push(std::mem::take(&mut self.cur));
        }
        self.y = PDF_PAGE_H - PDF_MARGIN;
    }

    /// Vertikaler Abstand (mit Seitenumbruch-Schutz).
    fn space(&mut self, h: f64) {
        if self.y - h < PDF_MARGIN {
            self.new_page();
        } else {
            self.y -= h;
        }
    }

    /// Eine Zeile mit mehreren Stil-Segmenten ausgeben.
    fn line(&mut self, segments: &[(bool, f64, String)]) {
        let height = segments
            .iter()
            .map(|(_, size, _)| size * 1.45)
            .fold(0.0_f64, f64::max)
            .max(9.0);
        if self.y - height < PDF_MARGIN {
            self.new_page();
        }
        self.y -= height;
        let mut x = PDF_MARGIN;
        for (bold, size, text) in segments {
            let font = if *bold { "/F2" } else { "/F1" };
            self.cur
                .extend_from_slice(format!("BT {font} {size:.2} Tf 1 0 0 1 {:.2} {:.2} Tm (", x, self.y).as_bytes());
            self.cur.extend_from_slice(&pdf_escape_text(text));
            self.cur.extend_from_slice(b") Tj ET\n");
            x += pdf_text_width(text, *bold, *size);
        }
    }

    /// Horizontal-Linie (für `<hr>`).
    fn rule(&mut self) {
        self.space(4.0);
        if self.y - 4.0 < PDF_MARGIN {
            self.new_page();
        }
        self.y -= 2.0;
        let x2 = PDF_PAGE_W - PDF_MARGIN;
        self.cur.extend_from_slice(
            format!("q 0.7 w {:.2} {:.2} m {:.2} {:.2} l S Q\n", PDF_MARGIN, self.y, x2, self.y)
                .as_bytes(),
        );
        self.y -= 6.0;
    }

    fn finish(self) -> Vec<Vec<u8>> {
        let mut pages = self.pages;
        if !self.cur.is_empty() || pages.is_empty() {
            pages.push(self.cur);
        }
        pages
    }
}

/// Fließtext: Runs wortweise umbrechen und zeilenweise ausgeben.
#[allow(unused_assignments)] // das letzte flush!() überschreibt line_w ohne Lesung
fn pdf_flow(w: &mut PdfWriter, runs: &[(bool, String)], size: f64, indent: f64) {
    let right = PDF_PAGE_W - PDF_MARGIN - indent;
    let mut line: Vec<(bool, String)> = Vec::new();
    let mut line_w = 0.0;

    // Zeile schließen (leere Zeilen überspringen).
    macro_rules! flush {
        () => {
            if !line.is_empty() {
                let segs: Vec<(bool, f64, String)> = line
                    .iter()
                    .map(|(b, t)| (*b, size, t.clone()))
                    .collect();
                w.line(&segs);
                line.clear();
                line_w = 0.0;
            }
        };
    }

    for (bold, text) in runs {
        for chunk in text.split('\u{0}') {
            for word in chunk.split_whitespace() {
                let word_w = pdf_text_width(word, *bold, size);
                // Wort zu lang für eine ganze Zeile: zeichenweise splitten.
                // Fertige Stücke werden ohne Leerzeichen-Präfix angehängt;
                // ein volles Stück schließt direkt die Zeile ab.
                if word_w > right {
                    let mut piece = String::new();
                    let mut piece_w = 0.0;
                    for c in word.chars() {
                        let cw = pdf_char_width(c, *bold, size);
                        if piece_w + cw > right && !piece.is_empty() {
                            line.push((*bold, std::mem::take(&mut piece)));
                            line_w += piece_w;
                            flush!();
                            piece_w = 0.0;
                        }
                        piece.push(c);
                        piece_w += cw;
                    }
                    if !piece.is_empty() {
                        line.push((*bold, piece));
                        line_w += piece_w;
                    }
                    continue;
                }
                if line_w + word_w > right {
                    flush!();
                }
                if !line.is_empty() {
                    let sw = pdf_text_width(" ", false, size);
                    line.push((false, " ".to_string()));
                    line_w += sw;
                }
                line.push((*bold, word.to_string()));
                line_w += word_w;
            }
        }
    }
    flush!();
}

/// Ein Dokument (Titel, Schlagwörter, Blöcke) als PDF-Seiten.
fn pdf_document(note: &ExportNote) -> Vec<Vec<u8>> {
    let mut w = PdfWriter::new();
    pdf_flow(&mut w, &[(true, note.title.clone())], 20.0, 0.0);
    w.space(8.0);
    if !note.tags.is_empty() {
        pdf_flow(
            &mut w,
            &[(false, format!("Schlagwörter: {}", note.tags.join(", ")))],
            10.0,
            0.0,
        );
        w.space(8.0);
    }
    pdf_blocks(&note.body, &mut w);
    w.finish()
}

fn pdf_blocks(doc: &Value, w: &mut PdfWriter) {
    if let Some(content) = doc.get("content").and_then(Value::as_array) {
        pdf_collect(content, w);
    }
}

fn pdf_collect(nodes: &[Value], w: &mut PdfWriter) {
    for node in nodes {
        let type_ = node.get("type").and_then(Value::as_str).unwrap_or("");
        let content = || {
            node.get("content")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        match type_ {
            "heading" => {
                let level = node
                    .get("attrs")
                    .and_then(|a| a.get("level"))
                    .and_then(Value::as_i64)
                    .unwrap_or(1)
                    .clamp(1, 6);
                let size = match level {
                    1 => 16.0,
                    2 => 13.0,
                    _ => 11.5,
                };
                w.space(6.0);
                pdf_flow(w, &pdf_runs(&content()), size, 0.0);
                w.space(4.0);
            }
            "paragraph" => {
                pdf_flow(w, &pdf_runs(&content()), 11.0, 0.0);
                w.space(4.0);
            }
            "bibleQuote" | "blockquote" => {
                if type_ == "bibleQuote" {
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
                        pdf_flow(
                            w,
                            &[(false, format!("{reference} · {translation}"))],
                            10.0,
                            20.0,
                        );
                    }
                }
                for kid in content() {
                    if kid.get("type").and_then(Value::as_str) == Some("paragraph") {
                        pdf_flow(w, &pdf_runs(&kid_content(&kid)), 11.0, 20.0);
                    }
                }
                w.space(4.0);
            }
            "bullet_list" | "ordered_list" => {
                let ordered = type_ == "ordered_list";
                if let Some(items) = node.get("content").and_then(Value::as_array) {
                    for (i, item) in items.iter().enumerate() {
                        let mut runs: Vec<(bool, String)> = Vec::new();
                        if ordered {
                            runs.push((false, format!("{}.  ", i + 1)));
                        } else {
                            runs.push((false, "•  ".to_string()));
                        }
                        collect_item_runs(item, &mut runs);
                        pdf_flow(w, &runs, 11.0, 16.0);
                    }
                    w.space(4.0);
                }
            }
            "horizontal_rule" => w.rule(),
            _ => pdf_collect(&content(), w),
        }
    }
}

fn kid_content(kid: &Value) -> Vec<Value> {
    kid.get("content")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Runs eines Listeneintrags (verschachtelte Listen flach anhängen).
fn collect_item_runs(item: &Value, out: &mut Vec<(bool, String)>) {
    for kid in kid_content(item) {
        match kid.get("type").and_then(Value::as_str).unwrap_or("") {
            "paragraph" => out.extend(pdf_runs(&kid_content(&kid))),
            "bullet_list" | "ordered_list" => collect_item_runs(&kid, out),
            _ => {}
        }
    }
}

/// Seiten-Streams in eine PDF-1.4-Datei packen (Katalog, Seiten, Fonts,
/// xref mit echten Byte-Offsets).
fn pdf_assemble(pages: &[Vec<u8>]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<usize> = Vec::new(); // offsets[n-1] = Bytes offset

    let n = pages.len().max(1);
    let f1_obj = 3 + 2 * n;
    let f2_obj = 4 + 2 * n;

    // Objekt schreiben und Bytes offset registrieren.
    fn obj(out: &mut Vec<u8>, offsets: &mut Vec<usize>, num: usize, body: &[u8]) {
        while offsets.len() < num {
            offsets.push(0);
        }
        offsets[num - 1] = out.len();
        out.extend_from_slice(format!("{num} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }

    obj(
        &mut out,
        &mut offsets,
        1,
        b"<< /Type /Catalog /Pages 2 0 R >>",
    );
    let kids: Vec<String> = (0..n)
        .map(|i| format!("{} 0 R", 3 + 2 * i))
        .collect();
    obj(
        &mut out,
        &mut offsets,
        2,
        format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).as_bytes(),
    );
    for (i, page) in pages.iter().enumerate() {
        let page_obj = 3 + 2 * i;
        let content_obj = 4 + 2 * i;
        obj(
            &mut out,
            &mut offsets,
            page_obj,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] \
                 /Resources << /Font << /F1 {f1_obj} 0 R /F2 {f2_obj} 0 R >> >> \
                 /Contents {content_obj} 0 R >>",
                PDF_PAGE_W, PDF_PAGE_H
            )
            .as_bytes(),
        );
        // Inhalts-Stream: Länge + Rohbytes (WinAnsi, kein UTF-8).
        let mut stream: Vec<u8> =
            format!("<< /Length {} >>\nstream\n", page.len()).into_bytes();
        stream.extend_from_slice(page);
        stream.extend_from_slice(b"\nendstream");
        obj(&mut out, &mut offsets, content_obj, &stream);
    }
    obj(
        &mut out,
        &mut offsets,
        f1_obj,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    );
    obj(
        &mut out,
        &mut offsets,
        f2_obj,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
    );

    // xref + trailer.
    let xref_offset = out.len();
    let size = offsets.len() + 1;
    out.extend_from_slice(format!("xref\n0 {size}\n").as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for off in &offsets {
        out.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n")
            .as_bytes(),
    );
    out
}

/// Rendert die Notiz als PDF-Datei (mehrere Seiten bei langem Text).
fn render_pdf(note: &ExportNote) -> Result<Vec<u8>, AppError> {
    Ok(pdf_assemble(&pdf_document(note)))
}

/// Ergebnis des Einzel-Notiz-Exports (spiegelt das Frontend `NoteExportResult`).
#[derive(serde::Serialize)]
pub struct NoteExportResult {
    pub path: String,
    pub format: String,
}

/// Exportiert eine einzelne Notiz in das gewählte Format an den gewählten
/// Pfad. Android: der Speichern-Dialog liefert eine `content://`-URI — erst
/// in den app-eigenen Cache schreiben, dann über die URI-Brücke übertragen
/// (wie `backup::backup_export`). Desktop schreibt direkt an den Pfad.
///
/// Async, damit die blockierende URI-Brücke nicht auf dem UI-Thread läuft.
#[tauri::command]
pub async fn note_export(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    note_id: String,
    format: String,
    path: String,
) -> Result<NoteExportResult, AppError> {
    if path.trim().is_empty() {
        return Err(invalid("Kein Zieldateipfad übergeben.".into()));
    }
    let format = ExportFormat::parse(&format)?;
    let bytes = {
        let conn = db.0.lock().map_err(|_| AppError::Locked)?;
        let note = load_note(&conn, &note_id)?;
        render_note(&note, format)?
    };
    let path = crate::uri_bridge::strip_file_url(path);
    if crate::uri_bridge::is_content_uri(&path) {
        let tmp = crate::uri_bridge::cache_temp_path(&app, format.extension())?;
        std::fs::write(&tmp, &bytes).map_err(AppError::Io)?;
        let result = crate::uri_bridge::write_from_cache(&app, &tmp, &path);
        let _ = std::fs::remove_file(&tmp);
        result?;
    } else {
        if let Some(parent) = Path::new(&path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(AppError::Io)?;
            }
        }
        std::fs::write(&path, &bytes).map_err(AppError::Io)?;
    }
    Ok(NoteExportResult {
        path,
        format: format.extension().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Synthetischer Dokument-Knoten (keine echten Publikationsinhalte).
    fn doc(content: Vec<Value>) -> Value {
        serde_json::json!({ "type": "doc", "content": content })
    }

    fn para(text: &str) -> Value {
        serde_json::json!({
            "type": "paragraph",
            "content": [{ "type": "text", "text": text }]
        })
    }

    fn note(body: Value) -> ExportNote {
        ExportNote {
            title: "Studiennotiz Ärger".to_string(),
            body,
            updated_at: "2026-05-01T10:00:00Z".to_string(),
            tags: vec!["Glaube".to_string()],
        }
    }

    fn rich_note() -> ExportNote {
        let body = doc(vec![
            serde_json::json!({
                "type": "heading",
                "attrs": { "level": 2 },
                "content": [{ "type": "text", "text": "Zwischenüberschrift" }]
            }),
            serde_json::json!({
                "type": "paragraph",
                "content": [
                    { "type": "text", "text": "Normal " },
                    { "type": "text", "text": "fett", "marks": [{ "type": "strong" }] },
                    { "type": "text", "text": " und " },
                    { "type": "text", "text": "kursiv", "marks": [{ "type": "em" }] },
                    { "type": "text", "text": " unterstrichen", "marks": [{ "type": "underline" }] },
                    { "type": "text", "text": " Größe", "marks": [{ "type": "textSize", "attrs": { "size": 18 } }] },
                    { "type": "text", "text": " Farbe", "marks": [{ "type": "textColor", "attrs": { "color": "#ff0000" } }] }
                ]
            }),
            serde_json::json!({
                "type": "bibleQuote",
                "attrs": { "reference": "Psalm 23, 1", "translation": "NWT", "style": "block" },
                "content": [para("Jehova ist mein Hirte.")]
            }),
            serde_json::json!({
                "type": "bullet_list",
                "content": [
                    { "type": "list_item", "content": [para("Erster Punkt")] },
                    { "type": "list_item", "content": [para("Zweiter Punkt")] }
                ]
            }),
            serde_json::json!({
                "type": "ordered_list",
                "content": [
                    { "type": "list_item", "content": [para("Erster Schritt")] }
                ]
            }),
            serde_json::json!({ "type": "horizontal_rule" }),
        ]);
        note(body)
    }

    #[test]
    fn format_parse_tolerant() {
        assert_eq!(ExportFormat::parse("txt").unwrap(), ExportFormat::Txt);
        assert_eq!(ExportFormat::parse(" PDF ").unwrap(), ExportFormat::Pdf);
        assert_eq!(ExportFormat::parse("Md").unwrap(), ExportFormat::Md);
        assert_eq!(ExportFormat::parse("RTF").unwrap(), ExportFormat::Rtf);
        assert_eq!(ExportFormat::parse("doc").unwrap(), ExportFormat::Doc);
        let err = ExportFormat::parse("odt").unwrap_err();
        assert!(err.to_string().contains("Unbekanntes Exportformat"));
    }

    #[test]
    fn txt_export_has_title_body_and_umlauts() {
        let n = note(doc(vec![para("Erster Absatz mit äöüÄÖßß und –Gedankenstrichen.")]));
        let out = String::from_utf8(render_note(&n, ExportFormat::Txt).unwrap()).unwrap();
        assert!(out.starts_with("Studiennotiz Ärger\n"));
        assert!(out.contains("Schlagwörter: Glaube\n"));
        assert!(out.contains("Erster Absatz mit äöüÄÖßß und –Gedankenstrichen."));
        // Kein Markup im Klartext.
        assert!(!out.contains('<'));
        assert!(!out.contains('\\'));
    }

    #[test]
    fn txt_export_includes_quote_text() {
        let n = rich_note();
        let out = String::from_utf8(render_note(&n, ExportFormat::Txt).unwrap()).unwrap();
        assert!(out.contains("Jehova ist mein Hirte."));
        assert!(out.contains("Zwischenüberschrift"));
    }

    #[test]
    fn md_export_has_front_matter_and_marks() {
        let n = rich_note();
        let out = String::from_utf8(render_note(&n, ExportFormat::Md).unwrap()).unwrap();
        assert!(out.starts_with("---\ntitle: \"Studiennotiz Ärger\"\n"));
        assert!(out.contains("tags: [\"Glaube\"]"));
        assert!(out.contains("updated: 2026-05-01T10:00:00Z"));
        assert!(out.contains("---\n\n"));
        assert!(out.contains("## Zwischenüberschrift"));
        assert!(out.contains("**fett**"));
        assert!(out.contains("*kursiv*"));
        assert!(out.contains("Psalm 23, 1"));
    }

    #[test]
    fn doc_export_html_structure() {
        let n = rich_note();
        let out = String::from_utf8(render_note(&n, ExportFormat::Doc).unwrap()).unwrap();
        assert!(out.contains("<meta charset=\"utf-8\">"));
        assert!(out.contains("<h1>Studiennotiz Ärger</h1>"));
        assert!(out.contains("<h2>Zwischenüberschrift</h2>"));
        assert!(out.contains("<strong>fett</strong>"));
        assert!(out.contains("<em>kursiv</em>"));
        // Der Textknoten beginnt mit einem Leerzeichen — es steht im <u>.
        assert!(out.contains("<u> unterstrichen</u>"));
        assert!(out.contains("<blockquote>"));
        assert!(out.contains("Psalm 23, 1 · NWT"));
        assert!(out.contains("<ul>"));
        assert!(out.contains("<ol>"));
        assert!(out.contains("<hr>"));
        assert!(out.contains("#ff0000"));
        // HTML-Sonderzeichen im Text werden escapet.
        let n2 = note(doc(vec![para("<b>Test</b> & Co.")]));
        let out2 = String::from_utf8(render_note(&n2, ExportFormat::Doc).unwrap()).unwrap();
        assert!(out2.contains("&lt;b&gt;Test&lt;/b&gt; &amp; Co."));
    }

    #[test]
    fn rtf_export_structure_and_umlaut_escapes() {
        let n = rich_note();
        let out = render_note(&n, ExportFormat::Rtf).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(out.starts_with("{\\rtf1\\ansi\\ansicpg1252"));
        assert!(out.ends_with("}\n"));
        // Titel fett, in eigener Gruppe.
        assert!(out.contains("{\\b Studiennotiz"));
        // Umlaut als \u-Escape (Ä = U+00C4 = 196, vorzeichenbehaftet positiv).
        assert!(out.contains("\\u196?"));
        assert!(!out.contains("Ä")); // nicht als Rohbyte
        // Bullet als \u8226?, NICHT doppelt gescapt (\\u8226 wäre falsch).
        assert!(out.contains("\\u8226?"));
        assert!(!out.contains("\\\\u8226"));
        // Marks: Fett/Kursiv/Unterstrichen (Jedes Wort wird mit Steuerwort +
        // Trenner-Leerzeichen ausgegeben; der Text selbst beginnt teils mit
        // Leerzeichen, deshalb z. B. zwei Leerzeichen vor „unterstrichen").
        assert!(out.contains("\\b fett"));
        assert!(out.contains("\\i kursiv"));
        assert!(out.contains("\\ul  unterstrichen"));
        // Aus-Schalter vorhanden (keine überlaufenden Marks).
        assert!(out.contains("\\b0"));
        assert!(out.contains("\\ul0"));
        // Zitat-Caption und Einzug.
        assert!(out.contains("Psalm 23, 1"));
        assert!(out.contains("\\li720"));
        // Geschweifte Klammern im Text werden escaped.
        let n2 = note(doc(vec![para("{Test}")]));
        let out2 = render_note(&n2, ExportFormat::Rtf).unwrap();
        let out2 = String::from_utf8(out2).unwrap();
        assert!(out2.contains("\\{Test\\}"));
    }

    #[test]
    fn pdf_export_structure_and_xref() {
        let n = rich_note();
        let bytes = render_note(&n, ExportFormat::Pdf).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4\n"));
        assert!(text.contains("/BaseFont /Helvetica "));
        assert!(text.contains("/BaseFont /Helvetica-Bold "));
        assert!(text.contains("/WinAnsiEncoding"));
        assert!(text.contains("%%EOF\n"));
        // startxref zeigt auf das xref-Schlüsselwort — Offset im ROHEN
        // Bytes lesen (der lossy-String hat durch U+FFFD andere Längen).
        let startxref_pos = bytes
            .windows(10)
            .rposition(|w| w == b"startxref\n")
            .unwrap();
        let after = &bytes[startxref_pos + 10..];
        let digit_end = after.iter().position(|b| !b.is_ascii_digit()).unwrap_or(after.len());
        let offset: usize = std::str::from_utf8(&after[..digit_end])
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(&bytes[offset..offset + 4], b"xref");
        // Erster Objekt-Eintrag (Objekt 1) zeigt auf "1 0 obj".
        let xref = &bytes[offset..];
        let mut lines = xref.split(|b| *b == b'\n');
        lines.next(); // "xref"
        lines.next(); // "0 N"
        lines.next(); // freier Eintrag 0
        let first_entry = lines.next().unwrap();
        let obj1_offset: usize = std::str::from_utf8(&first_entry[..10])
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert_eq!(&bytes[obj1_offset..obj1_offset + 7], b"1 0 obj");
        // Inhalt: Titel und Text als PDF-String vorhanden.
        assert!(text.contains("(Studiennotiz"));
        assert!(text.contains("Tj ET"));
    }

    #[test]
    fn pdf_umlauts_use_winansi_bytes() {
        let n = note(doc(vec![para("Ärger über Straße und Maß.")]));
        let bytes = render_note(&n, ExportFormat::Pdf).unwrap();
        // Ä = 0xC4 und ß = 0xDF in WinAnsi; die Bytes müssen im String stehen.
        assert!(bytes.contains(&0xC4));
        assert!(bytes.contains(&0xDF));
        // Nicht abbildbare Zeichen werden zu '?'.
        let n2 = note(doc(vec![para("Ein \u{1F600} Emoji.")]));
        let bytes2 = render_note(&n2, ExportFormat::Pdf).unwrap();
        // Jedes Wort wird als eigener Tj-String ausgegeben: das Emoji-Wort
        // erscheint als "(?) Tj".
        assert!(bytes2.windows(6).any(|w| w == b"(?) Tj"));
    }

    #[test]
    fn pdf_multipage_for_long_text() {
        // 300 Absätze → deutlich mehr als eine A4-Seite.
        let paras: Vec<Value> = (0..300)
            .map(|i| para(&format!("Absatz {i}: {}", "Fließtext mit Umlauten äöü. ".repeat(6))))
            .collect();
        let n = note(doc(paras));
        let bytes = render_note(&n, ExportFormat::Pdf).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        let page_count = text.matches("/Type /Page /Parent").count();
        assert!(page_count >= 2, "erwartet mehrere Seiten, bekam {page_count}");
        // Alle Seitenobjekte haben den Katalog-Elternverweis und Contents.
        assert!(text.contains(&format!("/Kids [{}]", (0..page_count)
            .map(|i| format!("{} 0 R", 3 + 2 * i))
            .collect::<Vec<_>>()
            .join(" "))));
    }

    #[test]
    fn pdf_empty_note_still_valid() {
        let n = note(doc(vec![]));
        let bytes = render_note(&n, ExportFormat::Pdf).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4\n"));
        assert!(text.contains("/Count 1"));
        assert!(text.contains("%%EOF"));
    }

    #[test]
    fn load_note_reads_db_row_with_tags() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.0.lock().unwrap();
        let id = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
        conn.execute(
            "INSERT INTO notes (id, title, title_fold, body_json, body_text, body_text_fold, source_kind, created_at, updated_at)
             VALUES (?1, ?2, ?2, ?3, ?4, ?4, 'manual', '2026-05-01T10:00:00Z', '2026-05-02T10:00:00Z')",
            rusqlite::params![id, "Db-Notiz", r#"{"type":"doc","content":[]}"#, "Db-Notiz"],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO tags (id, name, name_fold, created_at) VALUES ('tag-1', 'Thema A', 'thema a', '2026-05-01T10:00:00Z')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO note_tags (note_id, tag_id) VALUES (?1, 'tag-1')",
            rusqlite::params![id],
        )
        .unwrap();
        let n = load_note(&conn, id).unwrap();
        assert_eq!(n.title, "Db-Notiz");
        assert_eq!(n.tags, vec!["Thema A".to_string()]);
        // Unbekannte Notiz → NotFound.
        let err = load_note(&conn, "fehlend").unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn render_all_formats_nonempty() {
        let n = rich_note();
        for format in [
            ExportFormat::Txt,
            ExportFormat::Md,
            ExportFormat::Doc,
            ExportFormat::Rtf,
            ExportFormat::Pdf,
        ] {
            let bytes = render_note(&n, format).unwrap();
            assert!(!bytes.is_empty(), "{:?} lieferte leere Datei", format);
        }
    }
}