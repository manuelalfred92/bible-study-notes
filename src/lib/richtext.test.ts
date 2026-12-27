/**
 * Unit-Tests für das Rich-Text-Dokumentmodell (Task-Gruppe 6.1/6.4):
 * Schema-Aufbau, Helfer (emptyDocJSON/docJSONFromText/isRichDocJSON/
 * bodyTextFromDocJSON) und Befehle (insertBibleQuote/toggleListCommand/
 * isNodeActive/headingLevelAt). Befehle laufen auf reinem EditorState —
 * kein DOM/EditorView nötig.
 */
import { describe, expect, it } from "vitest";
import { EditorState, type Command } from "prosemirror-state";
import {
  noteSchema,
  emptyDocJSON,
  docJSONFromText,
  isRichDocJSON,
  bodyTextFromDocJSON,
  insertBibleQuote,
  toggleListCommand,
  isNodeActive,
  headingLevelAt,
} from "./richtext";

/** EditorState aus Dokument-JSON (Selektion am Anfang). */
function stateFromJSON(json: unknown): EditorState {
  return EditorState.create({
    doc: noteSchema.nodeFromJSON(json),
    schema: noteSchema,
  });
}

/** Führt einen Command aus und liefert den Folge-Zustand (ohne Dispatch). */
function applyCommand(state: EditorState, cmd: Command): EditorState {
  let next = state;
  const ok = cmd(state, (tr) => {
    next = state.applyTransaction(tr).state;
  });
  expect(ok, "Command muss ausgeführt werden").toBe(true);
  return next;
}

describe("Schema (noteSchema)", () => {
  it("kennt die Notiz-Knoten und den underline-Mark", () => {
    for (const name of [
      "doc",
      "paragraph",
      "heading",
      "blockquote",
      "bullet_list",
      "ordered_list",
      "list_item",
      "bibleQuote",
    ]) {
      expect(noteSchema.nodes[name], `Knoten ${name}`).toBeTruthy();
    }
    for (const name of ["strong", "em", "underline"]) {
      expect(noteSchema.marks[name], `Mark ${name}`).toBeTruthy();
    }
  });

  it("bibleQuote verlangt paragraph+ als Inhalt", () => {
    const spec = noteSchema.nodes.bibleQuote.spec;
    expect(spec.content).toBe("paragraph+");
    expect(spec.attrs?.translation?.default).toBe("NWT");
    expect(spec.attrs?.reference?.default).toBe("");
    expect(spec.attrs?.style?.default).toBe("block");
  });
});

describe("Dokument-Helfer", () => {
  it("emptyDocJSON ist ein leerer Absatz", () => {
    expect(emptyDocJSON()).toEqual({ type: "doc", content: [{ type: "paragraph" }] });
  });

  it("docJSONFromText macht aus jeder Zeile einen Absatz", () => {
    expect(docJSONFromText("")).toEqual(emptyDocJSON());
    const json = docJSONFromText("Zeile eins\n\nZeile drei");
    expect(json.content).toHaveLength(3);
    expect((json.content?.[0] as { content?: { text: string }[] }).content?.[0].text).toBe(
      "Zeile eins",
    );
    // Leerzeile → Absatz ohne Inhalt.
    expect((json.content?.[1] as { content?: unknown }).content).toBeUndefined();
  });

  it("isRichDocJSON erkennt nur doc-JSON", () => {
    expect(isRichDocJSON(emptyDocJSON())).toBe(true);
    expect(isRichDocJSON({ type: "paragraph" })).toBe(false);
    expect(isRichDocJSON("Klartext")).toBe(false);
    expect(isRichDocJSON(null)).toBe(false);
    expect(isRichDocJSON(undefined)).toBe(false);
  });

  it("docJSONFromText → Schema → JSON ist verlustfrei (Round-Trip)", () => {
    const json = docJSONFromText("A\nB");
    const doc = noteSchema.nodeFromJSON(json);
    expect(isRichDocJSON(doc.toJSON())).toBe(true);
    expect(doc.toJSON()).toEqual(json);
  });
});

