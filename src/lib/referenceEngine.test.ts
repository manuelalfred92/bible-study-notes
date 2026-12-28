import { describe, expect, it } from "vitest";
import {
  BOOKS,
  boundedDL,
  booksByPrefix,
  book,
  detectTrigger,
  foldText,
  formatBody,
  formatReference,
  parseReferences,
  parseTail,
  resolveFolded,
  verseCount,
  type ReferenceBody,
} from "./referenceEngine";

/**
 * Deutsche Bibel-Referenz-Engine (Task 7.1–7.4): Katalog, Parser, Tipp-
 * vorschläge und Kurz/Lang-Formatierung. Nur synthetische Texte — keine
 * Inhalte der NWT (Content-Regel des Projekts).
 */

describe("Bücherkatalog", () => {
  it("führt alle 66 Bücher mit 1189 Kapiteln", () => {
    expect(BOOKS.length).toBe(66);
    const chapters = BOOKS.reduce((sum, b) => sum + b.chapters, 0);
    expect(chapters).toBe(1189);
    // Erstes und letztes Buch in kanonischer Reihenfolge.
    expect(book(1)?.name).toBe("1. Mose");
    expect(book(66)?.name).toBe("Offenbarung");
    expect(book(0)).toBeNull();
    expect(book(67)).toBeNull();
  });

  it("kennt Psalm als Buch 19 mit 150 Kapiteln", () => {
    const ps = book(19);
    expect(ps?.name).toBe("Psalm");
    expect(ps?.abbrev).toBe("Ps");
    expect(ps?.chapters).toBe(150);
  });
});

describe("Faltung (Groß-/Kleinschreibung, Umlaute)", () => {
  it("faltet Kleinschreibung und ß, wirft Umlaut-Diakritika ab", () => {
    expect(foldText("Johannes")).toBe("johannes");
    // NFD-Bereinigung entfernt das Akzentzeichen: „Römer" → „romer".
    expect(foldText("Römer")).toBe("romer");
    expect(foldText("Straße")).toBe("strasse");
    // Kombinierende Akzentzeichen fallen ab (NFD-Bereinigung).
    expect(foldText("Ége")).toBe("ege");
  });

  it("löst gefaltete Formen unabhängig von der Original-Schreibweise auf", () => {
    expect(resolveFolded("psalm")).toBe(19);
    // resolveFolded erwartet bereits gefaltete Eingaben (wie im Parser).
    expect(resolveFolded(foldText("PSALM"))).toBe(19);
    expect(resolveFolded("ps")).toBe(19);
    expect(resolveFolded("1. mose")).toBe(1);
    expect(resolveFolded("1mo")).toBe(1);
    expect(resolveFolded("johannes")).toBe(43);
    expect(resolveFolded("zzz")).toBeNull();
    expect(resolveFolded("")).toBeNull();
  });
});

describe("Trigger-Erkennung (Task 7.7, Schwellwerte 3/4/5)", () => {
  it("erkennt den Token am Textende und liefert die Spanne", () => {
    expect(detectTrigger("Vergleiche Psa", 3)).toEqual({
      token: "Psa",
      from: 11,
      to: 14,
    });
  });

  it("nimmt das Ordinalpräfix in die Spanne auf („1. Mos“)", () => {
    expect(detectTrigger("1. Mos", 3)).toEqual({ token: "Mos", from: 0, to: 6 });
    expect(detectTrigger("Und 2. Mose", 3)).toEqual({ token: "Mose", from: 4, to: 11 });
  });

  it("achtet auf Wortgrenzen: Satzzeichen ohne Boundary-Klasse → kein Trigger", () => {
    // Komma/Doppelpunkt sind keine Wortgrenzen — der Token darf nicht
    // mitten aus einem Wort-/Zeichenfolgenkontext heraus gelöst werden.
    expect(detectTrigger("Test,Psalm", 3)).toBeNull();
    expect(detectTrigger("Hallo:Psalm", 3)).toBeNull();
  });

  it("kennt Satzzeichen als Grenze („Siehe (Psa“)", () => {
    expect(detectTrigger("Siehe (Psa", 3)).toEqual({ token: "Psa", from: 7, to: 10 });
  });

  it("Schwellwert 3: „Ps“ ist zu kurz, „Psa“ reicht", () => {
    expect(detectTrigger("Text Ps", 3)).toBeNull();
    expect(detectTrigger("Text Psa", 3)?.token).toBe("Psa");
  });

  it("Schwellwert 4: „Joh“ ist zu kurz, „Joha“ reicht", () => {
    expect(detectTrigger("Text Joh", 4)).toBeNull();
    expect(detectTrigger("Text Joha", 4)?.token).toBe("Joha");
  });

  it("Schwellwert 5: „Joha“ ist zu kurz, „Johan“ reicht", () => {
    expect(detectTrigger("Text Joha", 5)).toBeNull();
    expect(detectTrigger("Text Johan", 5)?.token).toBe("Johan");
  });

  it("leere Zahl ohne Buchstabe triggert nicht", () => {
    expect(detectTrigger("Psalm 37:10", 3)).toBeNull();
  });
});

