/**
 * Geteilter App-Zustand (Svelte-5-Runes-Modul).
 *
 * Bewusst modul-global: Notizen-Auswahl, Entwurf, aktive Kategorie und
 * aktiver Bereich überleben Pane-Remounts beim Layoutwechsel (Task 3.5).
 * Die Datenquellen sind austauschbar: `backend` ruft im Betrieb Tauri-IPC,
 * Tests injizieren einen In-Memory-Stub.
 *
 * Task-Gruppe 6 ergänzt:
 * - Entwurf mit Rich-Text-Dokument (`bodyJson`) neben `bodyText` und
 *   `dirty`/`loaded`-Flaggen; `saveDraft` sichert Entwurf oder Erstentwurf.
 * - Autosave mit Debounce (`markDraftChanged` plant, `flushAutosave`
 *   erzwingt) — der Timer lebt hier, damit Navigations-Guards ihn leeren.
 * - Navigations-Guard (`ui.pendingNav` + `request*`-Wrapper): bei ungespei-
 *   cherten Änderungen und Autosave aus fragt die App Speichern/Verwerfen/
 *   Abbrechen; rohe `selectNote`/`startNewNote`/`setActiveArea` bleiben für
 *   Tests ungeschützt.
 * - Lösch-Bestätigung (`ui.deleteConfirmId`).
 *
 * Runes-Regeln: Exportierter `$state`-Wert darf nie neu zugewiesen werden
 * (Compiler: state_invalid_export). Die UI-Skalare liegen deshalb in einem
 * `$state`-Objekt, dessen Eigenschaften mutiert werden; `notes` und
 * `drafts` werden per splice/delete verändert, nie neu gebunden. `backend`
 * ist kein reaktiver Zustand und bleibt ein normales `export let`.
 */
import type { Category, Note, NoteSummary, SourceKind } from "./api";
import { settings } from "./settings.svelte";
import {
  bodyTextFromDocJSON,
  docJSONFromText,
  isRichDocJSON,
  type DocJSON,
} from "./richtext";

// Für Komponenten: Category aus dem zentralen State-Modul beziehen.
export type { Category };

export type Area = "notizen" | "bibel" | "import" | "einstellungen";

export interface NoteDraft {
  title: string;
  /** Klartext-Spiegel (Suchindex-Kompatibilität, Import-Pfade). */
  bodyText: string;
  /** ProseMirror-Dokument des Richten-Texts; null bis geladen/geschrieben. */
  bodyJson: DocJSON | null;
  /** Kategorie; null = noch keine Auswahl (beim Anlegen greift der Standard). */
  category: Category | null;
  /** Ungespeicherte Änderungen seit dem letzten Speichern. */
  dirty: boolean;
  /** Vollständiger Inhalt wurde aus dem Backend geladen. */
  loaded: boolean;
}

/** Ausstehende Navigation, die auf die Guard-Entscheidung wartet. */
export interface PendingNav {
  area: Area;
  noteId: string | null;
  newNote: boolean;
  /** Einzelpane-Editor schließen (Zurück-Button), Auswahl behalten. */
  closeEditor: boolean;
}

export interface Backend {
  listNotes(filter: {
    category: Category | null;
    query: string | null;
  }): Promise<NoteSummary[]>;
  getNote(id: string): Promise<Note>;
  createNote(input: {
    title: string;
    category: Category;
    bodyText: string;
    bodyJson?: unknown;
    /** Quellen-Kennzeichnung (Paste-Import); Standard: „manual". */
    sourceKind?: SourceKind;
  }): Promise<Note>;
  updateNote(
    id: string,
    input: { title?: string; bodyText?: string; bodyJson?: unknown; category?: Category },
  ): Promise<Note>;
  deleteNote(id: string): Promise<void>;
  /**
   * Notiz-Zähler pro Kategorie für die Filter-Chips (Spec: notes).
   * `query` ist der aktive Suchfilter (Titel UND Text), oder null.
   */
  categoryCounts(query: string | null): Promise<Partial<Record<Category, number>>>;
  /** Löscht sämtliche lokalen Daten (Notizen, Entwürfe, Lesestatus). */
  resetAll(): Promise<void>;
}

// --- Zustand ---------------------------------------------------------------