describe("bodyTextFromDocJSON (Suchindex-Spiegel)", () => {
  it("flacht Absätze zu Zeilenumbruch-getrenntem Text", () => {
    const json = noteSchema.nodeFromJSON(docJSONFromText("Zeile eins\nZeile zwei")).toJSON();
    expect(bodyTextFromDocJSON(json)).toBe("Zeile eins\nZeile zwei");
  });

  it("lässt unbekannte Inhalte ohne Text durch", () => {
    expect(bodyTextFromDocJSON({ type: "doc", content: [] })).toBe("");
    expect(bodyTextFromDocJSON(null)).toBe("");
    expect(bodyTextFromDocJSON({ type: "hr" })).toBe("");
  });

  it("bibleQuote erzeugt einen umbruch-getrennten Block inkl. Zitatabsatz", () => {
    const quote = {
      type: "bibleQuote",
      attrs: { reference: "Ps 23", translation: "NWT", style: "block" },
      content: [{ type: "paragraph", content: [{ type: "text", text: " Jehova ist mein Hirte." }] }],
    };
    const json = {
      type: "doc",
      content: [
        { type: "paragraph", content: [{ type: "text", text: "Danke" }] },
        quote,
        { type: "paragraph", content: [{ type: "text", text: "Amen" }] },
      ],
    };
    expect(bodyTextFromDocJSON(json)).toBe("Danke\n Jehova ist mein Hirte.\nAmen");
  });
});

describe("insertBibleQuote", () => {
  it("fügt einen bibleQuote-Knoten mit Referenz-Attributen ein", () => {
    const state = stateFromJSON(emptyDocJSON());
    const next = applyCommand(state, insertBibleQuote("Rö 8,28"));
    const json = next.doc.toJSON() as {
      content: { type: string; attrs?: Record<string, unknown> }[];
    };
    const quote = json.content.find((n) => n.type === "bibleQuote");
    expect(quote).toBeTruthy();
    expect(quote!.attrs?.reference).toBe("Rö 8,28");
    expect(quote!.attrs?.translation).toBe("NWT");
  });

  it("führt den Cursor in den Zitatabsatz", () => {
    const state = stateFromJSON(emptyDocJSON());
    const next = applyCommand(state, insertBibleQuote("Spr 3,5", "Verlass dich auf Jehova"));
    expect(next.selection.$from.node(1).type.name).toBe("bibleQuote");
    expect(next.doc.textContent).toContain("Verlass dich auf Jehova");
  });
});

describe("toggleListCommand", () => {
  it("hängt eine Aufzählung ein und hebt sie wieder heraus", () => {
    let state = stateFromJSON(docJSONFromText("Punkt"));
    state = applyCommand(state, toggleListCommand("bullet_list"));
    expect(isNodeActive(state, "bullet_list")).toBe(true);
    expect(state.doc.textContent).toBe("Punkt");
    state = applyCommand(state, toggleListCommand("bullet_list"));
    expect(isNodeActive(state, "bullet_list")).toBe(false);
    expect(state.doc.textContent).toBe("Punkt");
  });

  it("nummerierte Liste erzeugt list_item-Struktur", () => {
    const state = applyCommand(
      stateFromJSON(docJSONFromText("Eins")),
      toggleListCommand("ordered_list"),
    );
    const json = state.doc.toJSON() as {
      content: { type: string; content?: { type: string }[] }[];
    };
    expect(json.content[0].type).toBe("ordered_list");
    expect(json.content[0].content?.[0].type).toBe("list_item");
  });
});

describe("isNodeActive / headingLevelAt", () => {
  it("isNodeActive ist im Fließtext false und im Zitat true", () => {
    const plain = stateFromJSON(docJSONFromText("Text"));
    expect(isNodeActive(plain, "blockquote")).toBe(false);
    const quoted = stateFromJSON({
      type: "doc",
      content: [
        { type: "blockquote", content: [{ type: "paragraph", content: [{ type: "text", text: "Wort" }] }] },
      ],
    });
    expect(isNodeActive(quoted, "blockquote")).toBe(true);
  });

  it("headingLevelAt meldet die Stufe der Selektion", () => {
    const plain = stateFromJSON(docJSONFromText("Text"));
    expect(headingLevelAt(plain)).toBe(0);
    const heading = stateFromJSON({
      type: "doc",
      content: [
        {
          type: "heading",
          attrs: { level: 2 },
          content: [{ type: "text", text: "Überschrift" }],
        },
      ],
    });
    expect(headingLevelAt(heading)).toBe(2);
  });
});