describe("Präfix-Suche (Picker, Task 7.8)", () => {
  it("„Joh“ liefert Johannes plus 1./2./3. Johannes", () => {
    const nums = booksByPrefix("joh", 30).map((b) => b.number);
    expect(nums).toContain(43);
    expect(nums).toContain(62);
    expect(nums).toContain(63);
    expect(nums).toContain(64);
    expect(nums.length).toBe(4);
  });

  it("„mos“ liefert alle fünf Mose-Bücher, „ps“ nur Psalm", () => {
    // Die NWT heißt 3./4./5. Mose für 3. bis 5. Buch Mose.
    expect(booksByPrefix("mos", 30).map((b) => b.number)).toEqual([1, 2, 3, 4, 5]);
    expect(booksByPrefix("ps", 30).map((b) => b.number)).toEqual([19]);
  });

  it("leeres Präfix listet alle Bücher, Unsinns-Präfix nichts", () => {
    expect(booksByPrefix("", 66).length).toBe(66);
    expect(booksByPrefix("qqzz", 30)).toEqual([]);
  });
});

describe("Parser: Referenzformate", () => {
  it("kennt Doppel-Punkt-Form „Psalm 37:10“", () => {
    const { references } = parseReferences("Psalm 37:10");
    expect(references.length).toBe(1);
    const ref = references[0] as (typeof references)[number];
    expect(ref.book).toBe(19);
    expect(ref.name).toBe("Psalm");
    expect(ref.body.chapter).toBe(37);
    expect(ref.body.chapterEnd).toBe(37);
    expect(ref.body.verseSegments).toEqual([[10, 10]]);
    expect(ref.span).toEqual([0, 11]);
  });

  it("kennt Komma- und Punkt-Verslisten („119:1,4,7“, „119:1.4“)", () => {
    const comma = parseReferences("Psalm 119:1,4,7").references[0];
    expect(comma?.body.verseSegments).toEqual([[1, 1], [4, 4], [7, 7]]);
    expect(verseCount(comma?.body as never)).toBe(3);
    const dot = parseReferences("Psalm 119:1.4").references[0];
    expect(dot?.body.verseSegments).toEqual([[1, 1], [4, 4]]);
  });

  it("kennt Bindestrich- und Gedankenstrich-Ranges („37:10–12“, „37:10-12“)", () => {
    const en = parseReferences("Psalm 37:10–12").references[0];
    expect(en?.body.verseSegments).toEqual([[10, 12]]);
    const hy = parseReferences("Psalm 37:10-12").references[0];
    expect(hy?.body.verseSegments).toEqual([[10, 12]]);
    // Kapitel-Range ohne Verse: „Psalm 1–2“.
    const ch = parseReferences("Psalm 1–2").references[0];
    expect(ch?.body.chapter).toBe(1);
    expect(ch?.body.chapterEnd).toBe(2);
    expect(ch?.body.verseSegments).toBeNull();
  });

  it("kennt Kapitel-only als „ganzes Kapitel“", () => {
    const { references } = parseReferences("Psalm 23");
    expect(references.length).toBe(1);
    expect(references[0]?.body).toEqual({
      chapter: 23,
      chapterEnd: 23,
      verseSegments: null,
    });
  });

  it("erkennt Mehrfach-Nennungen per Strichpunkt, Leerzeichen und Zeilenumbruch", () => {
    const semicolon = parseReferences("Psalm 37:10; Jesaja 9:6");
    expect(semicolon.references.length).toBe(2);
    expect(semicolon.references[0]?.book).toBe(19);
    expect(semicolon.references[1]?.book).toBe(23);

    const newline = parseReferences("Psalm 37:10\nRömer 8:28");
    expect(newline.references.length).toBe(2);
    expect(newline.references[1]?.book).toBe(45);
  });

  it("erkennt Ordinal-Präfix-Varianten („1. Mose“, „1 Mose“, „1Mo“, „1.Mose“)", () => {
    for (const form of ["1. Mose 1:1", "1 Mose 1:1", "1Mo 1:1", "1.Mose 1:1", "1Mose 1:1"]) {
      const { references } = parseReferences(form);
      expect(references.length, form).toBe(1);
      expect(references[0]?.book, form).toBe(1);
      expect(references[0]?.body.chapter, form).toBe(1);
    }
  });

  it("erkennt den Zwei-Wort-Namen „Hohes Lied“", () => {
    const { references } = parseReferences("Hohes Lied 1:1");
    expect(references.length).toBe(1);
    expect(references[0]?.book).toBe(22);
    expect(references[0]?.name).toBe("Hoheslied");
  });
});