/**
 * Reaktiver UI-Grundzustand. Einzelne Eigenschaften werden mutiert
 * (Setter unten), das Objekt selbst wird nie neu zugewiesen — nur so darf
 * `$state` hier exportiert werden.
 */
export const ui = $state({
  activeArea: "notizen" as Area,
  selectedNoteId: null as string | null,
  activeCategory: null as Category | null,
  searchQuery: "",
  notesLoaded: false,
  /** Nur der kompakte Einzelpane-Zustand: Editor über Listenseite gelegt. */
  compactEditorOpen: false,
  /** Wahr, während ein neuer (noch nicht gespeicherter) Notizen-Entwurf offen ist. */
  isNewNote: false,
  /** Scrollposition der Notizliste; überlebt Pane-Remounts (Task 3.5). */
  listScrollTop: 0,
  /** Navigation, die auf Speichern/Verwerfen/Abbrechen wartet (Task 6.3). */
  pendingNav: null as PendingNav | null,
  /** Notiz-ID, deren Löschung gerade bestätigt werden soll (Task 6.2). */
  deleteConfirmId: null as string | null,
  /** Wahr, während ein Entwurf im Backend gespeichert wird (Indikator). */
  savingDraft: false,
});

export const notes = $state<NoteSummary[]>([]);
/** Entwürfe pro Notiz-ID; überleben Pane-Remounts (Task 3.5). */
export const drafts = $state<Record<string, NoteDraft>>({});
/** Zähler pro Kategorie (Filter-Chips); „Alle“ ist die Summe. */
export const categoryCounts = $state<Partial<Record<Category, number>>>({});

export let backend: Backend = memoryBackend();

export function setBackend(b: Backend): void {
  backend = b;
}

// --- Aktionen --------------------------------------------------------------

export function setActiveArea(a: Area): void {
  ui.activeArea = a;
}

export function setActiveCategory(c: Category | null): void {
  ui.activeCategory = c;
}

export function setSearchQuery(q: string): void {
  ui.searchQuery = q;
}

export function setSelectedNoteId(id: string | null): void {
  ui.selectedNoteId = id;
}

export function setIsNewNote(v: boolean): void {
  ui.isNewNote = v;
}

export async function refreshNotes(): Promise<void> {
  const query = ui.searchQuery.trim() || null;
  try {
    notes.splice(
      0,
      notes.length,
      ...(await backend.listNotes({
        category: ui.activeCategory,
        query,
      })),
    );
    ui.notesLoaded = true;
  } catch {
    // Backend fehlt (Browser ohne Tauri): Liste bleibt leer, UI meldet es.
    ui.notesLoaded = false;
  }
  // Zähler laufen parallel zur Liste mit demselben Suchfilter.
  try {
    const counts = await backend.categoryCounts(query);
    for (const key of Object.keys(categoryCounts)) {
      delete categoryCounts[key as Category];
    }
    Object.assign(categoryCounts, counts);
  } catch {
    // Zähler dürfen die Liste nie bremsen.
  }
}

export function selectNote(id: string | null): void {
  ui.selectedNoteId = id;
  ui.isNewNote = false;
  if (id !== null) ui.compactEditorOpen = true;
}

/** Neuen (leeren) Entwurf öffnen — in allen Layouts. */
export function startNewNote(): void {
  ui.selectedNoteId = null;
  ui.isNewNote = true;
  ui.compactEditorOpen = true;
}

export function closeCompactEditor(): void {
  ui.compactEditorOpen = false;
  ui.isNewNote = false;
}

// --- Entwürfe (Task 6.2/6.3) ------------------------------------------------

export function draftFor(id: string): NoteDraft {
  if (!drafts[id]) {
    drafts[id] = {
      title: "",
      bodyText: "",
      bodyJson: null,
      category: null,
      dirty: false,
      loaded: false,
    };
  }
  return drafts[id];
}

/** Entwurfsschlüssel der offenen Notiz: echte ID oder „neu“. */
export function currentDraftKey(): string | null {
  return ui.selectedNoteId ?? (ui.isNewNote ? "neu" : null);
}

/**
 * Vollständigen Inhalt einer Notiz in den Entwurf laden (beim Erstbetreten).
 * `loaded` verhindert Mehrfachabrufe; zwischenzeitlich_editierte Entwürfe
 * (dirty) werden nicht überschrieben.
 */
