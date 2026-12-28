/**
 * Rich-Text-Dokumentmodell für Notizen (Task-Gruppe 6).
 *
 * ProseMirror-Schema mit den für Notizen nötigen Knoten (Absatz, Überschrift,
 * Zitat, Aufzählungen) plus zwei eigenen Erweiterungen:
 *
 * - `bibleQuote`: strukturierter Zitatblock mit Bibelstelle, Übersetzung
 *   (fester Standard „NWT“) und Stil. Die Beschriftung (Caption) wird aus den
 *   Attributen gerendert und ist damit nicht als Text editierbar — sie kann
 *   beim Bearbeiten des Zitattexts nicht zerfallen (Task 6.4).
 * - `underline`: Unterstreichung als Mark (Basic-Schema kennt nur stark/kursiv).
 *
 * `bodyTextFromDocJSON` flacht Dokumente deterministisch zu Klartext für den
 * Suchindex ab — 1:1 compatible zur Rust-Extraktion in `src-tauri/src/notes.rs`
 * (`extract_body_text`), damit In-Memory-Backend und Tauri-Kern gleich suchen.
 */
import { Schema, type NodeSpec, type MarkSpec } from "prosemirror-model";
import { schema as basicSchema } from "prosemirror-schema-basic";
import { addListNodes, wrapRangeInList } from "prosemirror-schema-list";
import { liftTarget } from "prosemirror-transform";
import {
  TextSelection,
  type EditorState,
  type Command,
} from "prosemirror-state";

/** Minimalistische DOC-JSON-Form (ProseMirror `doc.toJSON()`). */
export interface DocJSON {
  type: "doc";
  content?: unknown[];
}

/** Unterstreichung als Mark (das Basic-Schema kennt nur strong/em/link). */
const underlineMark: MarkSpec = {
  parseDOM: [
    { tag: "u" },
    { style: "text-decoration=underline" },
    { style: "text-decoration-line=underline" },
  ],
  toDOM() {
    return ["u", 0];
  },
};

/**
 * Structured `bibleQuote`-Knoten: Caption (Bibelstelle · Übersetzung) wird aus
 * den Attributen gerendert, der Inhalt ist ein editierbarer Absatz.
 * `parseDOM` verlangt `data-quote-reference`, damit ein normales Zitat-
 * blockquote (Aufgaben-Toolbar „„ ““) nicht verwechselt wird.
 */
const bibleQuoteNode: NodeSpec = {
  group: "block",
  attrs: {
    reference: { default: "" },
    translation: { default: "NWT" },
    style: { default: "block" },
  },
  content: "paragraph+",
  parseDOM: [
    {
      tag: "blockquote[data-quote-reference]",
      getAttrs(dom) {
        const el = dom as HTMLElement;
        return {
          reference: el.getAttribute("data-quote-reference") ?? "",
          translation: el.getAttribute("data-quote-translation") || "NWT",
          style: el.getAttribute("data-quote-style") || "block",
        };
      },
    },
  ],
  toDOM(node) {
    const reference = (node.attrs.reference as string) || "Neue Bibelstelle";
    // Zitat-Stil (Task 7.5): „Zitatblock“ (Standard), „Kursiv“, „Eigener
    // Absatz“ —Caption (Referenz · Übersetzung) bleibt in allen Stilen
    // erhalten, damit der Zitattext immer mit seiner Referenz verknüpft ist.
    const style = (node.attrs.style as string) || "block";
    const styleClass =
      style === "italic" ? "quote-italic" : style === "paragraph" ? "quote-paragraph" : "quote-block";
    return [
      "blockquote",
      {
        class: styleClass,
        "data-quote-reference": reference,
        "data-quote-translation": node.attrs.translation as string,
        "data-quote-style": style,
      },
      // Caption + Content-Loch (0): der editierbare Zitattext folgt darunter.
      // Das Loch muss Einzelkind seines Parent-Knotens sein (renderSpec),
      // deshalb liegt es im eigenen .quote-content-Wrapper.
      ["div", { class: "quote-ref" }, `${reference} · ${node.attrs.translation}`],
      ["div", { class: "quote-content" }, 0],
    ];
  },
};

/**
 * Notiz-Schema: Basic-Knoten (Absatz, Überschrift, Zitat, hr …) + Listen +
 * `bibleQuote` (direkt vor `blockquote`, damit dessen `parseDOM`-Regel mit
 * `data-quote-reference` Vorrang hat) + `underline`-Mark.
 */
function buildSchema(): Schema {
  // Listen-Knoten mit itemContent "paragraph block*" und Gruppe "block" —
  // passt zur doc-Content-Expression "block+" des Basic-Schemas.
  const withLists = addListNodes(basicSchema.spec.nodes, "paragraph block*", "block");
  const source = withLists.toObject();
  const nodes: Record<string, NodeSpec> = {};
  for (const name of Object.keys(source)) {
    // `bibleQuote` muss VOR `blockquote` stehen: seine parseDOM-Regel
    // (mit `data-quote-reference`) wird sonst von der generischen
    // blockquote-Regel überstimmt und die Caption-Attribute gingen verloren.
    if (name === "blockquote") nodes.bibleQuote = bibleQuoteNode;
    nodes[name] = source[name];
  }
  const marks: Record<string, MarkSpec> = basicSchema.spec.marks.toObject();
  marks.underline = underlineMark;
  return new Schema({ nodes, marks });
}

export const noteSchema: Schema = buildSchema();

/** Leeres Dokument (ein leerer Absatz — wie `EditorState.create` ohne Doc). */
export function emptyDocJSON(): DocJSON {
  return { type: "doc", content: [{ type: "paragraph" }] };
}

