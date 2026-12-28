//! Statischer Katalog der 66 Bibelbücher (NWT-Reihenfolge, Task 7.1).
//!
//! Quelle der Wahrheit für Buchnummern, kanonische deutsche Namen,
//! Standardkürzel, Kapitelzahlen und akzeptierte Aliase/Abkürzungen.
//! Die Faltung (NFC + Kleinschreibung + Umlaut-Faltung) passiert zentral in
//! `crate::fold`, damit Aliase wie „Röm“ und „Röm 2“ konsistent matchen.

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Zentrale Faltung (wie im Notiz-Suchindex): Kleinschreibung, Diakritika weg,
/// ß→ss. Aliase sind deshalb schon gefaltet im Katalog hinterlegt.
fn fold(s: &str) -> String {
    crate::notes::fold_text(s)
}

/// Ein Buch im Katalog.
#[derive(Debug, Clone)]
pub struct Book {
    /// Kanonische Nummer 1–66 (NWT-Reihenfolge).
    pub number: u8,
    /// Kanonischer deutscher Name, z. B. „1. Mose“.
    pub name: &'static str,
    /// Standardkürzel ohne Punkt, z. B. „1Mo“ oder „Psalm“.
    pub abbrev: &'static str,
    /// Anzahl Kapitel für Kapitel-Grenzen und den Kapitel-Picker.
    pub chapters: u16,
    /// Faltbare Aliase (ohne Punkt, Kleinbuchstaben, ß→ss gefaltet):
    /// Standardkürzel (ohne Punkt), Langform (ohne Punkt) und Aliase.
    pub aliases: &'static [&'static str],
}

impl Book {
    /// Alle Falldarstellungen dieses Buchs (für Match-Tabellen): Alias,
    /// Langform ohne Punkt und Kürzel ohne Punkt — gefaltet.
    fn folded_forms(&self) -> Vec<String> {
        let mut forms: Vec<String> = Vec::new();
        for alias in self.aliases {
            let f = fold(alias);
            if !forms.contains(&f) {
                forms.push(f);
            }
        }
        // Langform ohne Punkt nachfüllen, falls nicht schon vorhanden.
        let lang = fold(&self.name.replace('.', ""));
        if !forms.contains(&lang) {
            forms.push(lang);
        }
        let short = fold(&self.abbrev.replace('.', ""));
        if !forms.contains(&short) {
            forms.push(short);
        }
        forms
    }
}

macro_rules! book {
    ($number:expr, $name:expr, $abbrev:expr, $chapters:expr, $aliases:expr) => {
        Book {
            number: $number,
            name: $name,
            abbrev: $abbrev,
            chapters: $chapters,
            aliases: $aliases,
        }
    };
}