export async function loadNoteIntoDraft(id: string): Promise<void> {
  const draft = draftFor(id);
  if (draft.loaded || draft.dirty) return;
  const full = await backend.getNote(id);
  if (draft.dirty) return; // Race: Nutzer hat schon getippt.
  draft.title = full.title;
  draft.bodyText = full.bodyText;
  draft.category = full.category;
  draft.bodyJson = isRichDocJSON(full.bodyJson)
    ? full.bodyJson
    : docJSONFromText(full.bodyText);
  draft.loaded = true;
}

/** Verwirft alle Entwürfe (nach „Alle Daten löschen“). */
export function clearAllDrafts(): void {
  for (const key of Object.keys(drafts)) delete drafts[key];
}

/**
 * Speichert den Entwurf `key` (Bestandsnotiz oder Erstentwurf „neu“).
 * Wirft bei Backend-Fehlern; `dirty` bleibt dann true.
 */
export async function saveDraft(key: string): Promise<void> {
  const draft = drafts[key];
  if (!draft) return;
  ui.savingDraft = true;
  try {
    await saveDraftInner(key, draft);
  } finally {
    ui.savingDraft = false;
  }
}

async function saveDraftInner(key: string, draft: NoteDraft): Promise<void> {
  const bodyJson = draft.bodyJson ?? docJSONFromText(draft.bodyText);
  const bodyText = bodyTextFromDocJSON(bodyJson);
  // Nur der Platzhalter-Entwurf „neu" wird angelegt; echte IDs werden
  // immer aktualisiert — auch wenn die Notiz durch einen aktiven
  // Kategorie-/Suchfilter gerade nicht in der Liste steht.
  if (key === "neu") {
    // Erstentwurf anlegen und Entwurf auf die echte ID umziehen.
    const created = await backend.createNote({
      // Rust validiert leere Titel; der Editor zeigt „Ohne Titel“ als
      // Platzhalter, gespeichert wird ein ausfüllbarer Titel.
      title: draft.title.trim() || "Ohne Titel",
      category:
        draft.category ?? ui.activeCategory ?? settings.defaultCategory,
      bodyText,
      bodyJson,
    });
    const fresh = draftFor(created.id);
    fresh.title = created.title;
    fresh.bodyText = created.bodyText;
    fresh.category = created.category;
    fresh.bodyJson = isRichDocJSON(created.bodyJson)
      ? created.bodyJson
      : bodyJson;
    fresh.dirty = false;
    fresh.loaded = true;
    delete drafts["neu"];
    if (autosaveKey === "neu") autosaveKey = null;
    ui.selectedNoteId = created.id;
    ui.isNewNote = false;
  } else {
    const updated = await backend.updateNote(key, {
      title: draft.title.trim() || "Ohne Titel",
      bodyText,
      bodyJson,
    });
    draft.bodyText = updated.bodyText;
    draft.bodyJson = isRichDocJSON(updated.bodyJson)
      ? updated.bodyJson
      : bodyJson;
    draft.dirty = false;
  }
  await refreshNotes();
}

/**
 * Kategorie einer Notiz ändern (Spec: notes „Assign a category").
 * Beim Erstentwurf („neu") gilt die Wahl erst beim Anlegen; bei
 * Bestandsnotizen wird sofort gespeichert und die Liste (+Zähler)
 * aktualisiert.
 */
export async function setNoteCategory(
  key: string,
  category: Category,
): Promise<void> {
  const draft = draftFor(key);
  draft.category = category;
  if (key === "neu") return;
  await backend.updateNote(key, { category });
  const row = notes.find((n) => n.id === key);
  if (row) row.category = category;
  await refreshNotes();
}

// --- Autosave (Task 6.3) ----------------------------------------------------

const AUTOSAVE_DEBOUNCE_MS = 800;
let autosaveTimer: ReturnType<typeof setTimeout> | null = null;
let autosaveKey: string | null = null;

/**
 * Vom Editor bei jeder Änderung aufzurufen: markiert den Entwurf als
 * ungespeichert und plant bei aktivem Autosave das Debounce-Speichern.
 */
export function markDraftChanged(key: string): void {
  const draft = draftFor(key);
  draft.dirty = true;
  if (settings.autosave) scheduleAutosave(key);
}