/**
 * Klartext → Dokument-JSON: eine Zeile wird ein Absatz. Wird für imported/
 * eingefügte Textinhalte und für Entwürfe ohne Rich-Text-Historie genutzt.
 */
export function docJSONFromText(text: string): DocJSON {
  if (!text) return emptyDocJSON();
  const content = text.split("\n").map((line) =>
    line
      ? { type: "paragraph", content: [{ type: "text", text: line }] }
      : { type: "paragraph" },
  );
  return { type: "doc", content };
}

/** Wahr, wenn `v` eine ProseMirror-Doc-JSON ist (nicht Klartext-Fallback). */
export function isRichDocJSON(v: unknown): v is DocJSON {
  return typeof v === "object" && v !== null && (v as { type?: unknown }).type === "doc";
}

/**
 * Dokument-JSON → Klartext für den Suchindex. Spiegelt die Rust-Extraktion
 * (`extract_body_text`/`walk_text` in src-tauri/src/notes.rs): Absatz-,
 * Überschrift- und bibleQuote-Knoten erzeugen trennende Zeilenumbrüche,
 * Textknoten liefern ihren Text; unbekannte Knoten liefern keinen Text.
 */
export function bodyTextFromDocJSON(json: unknown): string {
  const out: string[] = [];
  walk(json);
  return out.join("");

  function lastChar(): string {
    return out.length > 0 ? out[out.length - 1] : "";
  }

  function walk(node: unknown): void {
    if (Array.isArray(node)) {
      for (const item of node) walk(item);
      return;
    }
    if (typeof node !== "object" || node === null) return;
    const map = node as Record<string, unknown>;
    const type = typeof map.type === "string" ? map.type : "";
    if (type === "bibleQuote" || type === "paragraph" || type === "heading") {
      if (out.length > 0 && lastChar() !== "\n") out.push("\n");
    }
    if (Array.isArray(map.content)) walk(map.content);
    if ((type === "text" || type === "bibleQuote") && typeof map.text === "string") {
      out.push(map.text);
    }
  }
}

/** Zitat-Stile des `bibleQuote`-Knotens (Einstellung „Zitat-Stil"). */
export type BibleQuoteStyle = "block" | "italic" | "paragraph";

/**
 * Command: fügt an der Selektion einen `bibleQuote`-Knoten ein (Task 6.4).
 * Der Cursor landet im Zitatabsatz; umliegenden Text ersetzt die Einfüge-
 * logik von `replaceSelectionWith` (Splits bleiben intakt).
 */
export function insertBibleQuote(
  reference: string,
  text = "",
  style: BibleQuoteStyle = "block",
): Command {
  return (state, dispatch) => {
    const quoteType = state.schema.nodes.bibleQuote;
    const paraType = state.schema.nodes.paragraph;
    if (!quoteType || !paraType) return false;
    const quote = quoteType.create(
      { reference, translation: "NWT", style },
      [paraType.create(null, text ? [state.schema.text(text)] : null)],
    );
    if (dispatch) {
      const { $to } = state.selection;
      const tr = state.tr.replaceSelectionWith(quote);
      // Cursor nah am Ende der Einfüge-Position platzieren (nächste gültige
      // Textselektion — landet im Zitat oder im Folgeabsatz).
      const pos = tr.mapping.map($to.pos, 1);
      const near = TextSelection.near(tr.doc.resolve(pos), 1);
      if (near) tr.setSelection(near);
      dispatch(tr);
    }
    return true;
  };
}

/**
 * Command: wechselt die Listenart der Selektion (Kugel/Nummer). Befindet
 * sich die Selektion bereits in der Zielliste, wird herausgehoben.
 */
export function toggleListCommand(
  listName: "bullet_list" | "ordered_list",
): Command {
  return (state: EditorState, dispatch) => {
    const listType = state.schema.nodes[listName];
    const listItem = state.schema.nodes.list_item;
    if (!listType || !listItem) return false;
    const { $from, $to } = state.selection;
    const range = $from.blockRange($to);
    if (!range) return false;

    // In der Zielliste? Dann bis auf Doc-Ebene herausheben.
    let depth = -1;
    for (let d = $from.depth; d > 0; d--) {
      if ($from.node(d).type === listType) {
        depth = d;
        break;
      }
    }
    if (depth > 0) {
      const target = liftTarget(range);
      if (target === null || target >= depth) return false;
      if (dispatch) dispatch(state.tr.lift(range, target));
      return true;
    }
    // Nicht in einer Liste: als Liste einhängen (wrapRangeInList baut die
    // list_item-Struktur inkl. ggf. nötiger Splits korrekt auf).
    if (dispatch) {
      const tr = state.tr;
      if (!wrapRangeInList(tr, range, listType, null)) return false;
      dispatch(tr);
    }
    return true;
  };
}

/** Wahr, wenn die Selektion in einem Knoten vom Given-Typ steht. */
export function isNodeActive(state: EditorState, name: string): boolean {
  const type = state.schema.nodes[name];
  if (!type) return false;
  const { $from } = state.selection;
  for (let d = $from.depth; d > 0; d--) {
    if ($from.node(d).type === type) return true;
  }
  return false;
}

/** Überschriftenstufe der Selektion (0 = keine Überschrift). */
export function headingLevelAt(state: EditorState): number {
  const heading = state.schema.nodes.heading;
  if (!heading) return 0;
  const { $from } = state.selection;
  for (let d = $from.depth; d > 0; d--) {
    const node = $from.node(d);
    if (node.type === heading) return node.attrs.level as number;
    if (d < $from.depth && node.isBlock) break;
  }
  return 0;
}