/// Der statische Katalog in kanonischer Reihenfolge (1–66).
pub const BOOKS: [Book; 66] = [
    // Hebräische Schriften (39).
    book!(1, "1. Mose", "1Mo", 50, &["1mo", "1. mose", "1 mose", "mose", "genesis", "gen"]),
    book!(2, "2. Mose", "2Mo", 40, &["2mo", "2. mose", "2 mose", "exodus", "ex", "2. buch mose"]),
    book!(3, "3. Mose", "3Mo", 27, &["3mo", "3. mose", "3 mose", "leviticus", "lev", "3. buch mose"]),
    book!(4, "4. Mose", "4Mo", 36, &["4mo", "4. mose", "4 mose", "numbers", "num", "4. buch mose"]),
    book!(5, "5. Mose", "5Mo", 34, &["5mo", "5. mose", "5 mose", "deuteronomy", "deut", "dtn", "5. buch mose"]),
    book!(6, "Josua", "Jos", 24, &["jos", "josua"]),
    book!(7, "Richter", "Ri", 21, &["ri", "richter", "richter buch"]),
    book!(8, "Rut", "Ru", 4, &["ru", "rut", "ruth"]),
    book!(9, "1. Samuel", "1Sa", 31, &["1sa", "1. samuel", "1 samuel", "samuel", "1. buch samuel"]),
    book!(10, "2. Samuel", "2Sa", 24, &["2sa", "2. samuel", "2 samuel", "2. buch samuel"]),
    book!(11, "1. Könige", "1Ki", 22, &["1ki", "1. könige", "1 könige", "könige", "1. buch könige"]),
    book!(12, "2. Könige", "2Ki", 25, &["2ki", "2. könige", "2 könige", "2. buch könige"]),
    book!(13, "1. Chronik", "1Ch", 29, &["1ch", "1. chronik", "1 chronik", "chronik", "1. buch chronik", "1. chronika", "1 chronika", "chronika"]),
    book!(14, "2. Chronik", "2Ch", 36, &["2ch", "2. chronik", "2 chronik", "2. buch chronik", "2. chronika", "2 chronika"]),
    book!(15, "Esra", "Es", 10, &["es", "esra", "esra buch"]),
    book!(16, "Nehemia", "Ne", 13, &["ne", "nehemia"]),
    book!(17, "Ester", "Esth", 10, &["esth", "ester", "est", "esther"]),
    book!(18, "Hiob", "Hi", 42, &["hi", "hiob"]),
    book!(19, "Psalm", "Ps", 150, &["ps", "psalm", "psa", "psalmen"]),
    book!(20, "Sprüche", "Spr", 31, &["spr", "sprüche", "sprueche", "prüche", "sprueche buch"]),
    book!(21, "Prediger", "Pred", 12, &["pred", "prediger"]),
    book!(22, "Hoheslied", "Hld", 8, &["hld", "hohes lied", "hoheslied", "hohelied"]),
    book!(23, "Jesaja", "Jes", 66, &["jes", "jesaja"]),
    book!(24, "Jeremia", "Jer", 52, &["jer", "jeremia"]),
    book!(25, "Klagelieder", "Kgl", 5, &["kgl", "klagelieder"]),
    book!(26, "Hesekiel", "Hes", 48, &["hes", "hesekiel", "hezekiel"]),
    book!(27, "Daniel", "Dan", 12, &["dan", "daniel"]),
    book!(28, "Hosea", "Hos", 14, &["hos", "hosea"]),
    book!(29, "Joel", "Joel", 3, &["joel", "joel buch"]),
    book!(30, "Amos", "Am", 9, &["am", "amos"]),
    book!(31, "Obadja", "Ob", 1, &["ob", "obadja", "obadia"]),
    book!(32, "Jona", "Jon", 4, &["jon", "jona"]),
    book!(33, "Micha", "Mi", 7, &["mi", "micha"]),
    book!(34, "Nahum", "Na", 3, &["na", "nahum"]),
    book!(35, "Habakuk", "Hab", 3, &["hab", "habakuk"]),
    book!(36, "Zefanja", "Zef", 3, &["zef", "zefanja", "zephanja"]),
    book!(37, "Haggaï", "Hag", 2, &["hag", "haggai", "haggaï"]),
    book!(38, "Sacharja", "Sach", 14, &["sach", "sacharja", "sacharia"]),
    book!(39, "Maleachi", "Mal", 4, &["mal", "maleachi", "malechia"]),
    // Christliche griechische Schriften (27).
    book!(40, "Matthäus", "Mtt", 28, &["mtt", "matthäus", "matthaeus", "mt"]),
    book!(41, "Markus", "Mrk", 16, &["mrk", "markus", "mk"]),
    book!(42, "Lukas", "Luk", 24, &["luk", "lukas", "lk", "lc"]),
    book!(43, "Johannes", "Joh", 21, &["joh", "johannes"]),
    book!(44, "Apostelgeschichte", "Apg", 28, &["apg", "apostelgeschichte", "apostelgesch"]),
    book!(45, "Römer", "Röm", 16, &["röm", "romer", "rm", "ro", "römerbrief"]),
    book!(46, "1. Korinther", "1Kor", 16, &["1kor", "1. korinther", "1 korinther", "korinther", "1. buch korinther"]),
    book!(47, "2. Korinther", "2Kor", 13, &["2kor", "2. korinther", "2 korinther", "2. buch korinther"]),
    book!(48, "Galater", "Gal", 6, &["gal", "galater"]),
    book!(49, "Efeser", "Eph", 6, &["eph", "efeser", "epheser"]),
    book!(50, "Philipper", "Phil", 4, &["phil", "philipper"]),
    book!(51, "Kolosser", "Kol", 4, &["kol", "kolosser"]),
    book!(52, "1. Thessalonicher", "1Thess", 5, &["1thess", "1. thessalonicher", "1 thessalonicher", "thessalonicher", "1. buch thessalonicher"]),
    book!(53, "2. Thessalonicher", "2Thess", 3, &["2thess", "2. thessalonicher", "2 thessalonicher", "2. buch thessalonicher"]),
    book!(54, "1. Timotheus", "1Tim", 6, &["1tim", "1. timotheus", "1 timotheus", "timotheus", "1. buch timotheus"]),
    book!(55, "2. Timotheus", "2Tim", 4, &["2tim", "2. timotheus", "2 timotheus", "2. buch timotheus"]),
    book!(56, "Titus", "Tit", 3, &["tit", "titus"]),
    book!(57, "Philemon", "Phm", 1, &["phm", "philemon"]),
    book!(58, "Hebräer", "Hebr", 13, &["hebr", "hebräer", "hebraer", "hebräerbrief"]),
    book!(59, "Jakobus", "Jak", 5, &["jak", "jakobus"]),
    book!(60, "1. Petrus", "1Petr", 5, &["1petr", "1. petrus", "1 petrus", "petrus", "1. buch petrus"]),
    book!(61, "2. Petrus", "2Petr", 3, &["2petr", "2. petrus", "2 petrus", "2. buch petrus"]),
    book!(62, "1. Johannes", "1Joh", 5, &["1joh", "1. johannes", "1 johannes", "1. buch johannes"]),
    book!(63, "2. Johannes", "2Joh", 1, &["2joh", "2. johannes", "2 johannes", "2. buch johannes"]),
    book!(64, "3. Johannes", "3Joh", 1, &["3joh", "3. johannes", "3 johannes", "3. buch johannes"]),
    book!(65, "Judas", "Jud", 1, &["jud", "judas", "judas brief"]),
    book!(66, "Offenbarung", "Off", 22, &["off", "offenbarung", "offenbarung Johannes"]),
];