function scheduleAutosave(key: string): void {
  if (autosaveTimer !== null) clearTimeout(autosaveTimer);
  autosaveKey = key;
  autosaveTimer = setTimeout(() => {
    autosaveTimer = null;
    const k = autosaveKey;
    autosaveKey = null;
    if (k && drafts[k]?.dirty && settings.autosave) {
      saveDraft(k).catch(() => {
        // Fehler bleiben im Entwurf (dirty); explizites Speichern kann es
        // erneut versuchen.
      });
    }
  }, AUTOSAVE_DEBOUNCE_MS);
}

/** Bricht ein geplantes (noch nicht fälliges) Autosave ab. */
export function cancelAutosave(): void {
  if (autosaveTimer !== null) {
    clearTimeout(autosaveTimer);
    autosaveTimer = null;
  }
  autosaveKey = null;
}

/**
 * Fälliges/geplantes Autosave sofort ausführen (z. B. vor der Navigation).
 * Wartet bis zum Abschluss, damit keine Änderung verloren geht.
 */
export async function flushAutosave(): Promise<void> {
  if (autosaveTimer === null) return;
  const k = autosaveKey;
  cancelAutosave();
  if (k && drafts[k]?.dirty) {
    await saveDraft(k).catch(() => {});
  }
}

// --- Navigations-Guard (Task 6.3) -------------------------------------------

/**
 * Darf sofort navigiert werden? Ohne offene Änderung immer; mit Änderung
 * nur bei aktivem Autosave (dann wird der Timer geflusst).
 */
function canLeaveNow(): boolean {
  const key = currentDraftKey();
  const draft = key ? drafts[key] : undefined;
  if (!draft || !draft.dirty) return true;
  if (settings.autosave) {
    void flushAutosave();
    return true;
  }
  return false;
}

/** Geschützte Variante von `selectNote` (Notizwechsel). */
export function requestSelectNote(id: string | null): void {
  if (canLeaveNow()) {
    selectNote(id);
    return;
  }
  ui.pendingNav = { area: "notizen", noteId: id, newNote: false, closeEditor: false };
}

/** Geschützte Variante von `startNewNote`. */
export function requestNewNote(): void {
  if (canLeaveNow()) {
    startNewNote();
    return;
  }
  ui.pendingNav = { area: "notizen", noteId: null, newNote: true, closeEditor: false };
}

/** Geschützte Variante von `setActiveArea` (Bereichswechsel). */
export function requestSetArea(a: Area): void {
  if (a === ui.activeArea) return;
  if (canLeaveNow()) {
    setActiveArea(a);
    return;
  }
  ui.pendingNav = {
    area: a,
    noteId: ui.selectedNoteId,
    newNote: ui.isNewNote,
    closeEditor: false,
  };
}

/** Geschützte Variante von `closeCompactEditor` (Zurück-Button). */
export function requestCloseCompactEditor(): void {
  if (canLeaveNow()) {
    closeCompactEditor();
    return;
  }
  ui.pendingNav = {
    area: ui.activeArea,
    noteId: ui.selectedNoteId,
    newNote: ui.isNewNote,
    closeEditor: true,
  };
}

/** Wendet die ausstehende Navigation an und räumt den Guard ab. */
function finishPendingNav(): void {
  const nav = ui.pendingNav;
  ui.pendingNav = null;
  if (!nav) return;
  ui.activeArea = nav.area;
  if (nav.closeEditor) {
    ui.compactEditorOpen = false;
    return;
  }
  if (nav.newNote) startNewNote();
  else selectNote(nav.noteId);
}

/** Guard abbrechen: Nutzer bleibt stehen, Entwurf bleibt ungespeichert. */
export function cancelPendingNav(): void {
  ui.pendingNav = null;
}

/**
 * Guard-Entscheidung „Speichern“: sichert den offenen Entwurf und
 * navigiert erst danach. Gibt false zurück, wenn das Speichern fehlschlug
 * (Dialog bleibt offen, Nutzer kann erneut versuchen oder verwerfen).
 */
export async function savePendingNav(): Promise<boolean> {
  const key = currentDraftKey();
  if (key && drafts[key]?.dirty) {
    try {
      await saveDraft(key);
    } catch {
      return false;
    }
  }
  finishPendingNav();
  return true;
}

/** Guard-Entscheidung „Verwerfen“: navigiert ohne zu speichern. */
export function discardPendingNav(): void {
  finishPendingNav();
}

// --- Löschen mit Bestätigung (Task 6.2) -------------------------------------

