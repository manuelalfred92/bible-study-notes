/**
 * TypeScript-Spiegel der Rust-Referenz-Engine (Task-Gruppe 7).
 *
 * Quelle der Wahrheit im Betrieb ist Rust (`src-tauri/src/books.rs` +
 * `references.rs` über die Tauri-Befehle `books_catalog`, `books_prefix`,
 * `references_parse`, `references_format`). Dieses Modul ist der
 * Nicht-Tauri-Fallback (Browser-Vorschau, jsdom-Tests) und muss sich in
 * Katalog, Parser, Tipp-Vorschlägen und Formatierung 1:1 verhalten —
 * Änderungen an der Rust-Engine hier nachziehen.
 *
 * Spannengrenzen: Rust liefert Byte-Offset, TS liefert UTF-16-Indizes
 * (String-Indizes). Für die UI (ProseMirror-Positionen, Caret-Token) sind
 * String-Indizes direkt verwertbar.
 */

// ---------------------------------------------------------------------------
// Katalog (Spiegel von src-tauri/src/books.rs)
// ---------------------------------------------------------------------------

export interface BookInfo {
  number: number;
  name: string;
  abbrev: string;
  chapters: number;
}

interface BookEntry extends BookInfo {
  aliases: string[];
}

/** Faltung wie `notes::fold_text`: ß/ẞ→ss, Kleinschreibung, Diakritika weg. */
export function foldText(text: string): string {
  return text
    .replaceAll("ß", "ss")
    .replaceAll("ẞ", "ss")
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");
}

