import { invoke } from "@tauri-apps/api/core";
import type { Backend } from "./state.svelte";

/**
 * Dünne, typisierte Wrapper um die Tauri-IPC-Befehle.
 * Rust validiert alle Eingaben; diese Typen spiegeln die IPC-JSON-Form
 * (Feldnamen in camelCase, wie von serde serialisiert).
 */

export type Category = "Allgemein" | "Arbeitsheft" | "Kongress";
export type SourceKind = "manual" | "paste" | "workbook";

export interface NoteSummary {
  id: string;
  title: string;
  snippet: string;
  category: Category;
  createdAt: string;
  updatedAt: string;
}

export interface Note {
  id: string;
  title: string;
  bodyJson: unknown;
  bodyText: string;
  category: Category;
  sourceKind: string;
  createdAt: string;
  updatedAt: string;
}

export interface NoteCreateInput {
  title: string;
  bodyJson: unknown;
  category: Category;
  sourceKind?: SourceKind;
}

export interface NoteUpdateInput {
  title?: string;
  bodyJson?: unknown;
  category?: Category;
}

export interface Settings {
  themeMode: "system" | "light" | "dark";
  colorScheme:
    | "klassisch_gruen"
    | "klassisch_blau"
    | "klassisch_rot"
    | "klassisch_gold"
    | "klassisch_violett"
    | "klassisch_anthrazit"
    | "custom";
  customAccent: string | null;
  fontSize: number;
  fontFamily: "system" | "sans" | "serif";
  lineSpacing: "eng" | "normal" | "weit";
  readerOpenIn: "auto" | "sidebar" | "popup";
  readerSidebarSide: "left" | "right";
  readerSidebarWidth: number;
  highlightReferences: boolean;
  directOnUniqueMatch: boolean;
  insertDefault: "reference" | "reference_quote" | "ask";
  quoteStyle: "block" | "italic" | "paragraph";
  referenceFormat: "kurz" | "lang";
  typoSuggestions: boolean;
  suggestionTriggerLength: number;
  wholeWordsOnly: boolean;
  selectionToolbar: boolean;
  externalSearchEnabled: boolean;
  externalSearchDirectOpen: boolean;
  autosave: boolean;
  defaultCategory: Category;
  importPreview: boolean;
  autoUpdateCheck: boolean;
}

export function settingsGet(): Promise<Settings> {
  return invoke("settings_get");
}

export function settingsSet(
  key: string,
  value: string | boolean | number | null,
): Promise<Settings> {
  return invoke("settings_set", { key, value });
}

export function notesList(params: {
  category?: Category | null;
  query?: string | null;
}): Promise<NoteSummary[]> {
  return invoke("notes_list", {
    category: params.category ?? null,
    query: params.query ?? null,
  });
}

export function notesGet(id: string): Promise<Note> {
  return invoke("notes_get", { id });
}

export function notesCreate(input: NoteCreateInput): Promise<Note> {
  return invoke("notes_create", { input });
}

export function notesUpdate(id: string, input: NoteUpdateInput): Promise<Note> {
  return invoke("notes_update", { id, input });
}

export function notesDelete(id: string): Promise<void> {
  return invoke("notes_delete", { id });
}

/** Notiz-Zähler pro Kategorie für die Filter-Chips (Task 6.2). */
export function notesCategoryCounts(
  query: string | null,
): Promise<Partial<Record<Category, number>>> {
  return invoke("notes_category_counts", { query });
}

export function dataResetAll(): Promise<void> {
  return invoke("data_reset_all");
}

/** Lokaler Speicherstand (Task 5.5): Notizen, Bibel-Datenbank, Import-Daten. */
export interface AppStatusInfo {
  noteCount: number;
  hasBible: boolean;
  bibleImportedAt: string | null;
  lastWorkbookImportAt: string | null;
  appVersion: string;
}

export function appStatus(): Promise<AppStatusInfo> {
  return invoke("app_status");
}

/**
 * Backend-Adapter für den geteilten App-State (state.svelte.ts).
 * Nutzt die echten Tauri-Befehle; im Browser ohne Tauri wirft der
 * Aufrufer und fällt auf das In-Memory-Backend zurück.
 */
export const tauriBackend: Backend = {
  async listNotes({ category, query }) {
    return notesList({ category, query });
  },
  async getNote(id) {
    return notesGet(id);
  },
  async createNote({ title, category, bodyText, bodyJson }) {
    // Rich-Text-Editor (Task 6) liefert bodyJson direkt; der Klartext-
    // Fallback (Import/Paste) wird in eine Doc-Hülle gewickelt.
    return notesCreate({ title, bodyJson: bodyJson ?? docShell(bodyText), category });
  },
  async updateNote(id, input) {
    const bodyJson =
      input.bodyJson ??
      (input.bodyText === undefined ? undefined : docShell(input.bodyText));
    return notesUpdate(id, {
      title: input.title,
      bodyJson,
      category: input.category,
    });
  },
  async deleteNote(id) {
    return notesDelete(id);
  },
  async categoryCounts(query) {
    return notesCategoryCounts(query);
  },
  async resetAll() {
    return dataResetAll();
  },
};

/** Klartext → minimale ProseMirror-Doc-JSON (Ein-Paragraph-Hülle). */
function docShell(bodyText: string): unknown {
  return {
    type: "doc",
    content: bodyText
      ? [{ type: "paragraph", content: [{ type: "text", text: bodyText }] }]
      : [],
  };
}
