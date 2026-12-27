/**
 * Geteilter App-Zustand (Svelte-5-Runes-Modul).
 *
 * Bewusst modul-global: Notizen-Auswahl, Entwurf, aktive Kategorie und
 * aktiver Bereich überleben Pane-Remounts beim Layoutwechsel (Task 3.5).
 * Die Datenquellen sind austauschbar: `backend` ruft im Betrieb Tauri-IPC,
 * Tests injizieren einen In-Memory-Stub.
 *
 * Runes-Regeln: Exportierter `$state`-Wert darf nie neu zugewiesen werden
 * (Compiler: state_invalid_export). Die sieben UI-Skalare liegen deshalb in
 * einem `$state`-Objekt, dessen Eigenschaften mutiert werden; `notes` und
 * `drafts` werden per splice/delete verändert, nie neu gebunden. `backend`
 * ist kein reaktiver Zustand und bleibt ein normales `export let`.
 */
import type { Category, Note, NoteSummary } from "./api";

// Für Komponenten: Category aus dem zentralen State-Modul beziehen.
export type { Category };

export type Area = "notizen" | "bibel" | "import" | "einstellungen";

export interface NoteDraft {
  title: string;
  bodyText: string;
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
  }): Promise<Note>;
  updateNote(id: string, input: { title?: string; bodyText?: string }): Promise<Note>;
  deleteNote(id: string): Promise<void>;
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
});

export const notes = $state<NoteSummary[]>([]);
/** Entwürfe pro Notiz-ID; überleben Pane-Remounts (Task 3.5). */
export const drafts = $state<Record<string, NoteDraft>>({});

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
  try {
    notes.splice(
      0,
      notes.length,
      ...(await backend.listNotes({
        category: ui.activeCategory,
        query: ui.searchQuery.trim() || null,
      })),
    );
    ui.notesLoaded = true;
  } catch {
    // Backend fehlt (Browser ohne Tauri): Liste bleibt leer, UI meldet es.
    ui.notesLoaded = false;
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

export function draftFor(id: string): NoteDraft {
  if (!drafts[id]) drafts[id] = { title: "", bodyText: "" };
  return drafts[id];
}

/** Verwirft alle Entwürfe (nach „Alle Daten löschen“). */
export function clearAllDrafts(): void {
  for (const key of Object.keys(drafts)) delete drafts[key];
}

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

  return {
    async listNotes({ category, query }) {
      let rows = [...store.values()];
      if (category) rows = rows.filter((n) => n.category === category);
      if (query) {
        const q = fold(query);
        rows = rows.filter((n) => fold(n.bodyText).includes(q));
      }
      rows.sort((a, b) => (a.updatedAt < b.updatedAt ? 1 : -1));
      return rows.map((n) => ({
        id: n.id,
        title: n.title,
        snippet: n.bodyText.slice(0, 96) + (n.bodyText.length > 96 ? "…" : ""),
        category: n.category,
        createdAt: n.createdAt,
        updatedAt: n.updatedAt,
      }));
    },
    async getNote(id) {
      const n = store.get(id);
      if (!n) throw new Error(`Eintrag nicht gefunden: ${id}`);
      return n;
    },
    async createNote({ title, category, bodyText }) {
      const id = `mem-${++seq}`;
      const n: Note = {
        id,
        title,
        bodyJson: { type: "doc", content: [] },
        bodyText,
        category,
        sourceKind: "manual",
        createdAt: now(),
        updatedAt: now(),
      };
      store.set(id, n);
      return n;
    },
    async updateNote(id, { title, bodyText }) {
      const n = store.get(id);
      if (!n) throw new Error(`Eintrag nicht gefunden: ${id}`);
      if (title !== undefined) n.title = title;
      if (bodyText !== undefined) n.bodyText = bodyText;
      n.updatedAt = now();
      return n;
    },
    async deleteNote(id) {
      if (!store.delete(id)) throw new Error(`Eintrag nicht gefunden: ${id}`);
    },
    async resetAll() {
      store.clear();
      seq = 0;
    },
  };
}