/** Der statische Katalog in kanonischer Reihenfolge (1–66). */
export const BOOKS: readonly BookEntry[] = [
  { number: 1, name: "1. Mose", abbrev: "1Mo", chapters: 50, aliases: ["1mo", "1. mose", "1 mose", "mose", "genesis", "gen"] },
  { number: 2, name: "2. Mose", abbrev: "2Mo", chapters: 40, aliases: ["2mo", "2. mose", "2 mose", "exodus", "ex", "2. buch mose"] },
  { number: 3, name: "3. Mose", abbrev: "3Mo", chapters: 27, aliases: ["3mo", "3. mose", "3 mose", "leviticus", "lev", "3. buch mose"] },
  { number: 4, name: "4. Mose", abbrev: "4Mo", chapters: 36, aliases: ["4mo", "4. mose", "4 mose", "numbers", "num", "4. buch mose"] },
  { number: 5, name: "5. Mose", abbrev: "5Mo", chapters: 34, aliases: ["5mo", "5. mose", "5 mose", "deuteronomy", "deut", "dtn", "5. buch mose"] },
  { number: 6, name: "Josua", abbrev: "Jos", chapters: 24, aliases: ["jos", "josua"] },
  { number: 7, name: "Richter", abbrev: "Ri", chapters: 21, aliases: ["ri", "richter", "richter buch"] },
  { number: 8, name: "Rut", abbrev: "Ru", chapters: 4, aliases: ["ru", "rut"] },
  { number: 9, name: "1. Samuel", abbrev: "1Sa", chapters: 31, aliases: ["1sa", "1. samuel", "1 samuel", "samuel", "1. buch samuel"] },
  { number: 10, name: "2. Samuel", abbrev: "2Sa", chapters: 24, aliases: ["2sa", "2. samuel", "2 samuel", "2. buch samuel"] },
  { number: 11, name: "1. Könige", abbrev: "1Ki", chapters: 22, aliases: ["1ki", "1. könige", "1 könige", "könige", "1. buch könige"] },
  { number: 12, name: "2. Könige", abbrev: "2Ki", chapters: 25, aliases: ["2ki", "2. könige", "2 könige", "2. buch könige"] },
  { number: 13, name: "1. Chronik", abbrev: "1Ch", chapters: 29, aliases: ["1ch", "1. chronik", "1 chronik", "chronik", "1. buch chronik"] },
  { number: 14, name: "2. Chronik", abbrev: "2Ch", chapters: 36, aliases: ["2ch", "2. chronik", "2 chronik", "2. buch chronik"] },
  { number: 15, name: "Esra", abbrev: "Es", chapters: 10, aliases: ["es", "esra", "esra buch"] },
  { number: 16, name: "Nehemia", abbrev: "Ne", chapters: 13, aliases: ["ne", "nehemia"] },
  { number: 17, name: "Ester", abbrev: "Esth", chapters: 10, aliases: ["esth", "ester", "est"] },
  { number: 18, name: "Hiob", abbrev: "Hi", chapters: 42, aliases: ["hi", "hiob"] },
  { number: 19, name: "Psalm", abbrev: "Ps", chapters: 150, aliases: ["ps", "psalm", "psa", "psalmen"] },
  { number: 20, name: "Sprüche", abbrev: "Spr", chapters: 31, aliases: ["spr", "sprüche", "sprueche", "prüche", "sprueche buch"] },
  { number: 21, name: "Prediger", abbrev: "Pred", chapters: 12, aliases: ["pred", "prediger"] },
  { number: 22, name: "Hoheslied", abbrev: "Hld", chapters: 8, aliases: ["hld", "hohes lied", "hoheslied", "hohelied"] },
  { number: 23, name: "Jesaja", abbrev: "Jes", chapters: 66, aliases: ["jes", "jesaja"] },
  { number: 24, name: "Jeremia", abbrev: "Jer", chapters: 52, aliases: ["jer", "jeremia"] },
  { number: 25, name: "Klagelieder", abbrev: "Kgl", chapters: 5, aliases: ["kgl", "klagelieder"] },
  { number: 26, name: "Hesekiel", abbrev: "Hes", chapters: 48, aliases: ["hes", "hesekiel", "hezekiel"] },
  { number: 27, name: "Daniel", abbrev: "Dan", chapters: 12, aliases: ["dan", "daniel"] },
  { number: 28, name: "Hosea", abbrev: "Hos", chapters: 14, aliases: ["hos", "hosea"] },
  { number: 29, name: "Joel", abbrev: "Joel", chapters: 3, aliases: ["joel", "joel buch"] },
  { number: 30, name: "Amos", abbrev: "Am", chapters: 9, aliases: ["am", "amos"] },
  { number: 31, name: "Obadja", abbrev: "Ob", chapters: 1, aliases: ["ob", "obadja", "obadia"] },
  { number: 32, name: "Jona", abbrev: "Jon", chapters: 4, aliases: ["jon", "jona"] },
  { number: 33, name: "Micha", abbrev: "Mi", chapters: 7, aliases: ["mi", "micha"] },
  { number: 34, name: "Nahum", abbrev: "Na", chapters: 3, aliases: ["na", "nahum"] },
  { number: 35, name: "Habakuk", abbrev: "Hab", chapters: 3, aliases: ["hab", "habakuk"] },
  { number: 36, name: "Zefanja", abbrev: "Zef", chapters: 3, aliases: ["zef", "zefanja", "zephanja"] },
  { number: 37, name: "Haggaï", abbrev: "Hag", chapters: 2, aliases: ["hag", "haggai", "haggaï"] },
  { number: 38, name: "Sacharja", abbrev: "Sach", chapters: 14, aliases: ["sach", "sacharja", "sacharia"] },
  { number: 39, name: "Maleachi", abbrev: "Mal", chapters: 4, aliases: ["mal", "maleachi", "malechia"] },
  { number: 40, name: "Matthäus", abbrev: "Mtt", chapters: 28, aliases: ["mtt", "matthäus", "matthaeus", "mt"] },
  { number: 41, name: "Markus", abbrev: "Mrk", chapters: 16, aliases: ["mrk", "markus", "mk"] },
  { number: 42, name: "Lukas", abbrev: "Luk", chapters: 24, aliases: ["luk", "lukas", "lk", "lc"] },
  { number: 43, name: "Johannes", abbrev: "Joh", chapters: 21, aliases: ["joh", "johannes"] },
  { number: 44, name: "Apostelgeschichte", abbrev: "Apg", chapters: 28, aliases: ["apg", "apostelgeschichte", "apostelgesch"] },
  { number: 45, name: "Römer", abbrev: "Röm", chapters: 16, aliases: ["röm", "romer", "rm", "ro", "römerbrief"] },
  { number: 46, name: "1. Korinther", abbrev: "1Kor", chapters: 16, aliases: ["1kor", "1. korinther", "1 korinther", "korinther", "1. buch korinther"] },
  { number: 47, name: "2. Korinther", abbrev: "2Kor", chapters: 13, aliases: ["2kor", "2. korinther", "2 korinther", "2. buch korinther"] },
  { number: 48, name: "Galater", abbrev: "Gal", chapters: 6, aliases: ["gal", "galater"] },
  { number: 49, name: "Efeser", abbrev: "Eph", chapters: 6, aliases: ["eph", "efeser"] },
  { number: 50, name: "Philipper", abbrev: "Phil", chapters: 4, aliases: ["phil", "philipper"] },
  { number: 51, name: "Kolosser", abbrev: "Kol", chapters: 4, aliases: ["kol", "kolosser"] },
  { number: 52, name: "1. Thessalonicher", abbrev: "1Thess", chapters: 5, aliases: ["1thess", "1. thessalonicher", "1 thessalonicher", "thessalonicher", "1. buch thessalonicher"] },
  { number: 53, name: "2. Thessalonicher", abbrev: "2Thess", chapters: 3, aliases: ["2thess", "2. thessalonicher", "2 thessalonicher", "2. buch thessalonicher"] },
  { number: 54, name: "1. Timotheus", abbrev: "1Tim", chapters: 6, aliases: ["1tim", "1. timotheus", "1 timotheus", "timotheus", "1. buch timotheus"] },
  { number: 55, name: "2. Timotheus", abbrev: "2Tim", chapters: 4, aliases: ["2tim", "2. timotheus", "2 timotheus", "2. buch timotheus"] },
  { number: 56, name: "Titus", abbrev: "Tit", chapters: 3, aliases: ["tit", "titus"] },
  { number: 57, name: "Philemon", abbrev: "Phm", chapters: 1, aliases: ["phm", "philemon"] },
  { number: 58, name: "Hebräer", abbrev: "Hebr", chapters: 13, aliases: ["hebr", "hebräer", "hebraer", "hebräerbrief"] },
  { number: 59, name: "Jakobus", abbrev: "Jak", chapters: 5, aliases: ["jak", "jakobus"] },
  { number: 60, name: "1. Petrus", abbrev: "1Petr", chapters: 5, aliases: ["1petr", "1. petrus", "1 petrus", "petrus", "1. buch petrus"] },
  { number: 61, name: "2. Petrus", abbrev: "2Petr", chapters: 3, aliases: ["2petr", "2. petrus", "2 petrus", "2. buch petrus"] },
  { number: 62, name: "1. Johannes", abbrev: "1Joh", chapters: 5, aliases: ["1joh", "1. johannes", "1 johannes", "1. buch johannes"] },
  { number: 63, name: "2. Johannes", abbrev: "2Joh", chapters: 1, aliases: ["2joh", "2. johannes", "2 johannes", "2. buch johannes"] },
  { number: 64, name: "3. Johannes", abbrev: "3Joh", chapters: 1, aliases: ["3joh", "3. johannes", "3 johannes", "3. buch johannes"] },
  { number: 65, name: "Judas", abbrev: "Jud", chapters: 1, aliases: ["jud", "judas", "judas brief"] },
  { number: 66, name: "Offenbarung", abbrev: "Off", chapters: 22, aliases: ["off", "offenbarung", "offenbarung Johannes"] },
];