describe("Parser: Ablehnung", () => {
  it("lehnt Prosa ohne Zahl ab", () => {
    expect(parseReferences("Ich singe ein Psalm").references).toEqual([]);
    expect(parseReferences("Johannes").references).toEqual([]);
  });

  it("lehnt Kapitel außerhalb des Buchbereichs ab", () => {
    expect(parseReferences("Psalm 200").references).toEqual([]);
    expect(parseReferences("1. Mose 51").references).toEqual([]);
    expect(parseReferences("2. Johannes 2").references).toEqual([]);
  });

  it("lehnt Fragmente ohne Buchnamen ab", () => {
    expect(parseReferences("3:16").references).toEqual([]);
    expect(parseReferences("16").references).toEqual([]);
    expect(parseReferences("der Vers 10,11").references).toEqual([]);
  });

  it("läuft bei pathologischen Eingaben nicht fest (Regressions-Sonar)", () => {
    // Frühere Versionen konnten in einer Endlosschleife hängen bleiben, wenn
    // kein Buchstabeverbraucht wurde (z. B. Satzzeichen direkt nach einem Wort).
    const nasty = [
      "Erster Testinhalt.",
      "3,16",
      "Ps.",
      "!!!",
      "a b c",
      "",
      "1",
      "der 3",
      "Psalm",
      "x, y. z!",
    ];
    for (const text of nasty) {
      const result = parseReferences(text);
      expect(Array.isArray(result.references)).toBe(true);
    }
  });

  it("„Ganze Wörter erkennen“ verhindert Treffer mitten im Wort", () => {
    const whole = parseReferences("Psalm 37:10Jesaja 9:6", undefined, true);
    expect(whole.references.length).toBe(1);
    const loose = parseReferences("Psalm 37:10Jesaja 9:6", undefined, false);
    expect(loose.references.length).toBe(2);
  });
});

describe("Tippvorschläge (Task 7.4, Vorschlag ohne Auto-Korrektur)", () => {
  it("schlägt für „Johaness 3,16“ Johannes mit Tail „3:16“ vor", () => {
    const { references, suggestions } = parseReferences("Johaness 3,16");
    expect(references).toEqual([]);
    expect(suggestions.length).toBe(1);
    const s = suggestions[0] as (typeof suggestions)[number];
    expect(s.book).toBe(43);
    expect(s.name).toBe("Johannes");
    expect(s.tail).toEqual({ chapter: 3, chapterEnd: 3, verseSegments: [[16, 16]] });
    // Token-Spanne erfasst „Johaness“, spanEnd auch den Zahl-Teil „3,16“.
    expect(s.tokenSpan).toEqual([0, 8]);
    expect(s.spanEnd).toBe(13);
  });

  it("macht ohne folgende Zahl keinen Vorschlag", () => {
    expect(parseReferences("Johaness").suggestions).toEqual([]);
  });

  it("ignoriert deutlich falsche Wörter ohne Vorschlag", () => {
    expect(parseReferences("xyzzy 3").suggestions).toEqual([]);
    expect(parseReferences("xyzzy 3").references).toEqual([]);
  });
});

