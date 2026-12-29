//! Deutsche Bibel-Referenz-Engine (Task 7.2–7.5, 7.7; Spec bible-lookup).
//!
//! Source of truth für Erkennung, Validierung, Tippvorschläge und Formatierung:
//! - Parser recognisiert alle 66 Bücher (Name/Kürzel/Aliase, Groß-/Kleinschreibung
//! - egal, Punkte optional), Kapitel-+Vers-Formate mit Doppelpunkt/Komma,
//! - Bindestrich/Gedankenstriche als Bereiche, Komma-/Punkt-Verslisten,
//! - nur-Kapitel-Referenzen, Semikolon/Zeilenumbruch als Mehrfach-Trenner.
//! - Ablehnung: Fließtext ohne Zahl, fuera-of-range-Kapitel/Verse,
//! - Wortfragmente („Johannisbeere 3") dank Whole-Word-Matching.
//! - Tippvorschläge nur über begrenztes Damerau-Levenshtein, ein einziger
//! - sicherer Kandidat, niemals Auto-Korrektur.
//! - Formatierung Kurz („Ps 37:10") / Lang („Psalm 37:10").

use serde::Serialize;

use crate::books;
use crate::db::Db;
use crate::AppError;

/// Ein parsbarer Referenz-Körper (nach dem Buchnamen).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceBody {
    /// Erstes Kapitel (1-basiert).
    pub chapter: u16,
    /// Letztes Kapitel (gleich `chapter`, wenn kein Bereich).
    pub chapter_end: u16,
    /// Vers-Bereiche innerhalb des Kapitels; `None` = ganzes Kapitel.
    /// Jeder Eintrag ist inklusiv `(von, bis)`; Einzelverse sind `(n, n)`.
    pub verse_segments: Option<Vec<(u16, u16)>>,
}

/// Eine erkannte Referenz inkl. Quelle im Eingabetext.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedReference {
    /// Kanonische Buchnummer 1–66.
    pub book: u8,
    /// Kanonischer deutscher Name („1. Mose").
    pub name: String,
    /// Körper (Kapitel/Verse).
    pub body: ReferenceBody,
    /// Byte-Spanne im Quelltext (für Inline-Dekorationen).
    pub span: (usize, usize),
    /// Quelltext-Ausschnitt der Referenz (wie getippt).
    pub text: String,
}

/// Ein Tippvorschlag für einen fast gematchten Buchnamen.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    /// Vorgeschlagenes Buch.
    pub book: u8,
    /// Kanonischer Name des Vorgeschlagenen.
    pub name: String,
    /// Der resthafte Zahl-Teil hinter dem Tippfehler („3:16"), falls parsebar.
    pub tail: Option<ReferenceBody>,
    /// Byte-Spanne des falschen Tokens im Quelltext.
    pub token_span: (usize, usize),
    /// Byte-Ende des geparsten Zahl-Teils (`None`, wenn keine Zahl folgt —
    /// dann wie `token_span.1`). „Übernehmen“ ersetzt damit nur
    /// `token_span.0..span_end` (Buch + Zahl-Teil), nie den umgebenden Text.
    pub span_end: usize,
}

/// Ergebnis eines Parses: erkannte Referenzen + Vorschläge (nie Auto-Korrektur).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResult {
    pub references: Vec<ParsedReference>,
    pub suggestions: Vec<Suggestion>,
}

/// optionale Vers-Grenzen: `(buch, kapitel) -> max. Versnummer`.
pub type VerseBounds<'a> = &'a dyn Fn(u8, u16) -> Option<u16>;

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

/// Parst alle Referenzen in `text` (ohne DB: nur Kapitel-Grenzen aus dem Katalog).
pub fn parse_references(text: &str) -> ParseResult {
    parse_with_bounds(text, &|_, _| None)
}

/// Ziffer akkumulieren; bricht bei Werten über `u16::MAX` ab, statt in
/// `u32` zu überlaufen und bei langen Ziffernketten zu panicken (#23).
fn push_u16_digit(acc: &mut u32, digit: u32) -> bool {
    *acc = acc.saturating_mul(10).saturating_add(digit);
    *acc <= u16::MAX as u32
}