/// Lookup-Tabelle: gefaltete Form → Buchnummer. Einmalig pro Prozess gebaut
/// (66 Einträge) und damit der einzige Match-Pfad.
static MATCH_INDEX: OnceLock<BTreeMap<String, u8>> = OnceLock::new();

fn match_index() -> &'static BTreeMap<String, u8> {
    MATCH_INDEX.get_or_init(build_match_index)
}

fn build_match_index() -> BTreeMap<String, u8> {
    let mut m: BTreeMap<String, u8> = BTreeMap::new();
    for b in BOOKS.iter() {
        for form in b.folded_forms() {
            // Bei Kollisionen (sollte nicht vorkommen) gewinnt das erste Buch.
            m.entry(form).or_insert(b.number);
        }
    }
    m
}

/// Löst eine (bereits gefaltete) Buchform auf die Buchnummer auf.
/// Whole-word-Handling passiert aufrufend (Tokenisierung in references.rs).
pub fn resolve_folded(form: &str) -> Option<u8> {
    match_index().get(form).copied()
}

/// Buchdaten zu einer Nummer.
pub fn book(number: u8) -> Option<&'static Book> {
    BOOKS.iter().find(|b| b.number == number)
}

/// Alle bekannten gefalteten Formen sortiert (für die Präfix-Suche im Picker).
pub fn all_forms() -> Vec<(String, u8)> {
    let mut v: Vec<(String, u8)> = match_index().iter().map(|(k, v)| (k.clone(), *v)).collect();
    v.sort();
    v
}