describe("Zahl-Teil und Formatierung (Kurz/Lang)", () => {
  it("parst parseTail gültig und lehnt Unmögliches ab", () => {
    expect(parseTail("3:16", 19)).toEqual({
      chapter: 3,
      chapterEnd: 3,
      verseSegments: [[16, 16]],
    });
    expect(parseTail("23", 19)).toEqual({
      chapter: 23,
      chapterEnd: 23,
      verseSegments: null,
    });
    expect(parseTail("1-3", 19)).toEqual({
      chapter: 1,
      chapterEnd: 3,
      verseSegments: null,
    });
    // Gedankenstrich wie im Haupt-Parser; Bereichsende außerhalb → null.
    expect(parseTail("1–3", 19)).toEqual({
      chapter: 1,
      chapterEnd: 3,
      verseSegments: null,
    });
    expect(parseTail("1-200", 19)).toBeNull();
    expect(parseTail("", 19)).toBeNull();
    expect(parseTail("200", 19)).toBeNull();
  });

  it("verseCount zählt Segmente, Kapitel-only zählt 0", () => {
    expect(
      verseCount({ chapter: 37, chapterEnd: 37, verseSegments: [[10, 12]] }),
    ).toBe(3);
    expect(
      verseCount({ chapter: 1, chapterEnd: 1, verseSegments: [[1, 1], [4, 7]] }),
    ).toBe(5);
    expect(verseCount({ chapter: 23, chapterEnd: 23, verseSegments: null })).toBe(0);
  });

  it("formatBody setzt Range und Liste korrekt", () => {
    expect(formatBody({ chapter: 37, chapterEnd: 37, verseSegments: [[10, 12]] })).toBe(
      "37:10–12",
    );
    expect(formatBody({ chapter: 23, chapterEnd: 23, verseSegments: null })).toBe("23");
    expect(
      formatBody({ chapter: 1, chapterEnd: 1, verseSegments: [[1, 1], [4, 7]] }),
    ).toBe("1:1, 4–7");
  });

  it("formatReference liefert Kurz- und Langform", () => {
    const body: ReferenceBody = {
      chapter: 37,
      chapterEnd: 37,
      verseSegments: [[10, 12]],
    };
    expect(formatReference(19, body, "kurz")).toBe("Ps 37:10–12");
    expect(formatReference(19, body, "lang")).toBe("Psalm 37:10–12");
    expect(formatReference(1, { chapter: 1, chapterEnd: 1, verseSegments: null }, "kurz")).toBe(
      "1Mo 1",
    );
    expect(formatReference(999, body, "kurz")).toBeNull();
  });
});

describe("begrenztes Damerau-Levenshtein", () => {
  it("misst Einfügen, Löschen und Vertauschung", () => {
    expect(boundedDL("abc", "abc", 2)).toBe(0);
    expect(boundedDL("psalm", "psam", 2)).toBe(1); // Löschen
    expect(boundedDL("mose", "moise", 1)).toBe(1); // Einfügen
    expect(boundedDL("ab", "ba", 1)).toBe(1); // Transposition = 1 (OSA).
    expect(boundedDL("pslam", "psalm", 1)).toBe(1); // Transposition
    // „johaness" → „johannes" ist keine Transposition (OSA-Distanz 2).
    expect(boundedDL("johaness", "johannes", 2)).toBe(2);
    expect(boundedDL("kitten", "sitting", 3)).toBe(3);
  });

  it("bricht früh ab, wenn die Länge zu weit auseinanderliegt", () => {
    expect(boundedDL("a", "abcdef", 1)).toBe(2);
    expect(boundedDL("abc", "xyzw", 1)).toBe(2);
    // Early-Exit liefert max+1, nicht die wahre Distanz.
    expect(boundedDL("abc", "xyz", 2)).toBe(3);
  });
});
