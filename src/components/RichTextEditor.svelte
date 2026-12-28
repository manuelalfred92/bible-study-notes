<script lang="ts">
  /**
   * ProseMirror-basierter WYSIWYG-Editor für Notiztexte (Tasks 6.1, 6.4, 6.5,
   * 7.6–7.10).
   *
   * - Dokument-JSON (`body_json`) als Single Source of Truth; `onChange`
   *   meldet jede echte Änderung nach oben (Entwurf/Autosave).
   * - Werkzeugleiste mit Formatstatus (fett/kursiv/unterstrichen, H1/H2,
   *   Listen, Zitat) — aktiver Zustand via Marks/Blocktyp-Abfrage.
   * - Auswahl-Werkzeugleiste (Kopieren + Extensions-Slot für die externe
   *   Suche) folgt Maus-, Touch- und Tastaturselektion über
   *   `document:selectionchange`.
   * - `bibleQuote`-Knoten: Caption aus Attributen, editierbarer Zitatabsatz.
   * - Referenz-Picker (7.8/7.9): Buchpräfix vor dem Cursor ab
   *   `Vorschläge ab` opens die geführte Auswahl; Bestätigung ersetzt nur
   *   das Trigger-Fragment (Einfüge-Service).
   * - Inline-Erkennung (7.6): erkannte Bibelstellen werden pro Textknoten
   *   mit der TS-Engine (Spiegel der Rust-Engine) parsen und markiert;
   *   Klickbar gemäß `Bibelstellen im Text markieren` + `Nur ganze Wörter
   *   erkennen`.
   * - Tippvorschläge (7.10): „Meintest du …?“ mit Übernehmen/Ignorieren —
   *   niemals Auto-Korrektur.
   */
  import { onMount, onDestroy } from "svelte";
  import {
    EditorState,
    Plugin,
    PluginKey,
    TextSelection,
    type StateField,
    type Command,
  } from "prosemirror-state";
  import { Decoration, DecorationSet, EditorView } from "prosemirror-view";
  import type { Node as PMNode } from "prosemirror-model";
  import { keymap } from "prosemirror-keymap";
  import { baseKeymap, toggleMark, setBlockType, wrapIn, lift } from "prosemirror-commands";
  import { history } from "prosemirror-history";
  import {
    inputRules,
    wrappingInputRule,
    textblockTypeInputRule,
  } from "prosemirror-inputrules";
  import {
    noteSchema,
    emptyDocJSON,
    toggleListCommand,
    isNodeActive,
    headingLevelAt,
    type DocJSON,
  } from "../lib/richtext";
  import {
    booksByPrefix,
    detectTrigger,
    parseReferences,
    formatBody,
    formatReference,
    type ReferenceBody,
    type Suggestion,
  } from "../lib/referenceEngine";
  import { insertReference, type PickerSelection } from "../lib/insertion";
  import type { NoteEditorApi } from "../lib/noteEditor.svelte";
  import { settings, setBool } from "../lib/settings.svelte";
  import { currentLayout } from "../lib/layout.svelte";
  import { setActiveArea } from "../lib/state.svelte";
  import { externalOpenSearch } from "../lib/api";
  import { cleanSelectionText } from "../lib/externalSearch";
  import ReferencePicker from "./ReferencePicker.svelte";
  import ExternalSearchDialog from "./ExternalSearchDialog.svelte";
  import "../editor.css";

  let {
    value = null as DocJSON | null,
    onChange = undefined as ((json: DocJSON) => void) | undefined,
    placeholder = "Notiztext …",
    testid = "rich-editor",
    /**
     * Werkzeugleisten-Position (Mockups): „top" = eigenständige Leiste über
     * dem Text (Desktop/Medium), „bottom" = volle Leiste unten im Pane
     * (Phone; via sticky am Scroll-Boden verankert).
     */
    toolbarPlacement = "top" as "top" | "bottom",
    /** Klick auf eine erkannte Inline-Bibelstelle (7.6; Lesefläche in
     * Task 8.x): meldet Buch + Spanne + vollständigen Referenz-Körper. */
    onReferenceActivate = undefined as
      | ((ref: { book: number; from: number; to: number; body: ReferenceBody }) => void)
      | undefined,
    /** Registriert den lebenden Editor für Einfügen aus Leseflächen und
     * Bibel-Bereich (Task 8.7); `null` bei Destroy/Wechsel. */
    registerInsertApi = undefined as
      | ((api: NoteEditorApi | null) => void)
      | undefined,
  } = $props();

  let mountEl = $state<HTMLDivElement>();
  let isEmpty = $state(true);
  /** Aktiver Formatzustand für die Werkzeugleiste (aria-pressed). */
  let active = $state({
    bold: false,
    italic: false,
    underline: false,
    h1: false,
    h2: false,
    ul: false,
    ol: false,
    quote: false,
  });
  /** Auswahl-Werkzeugleiste (Task 6.5). */
  let selBar = $state({ visible: false, x: 0, y: 0, text: "" });
  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  /** Externe Suche (Task 9.x): Bestätigungsdialog + Fehlerzustände.
   *  `bannerError` erscheint ohne Dialog (Direct-Open fehlgeschlagen). */
  let extSearch = $state({ open: false, busy: false, error: "" });
  let extSearchBanner = $state("");

  /** Offener Referenz-Picker (7.8): Trigger-Fragment + Kartenposition. */
  let picker = $state<{
    query: string;
    trigger: { from: number; to: number } | null;
    x: number;
    y: number;
  } | null>(null);
  /** Zuletzt weggedrücktes Trigger-Token — verhindert sofortiges Wiederauf-
   * gehen beim Weiter-/Rückertippen desselben Tokens. */
  let dismissedToken = "";
  let triggerTimer: ReturnType<typeof setTimeout> | undefined;

  /** Aktiver Tippvorschlag (7.10) — PM-Positionen + Beschriftung. */
  let suggestion = $state<{
    from: number;
    to: number;
    label: string;
    replacement: string;
    key: string;
  } | null>(null);
  let dismissedSuggestionKey = "";
  let suggestionTimer: ReturnType<typeof setTimeout> | undefined;

  /** Import-Aufforderung nach Einfügen ohne NWT (7.9). */
  let importPrompt = $state(false);

  let view: EditorView | undefined;
  /** wahr, sobald der Nutzer im Editor getippt/klickt hat — steuert, ob
   * Einfügen aus der Lesefläche an der Selektion oder am Dokumentende
   * landet (Task 8.7). */
  let caretTouched = false;
  /** Plugins des Views — applyValue muss sie behalten, sonst verlören
   * Dekorationen, Keymap und Historie beim Notizwechsel ihre Zustände. */
  let editorPlugins: Plugin[] = [];
  /** Zuletzt gemeldetes/angewandtes Dokument — verhindert Echo-Schleifen. */
  let lastEmitted = "";

  // --- Inline-Referenz-Dekorationen (Task 7.6) ------------------------------
  // Parsing pro Textknoten mit der TS-Engine (Spiegel der Rust-Engine;
  // UTF-16-Indizes == PM-Positionen im Textknoten). Ohne Bibel-DB nur
  // Katalog-Grenzen — Vers-genaue Grenzen liefert Task 8.x über die DB.

  const REFRESH_META = "bnotes.refreshRefs";

  interface RefHit {
    from: number;
    to: number;
    book: number;
    key: string;
    /** Vollständiger Referenz-Körper (für die Lesefläche, Task 8.1). */
    body: ReferenceBody;
  }

  function collectRefHits(doc: PMNode): RefHit[] {
    const hits: RefHit[] = [];
    doc.descendants((node, pos) => {
      if (!node.isText || !node.text) return true;
      const parsed = parseReferences(node.text, undefined, settings.wholeWordsOnly);
      for (const ref of parsed.references) {
        hits.push({
          from: pos + ref.span[0],
          to: pos + ref.span[1],
          book: ref.book,
          key: `${ref.book}:${pos + ref.span[0]}`,
          body: ref.body,
        });
      }
      return true;
    });
    return hits;
  }

  interface RefFieldState {
    decos: Decoration[];
    activeKey: string;
  }

  function buildRefDecos(doc: PMNode, activeKey: string): Decoration[] {
    if (!settings.highlightReferences) return [];
    const hits = collectRefHits(doc);
    return hits.map((hit) =>
      // Inline-Deko: fügt den Attributen das Textknoten-Element hinzu
      // (Klicktarget für 7.6); Spannen liegen innerhalb eines Textknotens.
      // `data-ref-body` trägt den vollständigen Referenz-Körper (JSON),
      // damit die Lesefläche ohne erneutes Parsen auskommt (Task 8.1).
      Decoration.inline(hit.from, hit.to, {
        class: hit.key === activeKey ? "bible-ref bible-ref-active" : "bible-ref",
        "data-ref-book": String(hit.book),
        "data-ref-key": hit.key,
        "data-ref-from": String(hit.from),
        "data-ref-to": String(hit.to),
        "data-ref-body": JSON.stringify(hit.body),
        title: "Bibelstelle öffnen",
      }),
    );
  }

  // StateField ist in prosemirror-state 1.4.x ein Plain-Objekt (init/apply),
  // keine Klasse — kein `StateField.define`.
  const refKey = new PluginKey<RefFieldState>("bnotesRefs");

  const refField: StateField<RefFieldState> = {
    init: (config) => ({
      decos: config.doc ? buildRefDecos(config.doc, "") : [],
      activeKey: "",
    }),
    apply: (tr, value, _oldState, newState) => {
      const meta = tr.getMeta(REFRESH_META);
      if (meta !== undefined) {
        const key = meta as string;
        return { decos: buildRefDecos(newState.doc, key), activeKey: key };
      }
      if (tr.docChanged) {
        return {
          decos: buildRefDecos(newState.doc, value.activeKey),
          activeKey: value.activeKey,
        };
      }
      return value;
    },
  };

  const refPlugin: Plugin = new Plugin({
    key: refKey,
    state: refField,
    props: {
      decorations: (state) => {
        const value = refKey.getState(state);
        return value
          ? DecorationSet.create(state.doc, [...value.decos])
          : DecorationSet.empty;
      },
    },
  });

  function docIsEmpty(): boolean {
    if (!view) return true;
    const json = view.state.doc.toJSON();
    const content = (json as { content?: unknown[] }).content ?? [];
    return (
      content.length === 0 ||
      (content.length === 1 &&
        (content[0] as { type?: string }).type === "paragraph" &&
        !(content[0] as { content?: unknown[] }).content)
    );
  }

  function refreshActive(): void {
    if (!view) return;
    const st = view.state;
    const markActive = (name: string): boolean => {
      const mark = st.schema.marks[name];
      if (!mark) return false;
      const sel = st.selection;
      // Hinweis: $from/$to dürfen in .svelte-Dateien nicht destrukturiert
      // werden ($-Präfix ist Svelte vorbehalten) — daher Property-Zugriff.
      if (sel.empty) {
        // MarkType.isInSet liefert das Mark oder undefined.
        return mark.isInSet(st.storedMarks ?? sel.$from.marks()) !== undefined;
      }
      return st.doc.rangeHasMark(sel.$from.pos, sel.$to.pos, mark);
    };
    const level = headingLevelAt(st);
    active = {
      bold: markActive("strong"),
      italic: markActive("em"),
      underline: markActive("underline"),
      h1: level === 1,
      h2: level === 2,
      ul: isNodeActive(st, "bullet_list"),
      ol: isNodeActive(st, "ordered_list"),
      quote: isNodeActive(st, "blockquote"),
    };
    isEmpty = docIsEmpty();
  }

  function emitChange(): void {
    if (!view) return;
    const json = view.state.doc.toJSON() as DocJSON;
    const serialized = JSON.stringify(json);
    refreshActive();
    // Nur echte Dokumentänderungen melden (Meta-Trs wie Aktivierung oder
    // Deko-Refresh dürfen den Entwurf nicht als „geändert" markieren).
    if (serialized === lastEmitted) return;
    lastEmitted = serialized;
    onChange?.(json);
  }

  /**Extern übergebenes Dokument übernehmen (Notizwechsel, Laden). */
  function applyValue(next: DocJSON | null): void {
    if (!view) return;
    const json = next ?? emptyDocJSON();
    const serialized = JSON.stringify(json);
    if (serialized === lastEmitted) return; // eigene Änderung, kein Echo
    let doc;
    try {
      doc = noteSchema.nodeFromJSON(json);
    } catch {
      doc = noteSchema.nodeFromJSON(emptyDocJSON());
    }
    // Inhaltlicher Vergleich über die kanonische Editor-Form, nicht über die
    // rohe JSON-Reihenfolge: derselbe Inhalt mit anderen Schlüsselreihen-
    // folge (z. B. Rückspiegelung nach dem Speichern) darf den Zustand
    // NICHT neu bauen — ein neuer EditorState würde den Cursor mitten im
    // Tippen an den Dokumentanfang springen lassen.
    const canonical = JSON.stringify(doc.toJSON());
    if (canonical === JSON.stringify(view.state.doc.toJSON())) return;
    view.updateState(
      EditorState.create({ doc, schema: noteSchema, plugins: editorPlugins }),
    );
    // Kanonisch: die vom Editor selbst serialisierte Form — so erkennt die
    // Dedup in emitChange spätere Meta-Trs als „unverändert".
    lastEmitted = canonical;
    closePicker();
    suggestion = null;
    refreshActive();
  }

  function run(command: Command): void {
    if (!view) return;
    command(view.state, view.dispatch, view);
    view.focus();
    refreshActive();
  }

  /** Überschrift ein-/ausschalten (level 1/2). */
  function toggleHeading(level: number): void {
    if (!view) return;
    const st = view.state;
    const heading = st.schema.nodes.heading;
    const paragraph = st.schema.nodes.paragraph;
    if (!heading || !paragraph) return;
    const cmd =
      headingLevelAt(st) === level
        ? setBlockType(paragraph)
        : setBlockType(heading, { level });
    run(cmd);
  }

  /** Zitatblock ein-/ausschalten („ “ aus der Mockup-Toolbar). */
  function toggleQuote(): void {
    if (!view) return;
    const st = view.state;
    const blockquote = st.schema.nodes.blockquote;
    if (!blockquote) return;
    run(isNodeActive(st, "blockquote") ? lift : wrapIn(blockquote));
  }

  // --- Referenz-Picker: Trigger-Erkennung (Task 7.8) ------------------------
  // Getipptes Token vor dem Cursor; Präfix-Match ab `Vorschläge ab`
  // Zeichen an einem Wortanfang. Debounced (150 ms), ohne Fokus-Diebstahl.

  function closePicker(): void {
    if (picker) picker = null;
  }

  function caretCoords(pos: number): { x: number; y: number } {
    if (view) {
      try {
        const rect = view.coordsAtPos(pos);
        if (rect) return { x: rect.left, y: rect.bottom };
      } catch {
        // jsdom u. E. ohne Layout — Fallback unten.
      }
    }
    const r = mountEl?.getBoundingClientRect();
    return { x: (r?.left ?? 0) + 40, y: (r?.top ?? 0) + 80 };
  }

  function scheduleTriggerCheck(): void {
    clearTimeout(triggerTimer);
    triggerTimer = setTimeout(checkTrigger, 150);
  }

  function checkTrigger(): void {
    if (!view) return;
    const st = view.state;
    const sel = st.selection;
    if (!sel.empty) {
      closePicker();
      return;
    }
    const pos = sel.from;
    const scanFrom = Math.max(sel.$from.start(), pos - 40);
    const before = st.doc.textBetween(scanFrom, pos, "\n", "");
    // Trailing-Token inkl. optionalem Ordinalpräfix („1. Mos") und
    // Schwellwert „Vorschläge ab" (3/4/5) — siehe detectTrigger.
    const trig = detectTrigger(before, settings.suggestionTriggerLength);
    if (!trig) {
      closePicker();
      return;
    }
    const token = trig.token;
    const matches = booksByPrefix(token, 30);
    if (matches.length === 0) {
      picker = null;
      return;
    }
    // Weggedrückt gilt nur für das genaue Token; ändert sich das Token
    // (Weitippen/Rücktippen auf einen neuen Stand), hebt der Reset auf.
    if (token === dismissedToken) {
      picker = null;
      return;
    }
    if (dismissedToken !== "") dismissedToken = "";
    // Trigger-Spanne umfasst auch das Ordinalpräfix („1. Mos" vollständig),
    // damit die Bestätigung keinen Fragment-Überschuss lässt.
    const trigger = { from: scanFrom + trig.from, to: scanFrom + trig.to };
    if (picker) {
      // Offen: Spanne/Abfrage aktualisieren (Weitertippen).
      picker = { query: token, trigger, x: picker.x, y: picker.y };
      return;
    }
    const coords = caretCoords(pos);
    picker = { query: token, trigger, x: coords.x, y: coords.y };
  }

  async function onPickerInsert(sel: PickerSelection): Promise<void> {
    if (!view) return;
    const span = picker?.trigger ?? null;
    // Spannen-Verifikation: hat sich der Text seit der Erkennung geändert,
    // an der Selektion einfügen statt mit veralteten Positionen.
    let trigger = span;
    if (span) {
      const current = view.state.doc.textBetween(span.from, span.to, "\n", "");
      if (current !== picker?.query) trigger = null;
    }
    const result = await insertReference(
      view.state,
      view.dispatch,
      { book: sel.book, body: sel.body },
      { trigger, quoteOverride: sel.quoteOverride },
    );
    dismissedToken = "";
    closePicker();
    view.focus();
    if (result.missingNwt) importPrompt = true;
  }

  function onPickerClose(): void {
    // Wegdrücken lässt den Text unverändert (Spec); Token merken, damit
    // dasselbe Token nicht sofort wieder aufplatzt.
    if (picker) dismissedToken = picker.query;
    closePicker();
  }

  function openToolbarPicker(): void {
    if (!view) return;
    const pos = view.state.selection.from;
    const coords = caretCoords(pos);
    dismissedToken = "";
    picker = { query: "", trigger: null, x: coords.x, y: coords.y };
  }

  // --- Inline-Referenz-Klick (Task 7.6) --------------------------------------

  function onEditorClick(e: MouseEvent): void {
    if (!view) return;
    const target = e.target instanceof Element ? e.target.closest(".bible-ref") : null;
    if (!target) return;
    const key = target.getAttribute("data-ref-key");
    const book = Number(target.getAttribute("data-ref-book"));
    if (!key || !Number.isFinite(book)) return;
    // Aktivierung markieren (Deko-Refresh) und nach oben melden.
    view.dispatch(view.state.tr.setMeta(REFRESH_META, key));
    const from = Number(target.getAttribute("data-ref-from") ?? "0");
    // Vollständiger Körper aus der Deko (Fallback: erneutes Parsen des
    // Textknotens, falls die Deko ohne `data-ref-body` entstanden ist).
    let body: ReferenceBody | null = null;
    const raw = target.getAttribute("data-ref-body");
    if (raw) {
      try {
        body = JSON.parse(raw) as ReferenceBody;
      } catch {
        body = null;
      }
    }
    if (!body) {
      const text = target.textContent ?? "";
      const parsed = parseReferences(text, undefined, settings.wholeWordsOnly);
      body = parsed.references[0]?.body ?? null;
    }
    if (!body) return;
    caretTouched = true;
    onReferenceActivate?.({ book, from, to: from, body });
  }

  // --- Live-Editor-API für Leseflächen/Bibel-Bereich (Task 8.7) ------------

  const insertApi: NoteEditorApi = {
    insert: async (target, opts = {}) => {
      if (!view) {
        return { ok: false, quoteIncluded: false, missingNwt: false };
      }
      const st = view.state;
      // Cursor nie gesetzt (der Nutzer hat nie getippt/klickt): am
      // Dokumentende einfügen statt am Standard-Anker.
      if (!caretTouched && st.selection.empty) {
        try {
          const near = TextSelection.near(st.doc.resolve(st.doc.content.size), -1);
          view.dispatch(st.tr.setSelection(near));
        } catch {
          // Fallback: bestehenden Selektions-Anker nutzen.
        }
      }
      const result = await insertReference(view.state, view.dispatch, target, opts);
      view.focus();
      refreshActive();
      return result;
    },
  };

  // --- Tippvorschläge (Task 7.10) --------------------------------------------

  function scheduleSuggestionCheck(): void {
    clearTimeout(suggestionTimer);
    suggestionTimer = setTimeout(checkSuggestion, 250);
  }

  function checkSuggestion(): void {
    if (!view || !settings.typoSuggestions) {
      suggestion = null;
      return;
    }
    const holder: {
      found: { from: number; to: number; label: string; replacement: string; key: string } | null;
    } = { found: null };
    view.state.doc.descendants((node, pos) => {
      if (holder.found) return false;
      if (!node.isText || !node.text) return true;
      const parsed = parseReferences(node.text, undefined, settings.wholeWordsOnly);
      const s: Suggestion | undefined = parsed.suggestions[0];
      if (!s) return true;
      const from = pos + s.tokenSpan[0];
      const to = pos + (s.tail !== null ? s.spanEnd : s.tokenSpan[1]);
      const tokenText = node.text.slice(s.tokenSpan[0], s.tokenSpan[1]);
      const label = `Meintest du ${s.name}${s.tail !== null ? ` ${formatBody(s.tail)}` : ""}?`;
      // Ersetzung folgt `Referenz-Format` (Kurz = Kurzform, Lang = Langform).
      const replacement =
        s.tail !== null
          ? (formatReference(s.book, s.tail, settings.referenceFormat) ??
            `${s.name} ${formatBody(s.tail)}`)
          : s.name;
      // Ignorieren gilt pro Buch+Token — nicht pro Position (Positionen
      // wandern bei jeder Tasteneingabe).
      holder.found = { from, to, label, replacement, key: `${s.book}:${tokenText}` };
      return false;
    });
    if (holder.found && holder.found.key === dismissedSuggestionKey) {
      suggestion = null;
      return;
    }
    suggestion = holder.found;
  }

  function applySuggestion(): void {
    if (!view || !suggestion) return;
    // Ersetzt NUR die fehlerhafte Referenz-Spanne (Buch + Zahl-Teil) —
    // niemals den umgebenden Text („Übernehmen" ist keine Auto-Korrektur).
    view.dispatch(
      view.state.tr.replaceRangeWith(
        suggestion.from,
        suggestion.to,
        noteSchema.text(suggestion.replacement),
      ),
    );
    dismissedSuggestionKey = suggestion.key;
    suggestion = null;
    view.focus();
  }

  function ignoreSuggestion(): void {
    if (suggestion) dismissedSuggestionKey = suggestion.key;
    suggestion = null;
  }

  // --- Auswahl-Werkzeugleiste (Task 6.5) -----------------------------------
  function hideSelBar(): void {
    if (selBar.visible) selBar = { visible: false, x: 0, y: 0, text: "" };
  }

  function onSelectionChange(): void {
    if (!view) return;
    const sel = window.getSelection();
    if (!sel || sel.rangeCount === 0 || sel.isCollapsed) {
      hideSelBar();
      return;
    }
    const range = sel.getRangeAt(0);
    let node: Node | null = range.commonAncestorContainer;
    if (node.nodeType === Node.TEXT_NODE) node = node.parentElement;
    if (!node || !view.dom.contains(node)) {
      hideSelBar(); // Tap außerhalb des Editors
      return;
    }
    const text = sel.toString();
    if (!text) {
      hideSelBar();
      return;
    }
    // jsdom (und einige Polyfills) kennen Range.getBoundingClientRect nicht.
    const rect =
      typeof range.getBoundingClientRect === "function"
        ? range.getBoundingClientRect()
        : { left: 0, top: 0, width: 0, height: 0 };
    const x = Math.min(Math.max(rect.left + rect.width / 2, 90), window.innerWidth - 90);
    selBar = { visible: true, x, y: Math.max(rect.top, 44), text };
    refreshActive();
  }

  async function copySelection(): Promise<void> {
    try {
      await navigator.clipboard.writeText(selBar.text);
      copied = true;
      clearTimeout(copyTimer);
      copyTimer = setTimeout(() => (copied = false), 1600);
    } catch {
      // Ohne Clipboard-Berechtigung bleibt die Auswahl erhalten.
    }
  }

  // --- Externe Suche (Task 9.x, OpenSpec external-search) ------------------
  // Übergabe ausschließlich an den Systembrowser (Rust `external_open_search`
  // baut die Google-Such-URL und öffnet sie). Kein Fetch, kein eingebetteter
  // Inhalt, keine stores; Abbrechen/Fehler lassen Notiz und Auswahl unverändert.

  /** Startet die externe Suche: Direct-Open oder Bestätigungsdialog. */
  function startExternalSearch(): void {
    const cleaned = cleanSelectionText(selBar.text);
    if (!cleaned) return; // Leere Auswahl: keine Aktion (Spec).
    if (settings.externalSearchDirectOpen) {
      void runExternalSearch(cleaned);
      return;
    }
    extSearch = { open: true, busy: false, error: "" };
  }

  /** Übergibt die bereinigte Suche an den Browser; meldet Fehler klar. */
  async function runExternalSearch(text: string): Promise<void> {
    extSearch = { open: extSearch.open, busy: true, error: "" };
    try {
      await externalOpenSearch(text);
      extSearch = { open: false, busy: false, error: "" };
      extSearchBanner = "";
    } catch (e) {
      const message =
        e instanceof Error && e.message
          ? e.message
          : "Der Standardbrowser konnte nicht geöffnet werden.";
      if (extSearch.open) {
        // Bestätigung bleibt offen: Nutzer kann erneut bestätigen oder
        // abbrechen — kein Retry über einen anderen Dienst.
        extSearch = { open: true, busy: false, error: message };
      } else {
        extSearchBanner = message;
      }
    }
  }

  /** Bricht ab: Dialog zu, Auswahl und Notiz unverändert (Spec). */
  function cancelExternalSearch(): void {
    extSearch = { open: false, busy: false, error: "" };
  }

  /** Bestätigt; „Immer direkt öffnen" wird hier persistiert (Task 9.4). */
  function confirmExternalSearch(always: boolean): void {
    if (always) setBool("externalSearchDirectOpen", true);
    void runExternalSearch(cleanSelectionText(selBar.text));
  }

  function onKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      // Der Externe-Suche-Dialog fängt Escape selbst ab und lässt die
      // Auswahl erhalten — hier nicht zusätzlich die Werkzeugleiste blenden.
      if (extSearch.open) return;
      hideSelBar();
      // Den Picker schließt dessen eigener Fenster-Handler (und merkt sich
      // dort das weggedrückte Token) — hier nicht doppelt schließen.
    } else {
      caretTouched = true;
    }
  }

  onMount(() => {
    if (!mountEl) return;
    let doc;
    try {
      doc = noteSchema.nodeFromJSON(value ?? emptyDocJSON());
    } catch {
      doc = noteSchema.nodeFromJSON(emptyDocJSON());
    }
    const rules = [
      inputRules({
        rules: [
          // `> ` → Zitatblock; `# `–`### ` → Überschriften. Listen werden
          // bewusst nur per Toolbar geschaltet (verschachtelte List-Struktur).
          wrappingInputRule(/^\s*>\s$/, noteSchema.nodes.blockquote),
          textblockTypeInputRule(/^(#{1,3})\s$/, noteSchema.nodes.heading, (m) => ({
            level: m[1].length,
          })),
        ],
      }),
    ];
    editorPlugins = [history(), keymap(baseKeymap), refPlugin, ...rules];
    view = new EditorView(mountEl, {
      state: EditorState.create({
        doc,
        schema: noteSchema,
        plugins: editorPlugins,
      }),
      attributes: {
        role: "textbox",
        "aria-multiline": "true",
        "aria-label": "Notiztext",
        "data-testid": testid,
      },
    });
    // Kanonische Form für die Dedup in emitChange/applyValue (Meta-Trs wie
    // Deko-Refresh dürfen den Entwurf nicht als „geändert" melden).
    lastEmitted = JSON.stringify(view.state.doc.toJSON());
    // Jede Transaktion (Tasten, Toolbar, Paste) über emitChange melden;
    // Trigger-/Vorschlags-Checks laufen gedehnt dahinter.
    const baseDispatch = view.dispatch.bind(view);
    view.dispatch = (...args: Parameters<EditorView["dispatch"]>) => {
      baseDispatch(...args);
      emitChange();
      scheduleTriggerCheck();
      scheduleSuggestionCheck();
    };
    view.dom.addEventListener("click", onEditorClick);
    document.addEventListener("selectionchange", onSelectionChange);
    document.addEventListener("keydown", onKeydown);
    refreshActive();
    scheduleSuggestionCheck();
    // Lebenden Editor für Einfügen aus Leseflächen registrieren (8.7).
    registerInsertApi?.(insertApi);
  });

  onDestroy(() => {
    registerInsertApi?.(null);
    document.removeEventListener("selectionchange", onSelectionChange);
    document.removeEventListener("keydown", onKeydown);
    clearTimeout(copyTimer);
    clearTimeout(triggerTimer);
    clearTimeout(suggestionTimer);
    view?.destroy();
    view = undefined;
  });

  // Externe Wertänderung (Notizwechsel/-laden) übernehmen.
  $effect(() => {
    const v = value;
    if (view) applyValue(v);
  });

  // Einstellungen sofort wirksam machen (7.6): Dekorationen neu berechnen.
  $effect(() => {
    // Diese Lesen registrieren die Werte als Abhängigkeiten (Svelte-5-Runes):
    // Änderungen an Highlight/Ganz-Wörter/Tippvorschläge rechnen Dekos und
    // Vorschläge sofort neu.
    void settings.highlightReferences;
    void settings.wholeWordsOnly;
    void settings.typoSuggestions;
    if (!view) return;
    view.dispatch(view.state.tr.setMeta(REFRESH_META, ""));
    scheduleSuggestionCheck();
  });