/// Präfix-Match für den Picker (Task 7.7/7.8): Eine (bereits gefaltete) Form
/// passt, wenn sie direkt mit `folded` beginnt — oder wenn ihr Ordinal-Präfix
/// („1. ", „2 ", „3") entfernt ist und der Rest damit beginnt. So findet
/// „joh" auch „1. Johannes", und „mos" findet „2. Mose" über „2. mose".
pub fn matches_prefix(form: &str, folded: &str) -> bool {
    if form.starts_with(folded) {
        return true;
    }
    let bytes = form.as_bytes();
    let mut i = 0usize;
    let mut digits = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() && digits < 3 {
        i += 1;
        digits += 1;
    }
    if digits == 0 {
        return false;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
    }
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    form[i..].starts_with(folded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_prefix_entfernt_ordinal_präfix() {
        // Direkt-Match.
        assert!(matches_prefix("johannes", "joh"));
        assert!(matches_prefix("johannes", "johannes"));
        assert!(!matches_prefix("johannes", "xoh"));
        // Nach Entfernen des Ordinal-Präfix („1. ", „1 ", „2").
        assert!(matches_prefix("1. johannes", "joh"));
        assert!(matches_prefix("1 johannes", "joh"));
        assert!(matches_prefix("2. mose", "mos"));
        assert!(matches_prefix("3. johannes", "3"));
        // Ohne Ordinalzahl: kein Streifen.
        assert!(!matches_prefix("mose", "1"));
    }

    #[test]
    fn katalog_hat_66_buecher_eindeutige_nummern() {
        assert_eq!(BOOKS.len(), 66);
        let mut nums: Vec<u8> = BOOKS.iter().map(|b| b.number).collect();
        nums.sort_unstable();
        nums.dedup();
        assert_eq!(nums.len(), 66);
        assert_eq!(nums.first(), Some(&1));
        assert_eq!(nums.last(), Some(&66));
    }

    #[test]
    fn alle_buecher_sind_aufloesbar() {
        for b in BOOKS.iter() {
            // Kanonischer Name (gealtet, mit Punkt) muss matchen.
            let folded = fold(b.name);
            assert_eq!(resolve_folded(&folded), Some(b.number), "Name {}", b.name);
            // Kürzel ohne Punkt.
            let short = fold(&b.abbrev.replace('.', ""));
            assert_eq!(resolve_folded(&short), Some(b.number), "Kürzel {}", b.abbrev);
        }
    }

    #[test]
    fn representative_formen_matchen() {
        // 1. Mose: Alle Varianten.
        for form in ["1. mose", "1mo", "1 mose", "mose", "genesis", "gen"] {
            assert_eq!(resolve_folded(form), Some(1), "{form}");
        }
        // Psalm: Ps/Psa/Psalm.
        for form in ["ps", "psa", "psalm"] {
            assert_eq!(resolve_folded(form), Some(19), "{form}");
        }
        // Johannes: Joh.
        assert_eq!(resolve_folded("joh"), Some(43));
        // Römer: Rohtexte werden vor der Auflösung gefaltet (Faltung macht
        // ü→u), daher muss auch die Testeingabe erst `fold` durchlaufen.
        assert_eq!(resolve_folded(&fold("röm")), Some(45));
        assert_eq!(resolve_folded(&fold("rom")), Some(45));
        assert_eq!(resolve_folded(&fold("römer")), Some(45));
        // 1. Johannes vs. Johannes:getrennt.
        assert_eq!(resolve_folded("1. johannes"), Some(62));
        assert_eq!(resolve_folded("1joh"), Some(62));
        // Alternative Schreibweisen in EPUB-Ausgaben (Editions-Varianten):
        // „Ruth“, „1./2. Chronika“, „Esther“, „Epheser“ müssen matchen.
        assert_eq!(resolve_folded("ruth"), Some(8));
        assert_eq!(resolve_folded("1. chronika"), Some(13));
        assert_eq!(resolve_folded("1 chronika"), Some(13));
        assert_eq!(resolve_folded("chronika"), Some(13));
        assert_eq!(resolve_folded("2. chronika"), Some(14));
        assert_eq!(resolve_folded("2 chronika"), Some(14));
        assert_eq!(resolve_folded("esther"), Some(17));
        assert_eq!(resolve_folded("epheser"), Some(49));
        // Psalm 119 hat 150 Kapitel (bekannter Extremwert).
        assert_eq!(book(19).unwrap().chapters, 150);
        // Obadja: 1 Kapitel.
        assert_eq!(book(31).unwrap().chapters, 1);
        // Summe Kapitel = 1189 (Standard-Bibel mit Joel 3, nachvollziehbar).
        let sum: u32 = BOOKS.iter().map(|b| b.chapters as u32).sum();
        assert_eq!(sum, 1189);
    }

    #[test]
    fn umlaut_faltung_ist_konsistent() {
        // „Hoheslied“ ohne Umlaut matcht trotzdem.
        assert_eq!(resolve_folded("hoheslied"), Some(22));
        assert_eq!(resolve_folded("hohes lied"), Some(22));
        // „Sprüche“ → sprueche.
        assert_eq!(resolve_folded("sprueche"), Some(20));
        // „Matthäus“ → matthaeus.
        assert_eq!(resolve_folded("matthaeus"), Some(40));
    }

    #[test]
    fn unbekannte_form_liefert_nichts() {
        assert_eq!(resolve_folded("johannisbeere"), None);
        assert_eq!(resolve_folded("99"), None);
        assert_eq!(resolve_folded(""), None);
    }

    #[test]
    fn prefix_suche_findet_buecher() {
        // „ps" → nur Psalm (alle Formen desselben Buchs dedupliziert).
        let forms: Vec<u8> = {
            let folded = crate::notes::fold_text("ps");
            let mut seen = Vec::new();
            for (form, num) in all_forms() {
                if form.starts_with(&folded) && !seen.contains(&num) {
                    seen.push(num);
                }
            }
            seen
        };
        assert_eq!(forms, vec![19]);
        // „1" → alle Ordinal-Bücher (1., 2., 3.), mehr als eines.
        let mut ones = Vec::new();
        for (form, num) in all_forms() {
            if form.starts_with('1') && !ones.contains(&num) {
                ones.push(num);
            }
        }
        assert!(ones.len() >= 8, "Ordinal-Bücher fehlen: {ones:?}");
        // „joh" → Johannes (eindeutig unter den Buchanfang-Formen).
        let folded = crate::notes::fold_text("joh");
        let mut joh = Vec::new();
        for (form, num) in all_forms() {
            if form.starts_with(&folded) && !joh.contains(&num) {
                joh.push(num);
            }
        }
        assert!(joh.contains(&43), "Johannes fehlt bei Präfix joh: {joh:?}");
    }
}