/** Öffnet das Lösch-Bestätigungs-Dialog für die Notiz `id`. */
export function requestDeleteNote(id: string): void {
  ui.deleteConfirmId = id;
}

export function cancelDeleteNote(): void {
  ui.deleteConfirmId = null;
}

/**
 * Löscht die bestätigte Notiz. Gibt false zurück, wenn das Backend
 * ablehnt (Dialog bleibt offen).
 */
export async function confirmDeleteNote(): Promise<boolean> {
  const id = ui.deleteConfirmId;
  if (!id) return true;
  try {
    await backend.deleteNote(id);
  } catch {
    return false;
  }
  ui.deleteConfirmId = null;
  delete drafts[id];
  if (autosaveKey === id) cancelAutosave();
  if (ui.selectedNoteId === id) {
    ui.selectedNoteId = null;
    ui.isNewNote = false;
    ui.compactEditorOpen = false;
  }
  await refreshNotes();
  return true;
}

/** Direkter Löschpfad ohne UI (Tests); nutzt denselben Backend-Pfad. */
export async function deleteSelectedNote(): Promise<void> {
  const id = ui.selectedNoteId;
  if (!id) return;
  await backend.deleteNote(id);
  delete drafts[id];
  selectNote(null);
  await refreshNotes();
}

// --- In-Memory-Backend (Tests und Browser ohne Tauri) ----------------------

function memoryBackend(): Backend {
  let seq = 0;
  const store = new Map<string, Note>();
  const now = () => new Date().toISOString();
  const fold = (s: string) =>
    s
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .replaceAll("ß", "ss")
      .replaceAll("ẞ", "ss")
      .toLowerCase();
  const matches = (n: Note, q: string) =>
    fold(n.title).includes(q) || fold(n.bodyText).includes(q);

  return {
    async listNotes({ category, query }) {
      let rows = [...store.values()];
      if (category) rows = rows.filter((n) => n.category === category);
      if (query) {
        const q = fold(query);
        rows = rows.filter((n) => matches(n, q));
      }
      rows.sort((a, b) => (a.updatedAt < b.updatedAt ? 1 : -1));
      return rows.map((n) => ({
        id: n.id,
        title: n.title,
        snippet: n.bodyText.slice(0, 96) + (n.bodyText.length > 96 ? "…" : ""),
        category: n.category,
        createdAt: n.createdAt,
        updatedAt: n.updatedAt,
        tags: n.tags,
      }));
    },
    async getNote(id) {
      const n = store.get(id);
      if (!n) throw new Error(`Eintrag nicht gefunden: ${id}`);
      return n;
    },
    async createNote({ title, category, bodyText, bodyJson, sourceKind }) {
      const id = `mem-${++seq}`;
      const json = bodyJson ?? docJSONFromText(bodyText);
      const n: Note = {
        id,
        title,
        bodyJson: json,
        bodyText: bodyText || bodyTextFromDocJSON(json),
        category,
        sourceKind: sourceKind ?? "manual",
        createdAt: now(),
        updatedAt: now(),
        tags: [],
      };
      store.set(id, n);
      return n;
    },
    async updateNote(id, { title, bodyText, bodyJson, category }) {
      const n = store.get(id);
      if (!n) throw new Error(`Eintrag nicht gefunden: ${id}`);
      if (title !== undefined) n.title = title;
      if (category !== undefined) n.category = category;
      if (bodyJson !== undefined) {
        n.bodyJson = bodyJson;
        n.bodyText = bodyText ?? bodyTextFromDocJSON(bodyJson);
      } else if (bodyText !== undefined) {
        n.bodyText = bodyText;
        n.bodyJson = docJSONFromText(bodyText);
      }
      n.updatedAt = now();
      return n;
    },
    async deleteNote(id) {
      if (!store.delete(id)) throw new Error(`Eintrag nicht gefunden: ${id}`);
    },
    async categoryCounts(query) {
      const counts: Partial<Record<Category, number>> = {};
      let rows = [...store.values()];
      if (query) {
        const q = fold(query);
        rows = rows.filter((n) => matches(n, q));
      }
      for (const n of rows) {
        counts[n.category] = (counts[n.category] ?? 0) + 1;
      }
      return counts;
    },
    async resetAll() {
      store.clear();
      seq = 0;
    },
  };
}