/** Alle gefalteten Formen eines Buchs (Alias, Langform, Kürzel — wie Rust). */
function foldedForms(b: BookEntry): string[] {
  const forms: string[] = [];
  for (const alias of b.aliases) {
    const f = foldText(alias);
    if (!forms.includes(f)) forms.push(f);
  }
  const lang = foldText(b.name.replaceAll(".", ""));
  if (!forms.includes(lang)) forms.push(lang);
  const short = foldText(b.abbrev.replaceAll(".", ""));
  if (!forms.includes(short)) forms.push(short);
  return forms;
}

let matchIndex: Map<string, number> | null = null;

function buildMatchIndex(): Map<string, number> {
  const m = new Map<string, number>();
  for (const b of BOOKS) {
    for (const form of foldedForms(b)) {
      // Bei Kollisionen gewinnt das erste Buch (wie Rust `or_insert`).
      if (!m.has(form)) m.set(form, b.number);
    }
  }
  return m;
}

function index(): Map<string, number> {
  if (!matchIndex) matchIndex = buildMatchIndex();
  return matchIndex;
}

/** Löst eine (bereits gefaltete) Buchform auf die Buchnummer auf. */
export function resolveFolded(form: string): number | null {
  return index().get(form) ?? null;
}

/** Buchdaten zu einer Nummer. */
export function book(number: number): BookEntry | null {
  return BOOKS.find((b) => b.number === number) ?? null;
}