/// Parst mit optionalen Vers-Grenzen (aus der importierten NWT).
pub fn parse_with_bounds(text: &str, bounds: VerseBounds) -> ParseResult {
    let chars: Vec<char> = text.chars().collect();
    // Byte-Offset jedes Zeichens.
    let mut offsets: Vec<usize> = Vec::with_capacity(chars.len());
    let mut off = 0usize;
    for &c in &chars {
        offsets.push(off);
        off += c.len_utf8();
    }
    offsets.push(off); // Sentinel für Ende-Spanne.

    let n = chars.len();
    let mut out = ParseResult::default();
    let mut i = 0usize;

    while i < n {
        let c = chars[i];
        let token_start = i;
        let mut j = i;

        if c.is_numeric() {
            // Ziffern zählen nur als Buch-Token-Start, wenn ein Titel folgt:
            // „1. Mose", „1 Mose", „1Mo". Sonst einfach überspringen.
            let mut k = i;
            while k < n && chars[k].is_numeric() {
                k += 1;
            }
            if k < n && chars[k] == '.' {
                k += 1;
            }
            while k < n && (chars[k] == ' ' || chars[k] == '\t') {
                k += 1;
            }
            if k < n && chars[k].is_alphabetic() {
                j = k; // Wortkörper ab hier.
            } else {
                i += 1;
                continue;
            }
        } else {
            // Whole-Word: Buchstabe-Token darf nicht von Buchstabe/Zahl
            // umschlossen sein („Johannisbeere", „AntiRömer"). Nur wenn das
            // aktuelle Zeichen selbst alphanumerisch ist, wird der Wortrest
            // überflogen — so macht die Schleife immer mindestens einen Schritt.
            if i > 0
                && (chars[i].is_alphabetic() || chars[i].is_numeric())
                && (chars[i - 1].is_alphabetic() || chars[i - 1].is_numeric())
            {
                while i < n && (chars[i].is_alphabetic() || chars[i].is_numeric()) {
                    i += 1;
                }
                continue;
            }
        }

        // Wortkörper lesen (Buchstaben, Umlaute, ß).
        let mut word = String::new();
        while j < n && chars[j].is_alphabetic() {
            word.push(chars[j]);
            j += 1;
        }
        // Zwei-Wort-Namen („Hohes Lied") nur proben, wenn einfach nicht matcht.
        let raw = build_raw_token(&chars, token_start, j);
        let folded = fold_token(&raw);
        let mut resolved = books::resolve_folded(&folded);
        let mut end = j;

        if resolved.is_none() {
            // Varianten für Punkt-/Leerstand-Unterschiede:
            // „1.Mose" ↔ „1. Mose" ↔ „1 mose", „1 Mo" ↔ „1mo",
            // „1Mose" ↔ „1 mose".
            let mut variants = vec![
                folded.replace(". ", "."),
                folded.replace(". ", " "),
                folded.replace(' ', ""),
                folded.replace('.', ". "),
                folded.replace('.', " "),
            ];
            // Ziffer direkt am Wort („1mose") → Leerstand einfügen.
            if let Some(a) = folded.find(|c: char| c.is_alphabetic()) {
                if a > 0 && folded[..a].chars().all(|c| c.is_numeric()) {
                    variants.push(format!("{} {}", &folded[..a], &folded[a..]));
                }
            }
            variants.retain(|v| *v != folded);
            for v in variants {
                if let Some(b) = books::resolve_folded(&v) {
                    resolved = Some(b);
                    break;
                }
            }
        }

        if resolved.is_none() {
            // Zwei-Wort-Variante: aktuelles Wort + nächstes Wort.
            let mut m = j;
            while m < n && (chars[m] == ' ' || chars[m] == '\t') {
                m += 1;
            }
            let mut word2 = String::new();
            let mut m2 = m;
            while m2 < n && chars[m2].is_alphabetic() {
                word2.push(chars[m2]);
                m2 += 1;
            }
            if !word2.is_empty() {
                let two = format!("{raw} {word2}");
                let f2 = fold_token(&two);
                if let Some(b) = books::resolve_folded(&f2) {
                    resolved = Some(b);
                    end = m2;
                }
            }
        }

        if resolved.is_none() {
            // Kein Buch: ggf. Tippvorschlag, wenn eine Zahl folgt.
            if let Some(s) = maybe_suggest(&chars, &offsets, token_start, j) {
                out.suggestions.push(s);
            }
            // `.max(i + 1)` garantiert Fortschritt, wenn kein Buchstabe
            // gelesen wurde (z. B. Satzzeichen nach einem Wort).
            i = end.max(j).max(i + 1);
            continue;
        }

        let book_num = resolved.unwrap();
        // Nach dem Buchnamen: Leerstand, dann Zahl (Kapitel) verlangen.
        let mut p = end;
        while p < n && (chars[p] == ' ' || chars[p] == '\t') {
            p += 1;
        }
        if p >= n || !chars[p].is_numeric() {
            // Fließtext („Der Richter kam heute"): keine Referenz, kein Vorschlag
            // (das Wort matchte exakt).
            i = end;
            continue;
        }

        // --- Körper parsen: Kapitel [-Kapitel] [: Versliste | , Versliste]? ---
        let mut chapter = 0u32;
        let mut chapter_ok = true;
        while p < n && chars[p].is_numeric() {
            let d = chars[p].to_digit(10).unwrap_or(0);
            if !push_u16_digit(&mut chapter, d) {
                chapter_ok = false;
                break;
            }
            p += 1;
        }
        if !chapter_ok || chapter == 0 {
            i = end;
            continue;
        }
        // Restliche Ziffern der zu langen Zahl überspringen.
        while p < n && chars[p].is_numeric() {
            p += 1;
        }
        let mut chapter_end = chapter as u16;
        // Kapitel-Bereich: - / – / —
        if p < n && is_range_dash(chars[p]) {
            let mut q = p + 1;
            let mut ce = 0u32;
            let mut any = false;
            let mut ce_ok = true;
            while q < n && chars[q].is_numeric() {
                let d = chars[q].to_digit(10).unwrap_or(0);
                if !push_u16_digit(&mut ce, d) {
                    ce_ok = false;
                    break;
                }
                any = true;
                q += 1;
            }
            if any && ce_ok && ce >= chapter {
                chapter_end = ce as u16;
                p = q;
            }
            while q < n && chars[q].is_numeric() {
                q += 1;
            }
        }

        // Validierung gegen Kapitel-Grenzen des Katalogs.
        let max_ch = books::book(book_num).map(|b| b.chapters).unwrap_or(0);
        if chapter_end as u32 > max_ch as u32 || chapter as u32 > max_ch as u32 {
            // außerhalb: verwerfen (kein Vorschlag — Buch war korrekt).
            i = p;
            continue;
        }

        // Vers-Teil: nur nach ':' oder ','.
        let mut verse_segments: Option<Vec<(u16, u16)>> = None;
        let mut ok = true;
        if p < n && (chars[p] == ':' || chars[p] == ',') {
            p += 1;
            let mut segs: Vec<(u16, u16)> = Vec::new();
            // Einzelparse: Zahl [-Zahl] ([-,.;] Zahl ...)*
            loop {
                let mut v = 0u32;
                let mut any = false;
                let mut v_ok = true;
                while p < n && chars[p].is_numeric() {
                    let d = chars[p].to_digit(10).unwrap_or(0);
                    if !push_u16_digit(&mut v, d) {
                        v_ok = false;
                        break;
                    }
                    any = true;
                    p += 1;
                }
                while p < n && chars[p].is_numeric() {
                    p += 1;
                }
                if !v_ok || !any || v == 0 {
                    ok = false;
                    break;
                }
                let a = v as u16;
                let mut b = a;
                if p < n && is_range_dash(chars[p]) {
                    let mut q = p + 1;
                    let mut bv = 0u32;
                    let mut have = false;
                    let mut bv_ok = true;
                    while q < n && chars[q].is_numeric() {
                        let d = chars[q].to_digit(10).unwrap_or(0);
                        if !push_u16_digit(&mut bv, d) {
                            bv_ok = false;
                            break;
                        }
                        have = true;
                        q += 1;
                    }
                    if bv_ok && have && bv >= a as u32 {
                        b = bv as u16;
                        p = q;
                    }
                    while q < n && chars[q].is_numeric() {
                        q += 1;
                    }
                }
                segs.push((a, b));
                // Trenner: ',' oder '.' für weitere Verse.
                if p < n && (chars[p] == ',' || chars[p] == '.') {
                    // Aber nur, wenn danach eine Zahl kommt (sonst Ende).
                    let mut q = p + 1;
                    while q < n && (chars[q] == ' ' || chars[q] == '\t') {
                        q += 1;
                    }
                    if q < n && chars[q].is_numeric() {
                        p = q;
                        continue;
                    }
                }
                break;
            }
            if ok && !segs.is_empty() {
                // Vers-Grenzen prüfen, falls NWT importiert.
                for &(_, b) in &segs {
                    if let Some(max_v) = bounds(book_num, chapter as u16) {
                        if b > max_v {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    verse_segments = Some(segs);
                }
            }
        }

        if !ok {
            i = p;
            continue;
        }

        // Referenz abschließen: Span von Buchnamen-Anfang bis Körper-Ende.
        // Führenden Leerstand schneiden (Zwei-Wort-Pfad bzw. Scan-Start bei
        // einem Leerzeichen) — die Deko-Spanne soll exakt die Referenz treffen.
        let mut span_char = token_start;
        while span_char < p.min(n) && (chars[span_char] == ' ' || chars[span_char] == '\t') {
            span_char += 1;
        }
        let span_start = offsets[span_char];
        let span_end = offsets[p.min(n)];
        out.references.push(ParsedReference {
            book: book_num,
            name: books::book(book_num).map(|b| b.name.to_string()).unwrap_or_default(),
            body: ReferenceBody {
                chapter: chapter as u16,
                chapter_end,
                verse_segments,
            },
            span: (span_start, span_end),
            text: text[span_start..span_end].trim().to_string(),
        });
        i = p;
    }

    out
}

/// Baut den Rohtoken (inkl. Ordinal + Punkt + Leerstand) für das Falten.
fn build_raw_token(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

/// Faltet einen Rohtoken: Kleinschreibung, Diakritika weg, ß→ss, interne
/// Mehrfach-Leerstände normalisieren.
fn fold_token(raw: &str) -> String {
    let mut f = crate::notes::fold_text(raw);
    // Mehrere Leerstände auf einen reduzieren.
    while f.contains("  ") {
        f = f.replace("  ", " ");
    }
    f.trim().to_string()
}

fn is_range_dash(c: char) -> bool {
    matches!(c, '-' | '\u{2013}' | '\u{2014}') // - – —
}

/// Tippvorschlag: nur wenn der Token einer Zahl folgt, die Distanz klein und
/// der Kandidat eindeutig ist. Niemals Auto-Korrektur — nur Vorschlag.
fn maybe_suggest(
    chars: &[char],
    offsets: &[usize],
    token_start: usize,
    word_end: usize,
) -> Option<Suggestion> {
    let raw: String = chars[token_start..word_end].iter().collect();
    let folded = fold_token(&raw);
    if folded.is_empty() {
        return None;
    }
    // Nur vorschlagen, wenn hinter dem Token (nach Leerstand) eine Zahl steht.
    let mut k = word_end;
    while k < chars.len() && (chars[k] == ' ' || chars[k] == '\t') {
        k += 1;
    }
    if k >= chars.len() || !chars[k].is_numeric() {
        return None;
    }
    // Ende des Zahl-Teils für den tail bestimmen.
    let mut tail_end = k;
    while tail_end < chars.len()
        && (chars[tail_end].is_numeric()
            || chars[tail_end] == ':'
            || chars[tail_end] == ','
            || chars[tail_end] == '.'
            || is_range_dash(chars[tail_end]))
    {
        tail_end += 1;
    }
    let tail_raw: String = chars[k..tail_end].iter().collect();

    // Distanz zu allen Buchformen, begrenzt (early exit bei threshold+1).
    let threshold = if folded.chars().count() <= 5 { 1 } else { 2 };
    let mut best: Option<(usize, u8)> = None; // (Distanz, Buch)
    let mut tie = false;
    for (form, num) in books::all_forms() {
        let d = bounded_dl(&folded, &form, threshold);
        if d > threshold {
            continue;
        }
        match best {
            None => best = Some((d, num)),
            Some((bd, bn)) => {
                if d < bd {
                    best = Some((d, num));
                    tie = false;
                } else if d == bd && bn != num {
                    tie = true;
                }
            }
        }
    }
    if tie || best.is_none() {
        return None;
    }
    let (_, num) = best.unwrap();
    let name = books::book(num).map(|b| b.name.to_string()).unwrap_or_default();
    // Tail neu parsen (nur Kapitel-Grenzen), für „Meintest du Johannes 3:16?".
    let tail = parse_tail(&tail_raw, num);
    Some(Suggestion {
        book: num,
        name,
        tail,
        token_span: (offsets[token_start], offsets[word_end]),
        span_end: offsets[tail_end],
    })
}

/// Parst einen Zahl-Teil („3:16", „3,16", „23") für einen bekannten Buchnamen.
fn parse_tail(tail_raw: &str, book_num: u8) -> Option<ReferenceBody> {
    if tail_raw.is_empty() {
        return None;
    }
    let chars: Vec<char> = tail_raw.chars().collect();
    let mut p = 0usize;
    let mut chapter = 0u32;
    while p < chars.len() && chars[p].is_numeric() {
        chapter = chapter * 10 + (chars[p].to_digit(10).unwrap()) as u32;
        p += 1;
    }
    if chapter == 0 {
        return None;
    }
    let max_ch = books::book(book_num).map(|b| b.chapters)?;
    if chapter > max_ch as u32 {
        return None;
    }
    // Kapitel-Bereich: - / – / — (spiegelt den Haupt-Parser: ungültige
    // Bereichszahlen machen den ganzen Tail unbrauchbar).
    let mut chapter_end = chapter as u16;
    if p < chars.len() && is_range_dash(chars[p]) {
        let mut q = p + 1;
        let mut ce = 0u32;
        let mut any = false;
        while q < chars.len() && chars[q].is_numeric() {
            ce = ce * 10 + (chars[q].to_digit(10).unwrap()) as u32;
            any = true;
            q += 1;
        }
        if any && ce >= chapter {
            if ce > max_ch as u32 || ce > u16::MAX as u32 {
                return None;
            }
            chapter_end = ce as u16;
            p = q;
        }
    }
    let mut body = ReferenceBody {
        chapter: chapter as u16,
        chapter_end,
        verse_segments: None,
    };
    if p < chars.len() && (chars[p] == ':' || chars[p] == ',') {
        p += 1;
        let mut segs = Vec::new();
        loop {
            let mut v = 0u32;
            let mut any = false;
            while p < chars.len() && chars[p].is_numeric() {
                v = v * 10 + (chars[p].to_digit(10).unwrap()) as u32;
                any = true;
                p += 1;
            }
            if !any || v == 0 {
                return None;
            }
            let a = v as u16;
            let mut b = a;
            if p < chars.len() && is_range_dash(chars[p]) {
                let mut q = p + 1;
                let mut bv = 0u32;
                let mut have = false;
                while q < chars.len() && chars[q].is_numeric() {
                    bv = bv * 10 + (chars[q].to_digit(10).unwrap()) as u32;
                    have = true;
                    q += 1;
                }
                if have && bv >= a as u32 {
                    b = bv as u16;
                    p = q;
                }
            }
            segs.push((a, b));
            if p < chars.len() && (chars[p] == ',' || chars[p] == '.') {
                let mut q = p + 1;
                while q < chars.len() && (chars[q] == ' ' || chars[q] == '\t') {
                    q += 1;
                }
                if q < chars.len() && chars[q].is_numeric() {
                    p = q;
                    continue;
                }
            }
            break;
        }
        body.verse_segments = Some(segs);
    }
    Some(body)
}

/// Begrenztes Damerau-Levenshtein (Optimal String Alignment): bricht ab,
/// sobald die Distanz `max` überschreitet.
pub fn bounded_dl(a: &str, b: &str, max: usize) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (na, nb) = (a.len(), b.len());
    if (na as isize - nb as isize).abs() > max as isize {
        return max + 1;
    }
    // Drei Zeilen: m1 = Zeile i-2 (Transposition), m2 = Zeile i-1, curr = Zeile i.
    // (Zwei Zeilen reichen nicht: die Transposition braucht zwingend Zeile i-2.)
    let mut m1 = vec![0usize; nb + 1];
    let mut m2 = vec![0usize; nb + 1];
    let mut curr = vec![0usize; nb + 1];
    for j in 0..=nb {
        m1[j] = j;
        m2[j] = j;
    }
    for i in 1..=na {
        curr[0] = i;
        for j in 1..=nb {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            let mut v = (m2[j] + 1).min(curr[j - 1] + 1).min(m2[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(m1[j - 2] + 1);
            }
            curr[j] = v;
        }
        if curr.iter().all(|&x| x > max) {
            return max + 1;
        }
        std::mem::swap(&mut m1, &mut m2);
        std::mem::swap(&mut m2, &mut curr);
    }
    m2[nb]
}

// ---------------------------------------------------------------------------
// Formatierung (Kurz/Lang) — Source of truth für die UI
// ---------------------------------------------------------------------------

/// Formatstyle für neue Einfügungen (Einstellung „Referenz-Format").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatStyle {
    /// „Ps 37:10" — Kürzel.
    Kurz,
    /// „Psalm 37:10" — kanonischer Name.
    Lang,
}

impl FormatStyle {
    pub fn parse(s: &str) -> Option<FormatStyle> {
        match s {
            "kurz" => Some(FormatStyle::Kurz),
            "lang" => Some(FormatStyle::Lang),
            _ => None,
        }
    }
}

/// Formatiert einen Referenz-Körper für ein Buch (ohne Buchnamen).
pub fn format_body(body: &ReferenceBody) -> String {
    let mut s = body.chapter.to_string();
    if body.chapter_end != body.chapter {
        s.push_str(&format!("–{}", body.chapter_end));
    }
    if let Some(segs) = &body.verse_segments {
        s.push(':');
        s.push_str(&format_verses(segs));
    }
    s
}

/// Vers-Liste kompakt: zusammenhängende Bereiche als „10–12", sonst Kommata.
fn format_verses(segs: &[(u16, u16)]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for &(a, b) in segs {
        if a == b {
            parts.push(a.to_string());
        } else {
            parts.push(format!("{a}–{b}"));
        }
    }
    parts.join(", ")
}

/// Formatiert eine komplette Referenz (Name + Körper) im gewünschten Stil.
pub fn format_reference(book_num: u8, body: &ReferenceBody, style: FormatStyle) -> Option<String> {
    let b = books::book(book_num)?;
    let name = match style {
        FormatStyle::Kurz => b.abbrev.to_string(),
        FormatStyle::Lang => b.name.to_string(),
    };
    Some(format!("{name} {}", format_body(body)))
}

// ---------------------------------------------------------------------------
// Tauri-Befehle (Task 7.7)
// ---------------------------------------------------------------------------

/// Buch-Information für den Picker (ohne Aliase).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookInfo {
    pub number: u8,
    pub name: String,
    pub abbrev: String,
    pub chapters: u16,
}

fn book_info(b: &books::Book) -> BookInfo {
    BookInfo {
        number: b.number,
        name: b.name.to_string(),
        abbrev: b.abbrev.to_string(),
        chapters: b.chapters,
    }
}

/// Kompletter Buchkatalog (66 Einträge) für den Picker und die Offline-Nutzung.
#[tauri::command]
pub fn books_catalog() -> Vec<BookInfo> {
    books::BOOKS.iter().map(book_info).collect()
}

/// Präfix-Suche im Buchkatalog: alle Bücher, deren eine gefaltete Form mit
/// `prefix` beginnt (Picker-Ausløser „Vorschläge ab 3/4/5 Zeichen").
#[tauri::command]
pub fn books_prefix(prefix: String, limit: Option<u32>) -> Vec<BookInfo> {
    let folded = crate::notes::fold_text(&prefix);
    let limit = limit.unwrap_or(30) as usize;
    let mut seen: Vec<u8> = Vec::new();
    let mut out: Vec<BookInfo> = Vec::new();
    for (form, num) in books::all_forms() {
        if !folded.is_empty() && !books::matches_prefix(&form, &folded) {
            continue;
        }
        if seen.contains(&num) {
            continue;
        }
        seen.push(num);
        if let Some(b) = books::book(num) {
            out.push(book_info(b));
        }
        if out.len() >= limit {
            break;
        }
    }
    out.sort_by_key(|b| b.number);
    out
}

/// Ein zum Formatierender Referenseintrag (Buch + Körper).
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatItem {
    pub book: u8,
    pub body: ReferenceBody,
}

/// Parst Referenzen aus Text; Vers-Grenzen werden nur geprüft, wenn die NWT
/// importiert ist (sonst nur Kapitel-Grenzen aus dem Katalog).
#[tauri::command]
pub fn references_parse(
    db: tauri::State<Db>,
    text: String,
) -> Result<ParseResult, AppError> {
    let conn = db.0.lock().map_err(|_| AppError::Locked)?;
    let has_verses: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM bible_verses LIMIT 1)",
            [],
            |row| row.get(0),
        )
        .map_err(AppError::Db)?;
    if !has_verses {
        return Ok(parse_references(&text));
    }
    let result = parse_with_bounds(&text, &|book, chapter| {
        conn.query_row(
            "SELECT MAX(verse) FROM bible_verses WHERE book = ?1 AND chapter = ?2",
            rusqlite::params![book as i64, chapter as i64],
            |row| row.get::<_, Option<i64>>(0),
        )
        .ok()
        .flatten()
        .and_then(|m| u16::try_from(m).ok())
    });
    Ok(result)
}