</script>

<div class={["editor-root", toolbarPlacement === "bottom" && "toolbar-bottom"]}>
  <div class="editor-toolbar" role="toolbar" aria-label="Formatieren" data-testid="editor-toolbar">
    <button
      type="button"
      class={["tool-btn", active.bold && "active"]}
      aria-pressed={active.bold}
      aria-label="Fett"
      title="Fett (Strg+B)"
      data-testid="fmt-bold"
      onclick={() => run(toggleMark(noteSchema.marks.strong))}
    ><b>B</b></button>
    <button
      type="button"
      class={["tool-btn", active.italic && "active"]}
      aria-pressed={active.italic}
      aria-label="Kursiv"
      title="Kursiv (Strg+I)"
      data-testid="fmt-italic"
      onclick={() => run(toggleMark(noteSchema.marks.em))}
    ><i>I</i></button>
    <button
      type="button"
      class={["tool-btn", active.underline && "active"]}
      aria-pressed={active.underline}
      aria-label="Unterstrichen"
      title="Unterstrichen"
      data-testid="fmt-underline"
      onclick={() => run(toggleMark(noteSchema.marks.underline))}
    ><u>U</u></button>
    <span class="tool-sep" aria-hidden="true"></span>
    <button
      type="button"
      class={["tool-btn", active.h1 && "active"]}
      aria-pressed={active.h1}
      aria-label="Überschrift 1"
      data-testid="fmt-h1"
      style="font-size:11px;font-weight:800"
      onclick={() => toggleHeading(1)}
    >H1</button>
    <button
      type="button"
      class={["tool-btn", active.h2 && "active"]}
      aria-pressed={active.h2}
      aria-label="Überschrift 2"
      data-testid="fmt-h2"
      style="font-size:12px;font-weight:700"
      onclick={() => toggleHeading(2)}
    >H2</button>
    <span class="tool-sep" aria-hidden="true"></span>
    <button
      type="button"
      class={["tool-btn", active.ul && "active"]}
      aria-pressed={active.ul}
      aria-label="Aufzählungsliste"
      data-testid="fmt-ul"
      onclick={() => run(toggleListCommand("bullet_list"))}
    >
      <svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="M8 6h13M8 12h13M8 18h13" /><circle cx="3.5" cy="6" r="1" /><circle cx="3.5" cy="12" r="1" /><circle cx="3.5" cy="18" r="1" /></svg>
    </button>
    <button
      type="button"
      class={["tool-btn", active.ol && "active"]}
      aria-pressed={active.ol}
      aria-label="Nummerierte Liste"
      data-testid="fmt-ol"
      style="font-size:11px"
      onclick={() => run(toggleListCommand("ordered_list"))}
    >1.</button>
    <button
      type="button"
      class={["tool-btn tool-quote", active.quote && "active"]}
      aria-pressed={active.quote}
      aria-label="Zitat"
      data-testid="fmt-quote"
      onclick={toggleQuote}
    >„ “</button>
    <span class="spacer" style="flex:1"></span>
    <button
      type="button"
      class="tool-btn insert-bible"
      aria-label="Bibelstelle einfügen"
      title="Bibelstelle einfügen"
      data-testid="insert-bible-quote"
      onclick={openToolbarPicker}
    >
      <svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6c-2-1.5-4.5-2-8-2v14c3.5 0 6 .5 8 2 2-1.5 4.5-2 8-2V4c-3.5 0-6 .5-8 2Z" /><path d="M12 6v14M8 11h8" /></svg>
      <span class="insert-label insert-label-full">Bibelstelle einfügen</span>
      <span class="insert-label insert-label-short">Bibelstelle</span>
    </button>
  </div>
  {#if importPrompt}
    <!-- 7.9: NWT fehlte beim Einfügen — Referenz steht, jetzt Import anbieten. -->
    <div class="import-banner" role="status" data-testid="import-prompt-banner">
      <span>NWT nicht importiert — die Referenz wurde ohne Vers-Text eingefügt.</span>
      <button type="button" data-testid="import-prompt-btn" onclick={() => {
        importPrompt = false;
        setActiveArea("import");
      }}>
        NWT importieren
      </button>
      <button
        type="button"
        class="banner-close"
        aria-label="Hinweis schließen"
        onclick={() => { importPrompt = false; }}
      >✕</button>
    </div>
  {/if}
  {#if suggestion && settings.typoSuggestions}
    <!-- 7.10: Vorschlag nur — Übernehmen ersetzt die Spanne bewusst,
         Ignorieren lässt den Text unverändert. -->
    <div class="suggestion-bar" role="status" data-testid="ref-suggestion">
      <span class="suggestion-text">{suggestion.label}</span>
      <button type="button" data-testid="suggestion-apply" onclick={applySuggestion}>
        Übernehmen
      </button>
      <button type="button" data-testid="suggestion-ignore" onclick={ignoreSuggestion}>
        Ignorieren
      </button>
    </div>
  {/if}
  <!-- ProseMirror rendert in diese Fläche (attribute: role=textbox). -->
  <div
    class={["editor-mount", isEmpty && "is-empty"]}
    bind:this={mountEl}
    style={`--ph: "${placeholder}";`}
  ></div>
</div>

{#if picker}
  <ReferencePicker
    query={picker.query}
    x={picker.x}
    y={picker.y}
    compact={currentLayout() === "compact"}
    onClose={onPickerClose}
    onInsert={onPickerInsert}
    onImport={() => {
      closePicker();
      setActiveArea("import");
    }}
  />
{/if}

{#if selBar.visible && settings.selectionToolbar}
  <div
    class="selection-toolbar"
    style="left:{selBar.x}px;top:{selBar.y - 8}px;transform:translate(-50%,-100%)"
    role="toolbar"
    aria-label="Textauswahl"
    data-testid="selection-toolbar"
  >
    <button type="button" data-testid="sel-copy" onclick={copySelection}>
      {copied ? "Kopiert ✓" : "Kopieren"}
    </button>
    {#if settings.externalSearchEnabled}
      <!-- Slot nur bei aktivierter Option (Spec: ohne Opt-in keine Aktion).
           Die Aktion selbst läuft erst nach Klick + Bestätigung. -->
      <span data-testid="sel-external-slot">
        <button
          type="button"
          data-testid="sel-external-search"
          aria-label="Auf jw.org suchen"
          onclick={startExternalSearch}
        >Auf jw.org suchen</button>
      </span>
    {/if}
  </div>
{/if}

{#if extSearch.open}
  <ExternalSearchDialog
    text={selBar.text}
    error={extSearch.error}
    busy={extSearch.busy}
    onCancel={cancelExternalSearch}
    onConfirm={confirmExternalSearch}
  />
{/if}

{#if extSearchBanner}
  <div class="ext-search-banner" role="alert" data-testid="external-search-banner">
    {extSearchBanner}
  </div>
{/if}

<style>
  .editor-root {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  /* Fehlerbanner der externen Suche (Task 9.5): fester Hinweis, wenn der
     Browser nicht geöffnet werden konnte — Notiz und Auswahl bleiben. */
  .ext-search-banner {
    position: fixed;
    left: 50%;
    bottom: 18px;
    transform: translateX(-50%);
    z-index: 70;
    max-width: min(420px, calc(100vw - 32px));
    padding: 10px 14px;
    border-radius: 12px;
    border: 1px solid color-mix(in srgb, var(--danger) 40%, var(--line));
    background: var(--panel);
    color: var(--danger);
    box-shadow: var(--shadow);
    font-size: 12.5px;
    font-weight: 600;
    line-height: 1.45;
  }
  /* Phone-Leiste unten (Mockup phone-editor): volle Breite, oben begrenzt.
     Sticky am Scroll-Boden, damit sie beim Scrollen sichtbar bleibt. */
  .editor-root.toolbar-bottom .editor-toolbar {
    order: 2;
    position: sticky;
    bottom: 0;
    z-index: 5;
    margin-bottom: 0;
  }
  .insert-label {
    font-weight: 650;
  }
  .insert-label-short {
    display: none;
  }
  .editor-root.toolbar-bottom .insert-label-full {
    display: none;
  }
  .editor-root.toolbar-bottom .insert-label-short {
    display: inline;
  }
  /* Import-Aufforderung (7.9) und Tippvorschlag (7.10): dezente Leisten
     zwischen Toolbar und Text. */
  .import-banner,
  .suggestion-bar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 14px;
    font-size: 14px;
    border-bottom: 1px solid var(--line);
    background: var(--accent-soft);
    color: var(--text);
  }
  .import-banner span,
  .suggestion-text {
    flex: 1;
    min-width: 0;
  }
  .import-banner button,
  .suggestion-bar button {
    min-height: 36px;
    padding: 4px 12px;
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .suggestion-bar button[data-testid="suggestion-apply"] {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .banner-close {
    border: 0 !important;
    background: none !important;
    color: var(--muted) !important;
    font-size: 14px;
  }
</style>