/** Alle bekannten gefalteten Formen sortiert (Präfix-Suche im Picker). */
export function allForms(): [string, number][] {
  return [...index().entries()].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
}

/** Präfix-Suche: Bücher, deren eine gefaltete Form mit `prefix` beginnt. */
/**
 * Präfix-Match (Spiegel von `books::matches_prefix`): eine gefaltete Form
 * passt direkt oder nach Entfernen ihres Ordinal-Präfix („1. ", „2 ").
 */
function formMatchesPrefix(form: string, folded: string): boolean {
  if (form.startsWith(folded)) return true;
  let i = 0;
  let digits = 0;
  while (i < form.length && form[i] >= "0" && form[i] <= "9" && digits < 3) {
    i += 1;
    digits += 1;
  }
  if (digits === 0) return false;
  if (form[i] === ".") i += 1;
  while (form[i] === " " || form[i] === "\t") i += 1;
  return form.slice(i).startsWith(folded);
}

export function booksByPrefix(prefix: string, limit = 30): BookInfo[] {
  const folded = foldText(prefix);
  const seen = new Set<number>();
  const out: BookInfo[] = [];
  for (const [form, num] of allForms()) {
    if (folded !== "" && !formMatchesPrefix(form, folded)) continue;
    if (seen.has(num)) continue;
    seen.add(num);
    const b = book(num);
    if (b) out.push({ number: b.number, name: b.name, abbrev: b.abbrev, chapters: b.chapters });
    if (out.length >= limit) break;
  }
  out.sort((a, b) => a.number - b.number);
  return out;
}

/** Ein erkannte Referenz-Trigger am Zeigerende (Task 7.7). */
export interface TriggerMatch {
  /** Das getippte Wort ohne Ordinalpräfix („Mos" bei „1. Mos"). */
  token: string;
  /** Spanne innerhalb von `before`: Anfang des Tokens inkl. Präfix. */
  from: number;
  /** Spanne-Ende (= Ende von `before`, der Zeigerposition). */
  to: number;
}

/**
 * Erkennt einen Referenz-Trigger am Ende von `before` (Text vor dem Zeiger):
 * optionales Ordinalpräfix („1. ", „2 ") + Wort, das an Wortgrenze oder
 * Satzanfang steht. Das Wort muss mindestens `minLength` Zeichen haben
 * (Schwellwerte 3/4/5 gemäß `Vorschläge ab`). Mid-Word-Treffer („Grenzfall
 * Psalm") werden bewusst nicht erkannt.
 */