/// Formatiert Referenzen Liste-Weise (Kurz/Lang) — Source of truth für die
/// Einfüge-Formatierung im Editor.
#[tauri::command]
pub fn references_format(
    items: Vec<FormatItem>,
    style: String,
) -> Result<Vec<String>, AppError> {
    let style = FormatStyle::parse(&style)
        .ok_or_else(|| AppError::InvalidInput(format!("Unbekannter Referenz-Format: {style}")))?;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match format_reference(item.book, &item.body, style) {
            Some(s) => out.push(s),
            None => {
                return Err(AppError::InvalidInput(format!(
                    "Unbekanntes Buch: {}",
                    item.book
                )))
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn einfach_kapitel_vers() {
        let r = parse_references("Johannes 3:16");
        assert_eq!(r.references.len(), 1);
        let r = &r.references[0];
        assert_eq!(r.book, 43);
        assert_eq!(r.body.chapter, 3);
        assert_eq!(r.body.verse_segments, Some(vec![(16, 16)]));
        assert_eq!(r.text, "Johannes 3:16");
    }

    #[test]
    fn komma_chapters_vers() {
        let r = parse_references("Johannes 3,16");
        assert_eq!(r.references.len(), 1);
        assert_eq!(r.references[0].body.verse_segments, Some(vec![(16, 16)]));
    }

    #[test]
    fn kuerzel_und_alias_formen() {
        let cases: [(&str, u8); 12] = [
            ("Ps 23", 19),
            ("Psalm 23", 19),
            ("Psa 23", 19),
            ("1Mo 1:1", 1),
            ("1. Mose 1:1", 1),
            ("1 Mose 1:1", 1),
            ("1 Mo 1:1", 1),
            ("1.Mose 1:1", 1),
            ("1Mose 1:1", 1),
            ("Röm 2", 45),
            ("Röm 2:1", 45),
            ("Joh 3:16", 43),
        ];
        for (input, book) in cases {
            let r = parse_references(input);
            assert_eq!(r.references.len(), 1, "{input}");
            assert_eq!(r.references[0].book, book, "{input}");
        }
    }

    #[test]
    fn gross_kleinschreibung_und_umlaute() {
        let r = parse_references("joHaNNeS 3:16");
        assert_eq!(r.references.len(), 1);
        assert_eq!(r.references[0].book, 43);
        let r = parse_references(" Römer 8:28");
        assert_eq!(r.references[0].book, 45);
        let r = parse_references("SPRÜCHE 1:1");
        assert_eq!(r.references[0].book, 20);
    }

    #[test]
    fn bereiche_und_listen() {
        // Vers-Bereich mit Gedankenstrich.
        let r = parse_references("Psalm 37:10–12");
        assert_eq!(r.references[0].body.verse_segments, Some(vec![(10, 12)]));
        // Vers-Liste mit Komma und Punkt.
        let r = parse_references("Psalm 119:10,12.15");
        assert_eq!(
            r.references[0].body.verse_segments,
            Some(vec![(10, 10), (12, 12), (15, 15)])
        );
        // Kapitel-Bereich.
        let r = parse_references("Jesaja 34-36");
        assert_eq!(r.references[0].body.chapter, 34);
        assert_eq!(r.references[0].body.chapter_end, 36);
        assert_eq!(r.references[0].body.verse_segments, None);
    }

    #[test]
    fn nur_kapitel() {
        let r = parse_references("Rut 4");
        assert_eq!(r.references[0].body.chapter, 4);
        assert_eq!(r.references[0].body.verse_segments, None);
    }

    #[test]
    fn mehrfach_trenner_semikolon_und_zeilenumbruch() {
        let r = parse_references("Johannes 3:16; 1. Johannes 4:8\nRömer 8:28");
        assert_eq!(r.references.len(), 3);
        assert_eq!(r.references[0].book, 43);
        assert_eq!(r.references[1].book, 62);
        assert_eq!(r.references[2].book, 45);
    }

    #[test]
    fn fliesstext_wird_abgelehnt() {
        let r = parse_references("Der Richter kam heute");
        assert!(r.references.is_empty(), "Fließtext ohne Zahl keine Referenz");
        let r = parse_references("Glaube ohne Werke ist tot");
        assert!(r.references.is_empty());
    }

    #[test]
    fn fuera_of_range_wird_abgelehnt() {
        // Johannes hat 21 Kapitel.
        let r = parse_references("Johannes 99:1");
        assert!(r.references.is_empty());
        // Psalm 150 ist das letzte Kapitel.
        let r = parse_references("Psalm 151");
        assert!(r.references.is_empty());
        // Kapitel-Bereich-Ende außerhalb.
        let r = parse_references("Jesaja 34-99");
        assert!(r.references.is_empty());
    }

    #[test]
    fn wortfragmente_werden_nicht_erparscht() {
        let r = parse_references("Johannisbeere 3");
        assert!(r.references.is_empty());
        // Auch als Teil eines längeren Wortes.
        let r = parse_references("Mein Johanneskuchen 3");
        assert!(r.references.is_empty());
    }

    #[test]
    fn tippvorschlag_johannes() {
        let r = parse_references("Johaness 3,16");
        assert!(r.references.is_empty(), "Tippfehler parsed nicht direkt");
        assert_eq!(r.suggestions.len(), 1);
        let s = &r.suggestions[0];
        assert_eq!(s.book, 43);
        assert_eq!(s.name, "Johannes");
        let tail = s.tail.as_ref().unwrap();
        assert_eq!(tail.chapter, 3);
        assert_eq!(tail.verse_segments, Some(vec![(16, 16)]));
        // Spannen für „Übernehmen": Token „Johaness" + Zahl-Teil „3,16",
        // aber nie der umgebende Text.
        assert_eq!(s.token_span, (0, 8));
        assert_eq!(s.span_end, "Johaness 3,16".len());
    }

    #[test]
    fn tippvorschlag_eindeutig_und_begrenzt() {
        // „Psam 119" → Psalm (eindeutig).
        let r = parse_references("Psam 119");
        assert_eq!(r.suggestions.len(), 1);
        assert_eq!(r.suggestions[0].book, 19);
        // Zu weit weg: kein Vorschlag.
        let r = parse_references("Xyzzy 3");
        assert!(r.suggestions.is_empty());
        // Zweideutigkeits-Schutz: „Johannesen"-artige Nähe zu mehreren Büchern
        // darf nie auto-korrigieren — hier nur ein Kandidat nah genug.
        let r = parse_references("Römer 2"); // exakt, kein Vorschlag
        assert!(r.suggestions.is_empty());
    }

    #[test]
    fn tippvorschlag_nie_auto_korrektur() {
        // Der Quelltext bleibt unverändert: parse ändert nichts am Input.
        let text = "Johaness 3,16";
        let r = parse_references(text);
        assert_eq!(text, "Johaness 3,16");
        assert!(r.references.is_empty());
    }

    #[test]
    fn prefix_suche_mit_ordinal_stripping() {
        // „joh" → Johannes + die drei Johannes-Briefe (Spec: Ordinal-Präfix
        // wird entfernt gematcht).
        let nums: Vec<u8> = books_prefix("joh".to_string(), None)
            .iter()
            .map(|b| b.number)
            .collect();
        assert!(nums.contains(&43), "Johannes fehlt: {nums:?}");
        assert!(nums.contains(&62) && nums.contains(&63) && nums.contains(&64));
        // „mos" → 1. und 2. Mose (über Alias „mose" bzw. „2. mose").
        let mos: Vec<u8> = books_prefix("mos".to_string(), None)
            .iter()
            .map(|b| b.number)
            .collect();
        assert!(mos.contains(&1) && mos.contains(&2), "{mos:?}");
        // „ps" → eindeutig Psalm.
        let ps: Vec<u8> = books_prefix("ps".to_string(), None)
            .iter()
            .map(|b| b.number)
            .collect();
        assert_eq!(ps, vec![19]);
        // Leerer Präfix → Katalog; Limit wirkt.
        assert_eq!(books_prefix(String::new(), Some(5)).len(), 5);
        // Unmögliches Präfix → nichts.
        assert!(books_prefix("xqh".to_string(), None).is_empty());
    }

    #[test]
    fn vers_grenzen_mit_nwt() {
        // Simulierte Grenzen: Psalm 119 hat max. 24 Verse pro Kapitel.
        let bounds = |book: u8, chapter: u16| -> Option<u16> {
            if book == 19 && chapter == 119 {
                Some(24)
            } else {
                None
            }
        };
        let r = parse_with_bounds("Psalm 119:24", &bounds);
        assert_eq!(r.references.len(), 1, "Vers 24 ist am Limit erlaubt");
        let r = parse_with_bounds("Psalm 119:25", &bounds);
        assert!(r.references.is_empty(), "Vers 25 außerhalb des Bereichs");
        let r = parse_with_bounds("Psalm 119:23–25", &bounds);
        assert!(r.references.is_empty(), "Bereich-Ende außerhalb des Bereichs");
    }

    #[test]
    fn formatierung_kurz_lang() {
        let body = ReferenceBody {
            chapter: 37,
            chapter_end: 37,
            verse_segments: Some(vec![(10, 12)]),
        };
        assert_eq!(format_reference(19, &body, FormatStyle::Kurz).unwrap(), "Ps 37:10–12");
        assert_eq!(format_reference(19, &body, FormatStyle::Lang).unwrap(), "Psalm 37:10–12");
        // Nur Kapitel.
        let body = ReferenceBody {
            chapter: 23,
            chapter_end: 23,
            verse_segments: None,
        };
        assert_eq!(format_reference(19, &body, FormatStyle::Kurz).unwrap(), "Ps 23");
        assert_eq!(format_reference(19, &body, FormatStyle::Lang).unwrap(), "Psalm 23");
        // Ordinal-Buch.
        let body = ReferenceBody {
            chapter: 1,
            chapter_end: 1,
            verse_segments: Some(vec![(1, 1)]),
        };
        assert_eq!(format_reference(1, &body, FormatStyle::Kurz).unwrap(), "1Mo 1:1");
        assert_eq!(format_reference(1, &body, FormatStyle::Lang).unwrap(), "1. Mose 1:1");
        // Vers-Liste.
        let body = ReferenceBody {
            chapter: 119,
            chapter_end: 119,
            verse_segments: Some(vec![(10, 10), (12, 12)]),
        };
        assert_eq!(format_reference(19, &body, FormatStyle::Kurz).unwrap(), "Ps 119:10, 12");
    }

    #[test]
    fn bounded_dl_verhaelt_sich_richtig() {
        assert_eq!(bounded_dl("johannes", "johannes", 2), 0);
        assert_eq!(bounded_dl("pslam", "psalm", 2), 1); // echte Transposition
        assert_eq!(bounded_dl("psalm", "psam", 2), 1); // Löschen
        assert_eq!(bounded_dl("mose", "moise", 1), 1); // Einfügen
        // „johaness" → „johannes" ist KEINE Transposition (beide 8 Zeichen,
        // OSA-Distanz 2) — der Schwellwert für lange Wörter ist 2, also noch
        // im Bereich.
        assert_eq!(bounded_dl("johaness", "johannes", 2), 2);
        // Early-Exit liefert max+1.
        assert_eq!(bounded_dl("abc", "xyz", 2), 3);
        assert_eq!(bounded_dl("a", "abcdef", 1), 2);
    }

    #[test]
    fn parse_tail_mit_kapitel_bereich() {
        // Bereich wie im Haupt-Parser: „1-3" → Kapitel 1–3, ohne Verse.
        let body = parse_tail("1-3", 19).unwrap();
        assert_eq!(body.chapter, 1);
        assert_eq!(body.chapter_end, 3);
        assert_eq!(body.verse_segments, None);
        // Gedankenstrich geht ebenfalls.
        let body = parse_tail("1–3", 19).unwrap();
        assert_eq!(body.chapter_end, 3);
        // Bereich mit Versen dahinter.
        let body = parse_tail("37-38:5", 19).unwrap();
        assert_eq!(body.chapter, 37);
        assert_eq!(body.chapter_end, 38);
        assert_eq!(body.verse_segments, Some(vec![(5, 5)]));
        // Bereichsende außerhalb des Buchs → unbrauchbar.
        assert!(parse_tail("1-200", 19).is_none());
        // Rückwärts-Bereich wird wie im Haupt-Parser ignoriert (Kapitel-only).
        let body = parse_tail("3-1", 19).unwrap();
        assert_eq!(body.chapter, 3);
        assert_eq!(body.chapter_end, 3);
    }

    #[test]
    fn spans_fuer_inline_dekoration() {
        let text = "Siehe Johannes 3:16 und Römer 8:28.";
        let r = parse_references(text);
        assert_eq!(r.references.len(), 2);
        for r in &r.references {
            let (s, e) = r.span;
            assert_eq!(text[s..e].trim(), r.text.as_str());
        }
        assert_eq!(&text[r.references[0].span.0..r.references[0].span.1], "Johannes 3:16");
    }

    #[test]
    fn psalm_119_hat_150_kapitel_im_katalog() {
        // Quelletest: Katalog-Grenze, nicht Parser.
        let r = parse_references("Psalm 150:1");
        assert_eq!(r.references.len(), 1);
        let r = parse_references("Psalm 151:1");
        assert!(r.references.is_empty());
    }
}