export function detectTrigger(before: string, minLength: number): TriggerMatch | null {
  const m = /(?:^|[\s(„"[\]>])(\d{1,3}\.?\s+)?([\p{L}\p{N}]+)$/u.exec(before);
  if (!m || !m[2]) return null;
  const token = m[2];
  if (token.length < minLength) return null;
  const prefix = m[1]?.length ?? 0;
  return {
    token,
    from: before.length - token.length - prefix,
    to: before.length,
  };
}

// ---------------------------------------------------------------------------
// Parser (Spiegel von src-tauri/src/references.rs)
// ---------------------------------------------------------------------------

export interface ReferenceBody {
  chapter: number;
  chapterEnd: number;
  /** null = ganzes Kapitel; sonst aufsteigende (von, bis)-Paare. */
  verseSegments: [number, number][] | null;
}

export interface ParsedReference {
  book: number;
  name: string;
  body: ReferenceBody;
  /** [start, ende) als String-Indizes (UTF-16) im Eingabetext. */
  span: [number, number];
  text: string;
}

export interface Suggestion {
  book: number;
  name: string;
  /** Geparster Zahl-Teil („3:16") für „Meintest du Johannes 3:16?". */
  tail: ReferenceBody | null;
  /** [start, ende) des Buchtokens im Eingabetext. */
  tokenSpan: [number, number];
  /** Ende des Zahl-Teils (bei fehlender Zahl = `tokenSpan[1]`); „Übernehmen"
   * ersetzt nur `tokenSpan[0]..spanEnd`, nie den umgebenden Text. */
  spanEnd: number;
}

export interface ParseResult {
  references: ParsedReference[];
  suggestions: Suggestion[];
}

/** Versanzahl eines Körpers (für die Live-Zusammenfassung). */
export function verseCount(body: ReferenceBody): number {
  if (!body.verseSegments) return 0;
  let n = 0;
  for (const [a, b] of body.verseSegments) n += b - a + 1;
  return n;
}

function isRangeDash(c: string): boolean {
  return c === "-" || c === "\u2013" || c === "\u2014";
}

function isAlpha(c: string): boolean {
  return /\p{L}/u.test(c);
}

function isDigit(c: string): boolean {
  return c >= "0" && c <= "9";
}

function foldToken(raw: string): string {
  let f = foldText(raw);
  while (f.includes("  ")) f = f.replaceAll("  ", " ");
  return f.trim();
}

/**
 * Parst alle Referenzen in `text`.
 * `bounds` liefert optionale Vers-Obergrenzen pro (Buch, Kapitel) —
 * im Browser/Fallback ohne Bibel-DB immer null (nur Kapitel-Grenzen).
 * `wholeWords`: bei false werden auch Buchtoken mitten in Wörtern gesucht.
 */
export function parseReferences(
  text: string,
  bounds?: (book: number, chapter: number) => number | null,
  wholeWords = true,
): ParseResult {
  const chars = [...text];
  const n = chars.length;
  const out: ParseResult = { references: [], suggestions: [] };
  let i = 0;

  while (i < n) {
    const c = chars[i];
    const tokenStart = i;
    let j = i;

    if (isDigit(c)) {
      // Ziffern zählen nur als Buch-Token-Start, wenn ein Titel folgt.
      let k = i;
      while (k < n && isDigit(chars[k])) k += 1;
      if (k < n && chars[k] === ".") k += 1;
      while (k < n && (chars[k] === " " || chars[k] === "\t")) k += 1;
      if (k < n && isAlpha(chars[k])) {
        j = k;
      } else {
        i += 1;
        continue;
      }
    } else {
      if (
        wholeWords &&
        i > 0 &&
        (isAlpha(chars[i]) || isDigit(chars[i])) &&
        (isAlpha(chars[i - 1]) || isDigit(chars[i - 1]))
      ) {
        // Mitte eines Wortes: Rest überfliegen (Whole-Word-Matching). Das
        // aktuelle Zeichen ist alphanumerisch, die Schleife macht mindestens
        // einen Schritt — kein Stillstand.
        while (i < n && (isAlpha(chars[i]) || isDigit(chars[i]))) i += 1;
        continue;
      }
    }

    // Wortkörper lesen.
    let word = "";
    while (j < n && isAlpha(chars[j])) {
      word += chars[j];
      j += 1;
    }
    const raw = chars.slice(tokenStart, j).join("");
    const folded = foldToken(raw);
    let resolved = resolveFolded(folded);
    let end = j;

    if (resolved === null) {
      // Varianten für Punkt-/Leerstand-Unterschiede:
      // „1.Mose" ↔ „1. Mose" ↔ „1 mose", „1 Mo" ↔ „1mo",
      // „1Mose" ↔ „1 mose".
      const variantList = [
        folded.replaceAll(". ", "."),
        folded.replaceAll(". ", " "),
        folded.replaceAll(" ", ""),
        folded.replaceAll(".", ". "),
        folded.replaceAll(".", " "),
      ];
      // Ziffer direkt am Wort („1mose") → Leerstand einfügen.
      const arr = [...folded];
      const a = arr.findIndex((ch) => isAlpha(ch));
      if (a > 0 && arr.slice(0, a).every((ch) => isDigit(ch))) {
        variantList.push(`${arr.slice(0, a).join("")} ${arr.slice(a).join("")}`);
      }
      const variants = variantList.filter((v) => v !== folded);
      for (const v of variants) {
        const b = resolveFolded(v);
        if (b !== null) {
          resolved = b;
          break;
        }
      }
    }

    if (resolved === null) {
      // Zwei-Wort-Variante („Hohes Lied").
      let m = j;
      while (m < n && (chars[m] === " " || chars[m] === "\t")) m += 1;
      let word2 = "";
      let m2 = m;
      while (m2 < n && isAlpha(chars[m2])) {
        word2 += chars[m2];
        m2 += 1;
      }
      if (word2 !== "") {
        const f2 = foldToken(`${raw} ${word2}`);
        const b = resolveFolded(f2);
        if (b !== null) {
          resolved = b;
          end = m2;
        }
      }
    }

    if (resolved === null) {
      // Kein Buch: ggf. Tippvorschlag, wenn eine Zahl folgt.
      const s = maybeSuggest(chars, tokenStart, j);
      if (s) out.suggestions.push(s);
      // `i + 1` garantiert Fortschritt, wenn kein Buchstabe gelesen wurde
      // (z. B. Satzzeichen nach einem Wort) — sonst stille Endlosschleife.
      i = Math.max(end, j, i + 1);
      continue;
    }

    const bookNum = resolved;
    // Nach dem Buchnamen: Leerstand, dann Zahl (Kapitel) verlangen.
    let p = end;
    while (p < n && (chars[p] === " " || chars[p] === "\t")) p += 1;
    if (p >= n || !isDigit(chars[p])) {
      i = end;
      continue;
    }

    // Körper: Kapitel [-Kapitel] [: Versliste | , Versliste]?
    let chapter = 0;
    while (p < n && isDigit(chars[p])) {
      chapter = chapter * 10 + Number(chars[p]);
      p += 1;
    }
    if (chapter === 0 || chapter > 65535) {
      i = end;
      continue;
    }
    let chapterEnd = chapter;
    if (p < n && isRangeDash(chars[p])) {
      let q = p + 1;
      let ce = 0;
      let any = false;
      while (q < n && isDigit(chars[q])) {
        ce = ce * 10 + Number(chars[q]);
        any = true;
        q += 1;
      }
      if (any && ce >= chapter && ce <= 65535) {
        chapterEnd = ce;
        p = q;
      }
    }

    const b = book(bookNum);
    const maxCh = b ? b.chapters : 0;
    if (chapterEnd > maxCh || chapter > maxCh) {
      i = p;
      continue;
    }

    // Vers-Teil: nur nach ':' oder ','.
    let verseSegments: [number, number][] | null = null;
    let ok = true;
    if (p < n && (chars[p] === ":" || chars[p] === ",")) {
      p += 1;
      const segs: [number, number][] = [];
      for (;;) {
        let v = 0;
        let any = false;
        while (p < n && isDigit(chars[p])) {
          v = v * 10 + Number(chars[p]);
          any = true;
          p += 1;
        }
        if (!any || v === 0 || v > 65535) {
          ok = false;
          break;
        }
        const a = v;
        let e = a;
        if (p < n && isRangeDash(chars[p])) {
          let q = p + 1;
          let bv = 0;
          let have = false;
          while (q < n && isDigit(chars[q])) {
            bv = bv * 10 + Number(chars[q]);
            have = true;
            q += 1;
          }
          if (have && bv >= a && bv <= 65535) {
            e = bv;
            p = q;
          }
        }
        segs.push([a, e]);
        if (p < n && (chars[p] === "," || chars[p] === ".")) {
          let q = p + 1;
          while (q < n && (chars[q] === " " || chars[q] === "\t")) q += 1;
          if (q < n && isDigit(chars[q])) {
            p = q;
            continue;
          }
        }
        break;
      }
      if (ok && segs.length > 0) {
        for (const [, e] of segs) {
          const maxV = bounds ? bounds(bookNum, chapter) : null;
          if (maxV !== null && maxV !== undefined && e > maxV) {
            ok = false;
            break;
          }
        }
        if (ok) verseSegments = segs;
      }
    }

    if (!ok) {
      i = p;
      continue;
    }

    // Führenden Leerstand schneiden: Im Zwei-Wort-Pfad („Hohes Lied") oder
    // wenn der Scan bei einem Leerzeichen begann, darf die Deko-Spanne nicht
    // mit dem Whitespace vor dem Buchnamen starten.
    let spanStart = tokenStart;
    while (spanStart < p && (chars[spanStart] === " " || chars[spanStart] === "\t")) {
      spanStart += 1;
    }
    const spanEnd = Math.min(p, n);
    out.references.push({
      book: bookNum,
      name: b ? b.name : "",
      body: { chapter, chapterEnd, verseSegments },
      span: [spanStart, spanEnd],
      text: text.slice(spanStart, spanEnd).trim(),
    });
    i = p;
  }

  return out;
}

/**
 * Tippvorschlag: nur wenn hinter dem Token eine Zahl steht, die Distanz klein
 * und der Kandidat eindeutig ist. Niemals Auto-Korrektur.
 */
function maybeSuggest(
  chars: string[],
  tokenStart: number,
  wordEnd: number,
): Suggestion | null {
  const raw = chars.slice(tokenStart, wordEnd).join("");
  const folded = foldToken(raw);
  if (folded === "") return null;
  let k = wordEnd;
  while (k < chars.length && (chars[k] === " " || chars[k] === "\t")) k += 1;
  if (k >= chars.length || !isDigit(chars[k])) return null;
  let tailEnd = k;
  while (
    tailEnd < chars.length &&
    (isDigit(chars[tailEnd]) ||
      chars[tailEnd] === ":" ||
      chars[tailEnd] === "," ||
      chars[tailEnd] === "." ||
      isRangeDash(chars[tailEnd]))
  ) {
    tailEnd += 1;
  }
  const tailRaw = chars.slice(k, tailEnd).join("");

  const threshold = [...folded].length <= 5 ? 1 : 2;
  let best: [number, number] | null = null;
  let tie = false;
  for (const [form, num] of allForms()) {
    const d = boundedDL(folded, form, threshold);
    if (d > threshold) continue;
    if (best === null) {
      best = [d, num];
    } else if (d < best[0]) {
      best = [d, num];
      tie = false;
    } else if (d === best[0] && best[1] !== num) {
      tie = true;
    }
  }
  if (tie || best === null) return null;
  const num = best[1];
  const b = book(num);
  return {
    book: num,
    name: b ? b.name : "",
    tail: parseTail(tailRaw, num),
    tokenSpan: [tokenStart, wordEnd],
    spanEnd: tailEnd,
  };
}

/** Parst einen Zahl-Teil („3:16", „23") für einen bekannten Buchnamen. */
export function parseTail(tailRaw: string, bookNum: number): ReferenceBody | null {
  if (tailRaw === "") return null;
  const chars = [...tailRaw];
  let p = 0;
  let chapter = 0;
  while (p < chars.length && isDigit(chars[p])) {
    chapter = chapter * 10 + Number(chars[p]);
    p += 1;
  }
  if (chapter === 0) return null;
  const b = book(bookNum);
  if (!b || chapter > b.chapters) return null;
  // Kapitel-Bereich: - / – / — (spiegelt den Haupt-Parser: ungültige
  // Bereichszahlen machen den ganzen Tail unbrauchbar).
  let chapterEnd = chapter;
  if (p < chars.length && isRangeDash(chars[p])) {
    let q = p + 1;
    let ce = 0;
    let any = false;
    while (q < chars.length && isDigit(chars[q])) {
      ce = ce * 10 + Number(chars[q]);
      any = true;
      q += 1;
    }
    if (any && ce >= chapter) {
      if (ce > b.chapters) return null;
      chapterEnd = ce;
      p = q;
    }
  }
  const body: ReferenceBody = {
    chapter,
    chapterEnd,
    verseSegments: null,
  };
  if (p < chars.length && (chars[p] === ":" || chars[p] === ",")) {
    p += 1;
    const segs: [number, number][] = [];
    for (;;) {
      let v = 0;
      let any = false;
      while (p < chars.length && isDigit(chars[p])) {
        v = v * 10 + Number(chars[p]);
        any = true;
        p += 1;
      }
      if (!any || v === 0) return null;
      const a = v;
      let e = a;
      if (p < chars.length && isRangeDash(chars[p])) {
        let q = p + 1;
        let bv = 0;
        let have = false;
        while (q < chars.length && isDigit(chars[q])) {
          bv = bv * 10 + Number(chars[q]);
          have = true;
          q += 1;
        }
        if (have && bv >= a) {
          e = bv;
          p = q;
        }
      }
      segs.push([a, e]);
      if (p < chars.length && (chars[p] === "," || chars[p] === ".")) {
        let q = p + 1;
        while (q < chars.length && (chars[q] === " " || chars[q] === "\t")) q += 1;
        if (q < chars.length && isDigit(chars[q])) {
          p = q;
          continue;
        }
      }
      break;
    }
    body.verseSegments = segs;
  }
  return body;
}

/** Begrenztes Damerau-Levenshtein (OSA) mit Early-Exit bei `max`. */
export function boundedDL(a: string, b: string, max: number): number {
  const A = [...a];
  const B = [...b];
  const na = A.length;
  const nb = B.length;
  if (Math.abs(na - nb) > max) return max + 1;
  // Drei Zeilen: m1 = Zeile i-2 (Transposition), m2 = Zeile i-1, curr = Zeile i.
  // (Zwei Zeilen reichen nicht: die Transposition braucht zwingend Zeile i-2.)
  let m1 = new Array<number>(nb + 1).fill(0);
  let m2 = new Array<number>(nb + 1).fill(0);
  let curr = new Array<number>(nb + 1).fill(0);
  for (let j = 0; j <= nb; j++) {
    m1[j] = j;
    m2[j] = j;
  }
  for (let i = 1; i <= na; i++) {
    curr[0] = i;
    for (let j = 1; j <= nb; j++) {
      const cost = A[i - 1] === B[j - 1] ? 0 : 1;
      let v = Math.min(m2[j] + 1, curr[j - 1] + 1, m2[j - 1] + cost);
      if (i > 1 && j > 1 && A[i - 1] === B[j - 2] && A[i - 2] === B[j - 1]) {
        v = Math.min(v, m1[j - 2] + 1);
      }
      curr[j] = v;
    }
    if (curr.every((x) => x > max)) return max + 1;
    const t1 = m1;
    m1 = m2;
    m2 = curr;
    curr = t1;
  }
  return m2[nb];
}

// ---------------------------------------------------------------------------
// Formatierung (Kurz/Lang) — Spiegel der Rust-Formatierung
// ---------------------------------------------------------------------------

export type FormatStyle = "kurz" | "lang";

/** Formatiert einen Referenz-Körper (ohne Buchnamen), z. B. „37:10–12". */
export function formatBody(body: ReferenceBody): string {
  let s = String(body.chapter);
  if (body.chapterEnd !== body.chapter) s += `–${body.chapterEnd}`;
  if (body.verseSegments) {
    s += ":";
    s += body.verseSegments
      .map(([a, b]) => (a === b ? String(a) : `${a}–${b}`))
      .join(", ");
  }
  return s;
}

/** Formatiert eine komplette Referenz im gewünschten Stil. */
export function formatReference(
  bookNum: number,
  body: ReferenceBody,
  style: FormatStyle,
): string | null {
  const b = book(bookNum);
  if (!b) return null;
  const name = style === "kurz" ? b.abbrev : b.name;
  return `${name} ${formatBody(body)}`;
}