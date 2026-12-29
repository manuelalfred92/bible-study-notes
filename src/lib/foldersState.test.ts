/**
 * Ordner-State (add-note-folders Task 3.1): Der Baum wird beim Laden geholt
 * und nach jeder Mutation neu geladen; Verschieben/Kopieren laufen über die
 * neuen IPC-Befehle; der Ordner-Filter wandert als `folder` in die Listen-
 * Anfrage. Getestet wird der echte `tauriBackend`-Adapter gegen einen
 * gemockten `invoke` — so werden Wrapper und State zusammen geprüft.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: mocks.invoke,
  isTauri: async () => true,
}));

import {
  copyNoteToFolder,
  createFolder,
  deleteFolder,
  foldersState,
  moveNoteToFolder,
  refreshFolders,
  renameFolder,
  setActiveFolder,
  setBackend,
  ui,
} from "./state.svelte";
import { tauriBackend } from "./api";

/** Baum-Fixtur: „Studium“ (Wurzel) mit Unterordner „Briefe“. */
const TREE = [
  {
    id: "f1",
    name: "Studium",
    parentId: null,
    depth: 0,
    noteCount: 2,
    totalCount: 3,
  },
  {
    id: "f2",
    name: "Briefe",
    parentId: "f1",
    depth: 1,
    noteCount: 1,
    totalCount: 1,
  },
];

/** Standard-Antwort von `folders_list`: Baum + Wurzel-Zähler. */
const TREE_RESPONSE = { nodes: TREE, rootCount: 5 };

/** Beantwortet jeden bekannten Befehl; unbekannte Befehle werfen laut. */
function respond(
  handlers: Record<string, (args: Record<string, unknown>) => unknown>,
): void {
  mocks.invoke.mockImplementation(
    async (cmd: string, args?: Record<string, unknown>) => {
      const handler = handlers[cmd];
      if (!handler) throw new Error(`Unerwarteter Befehl: ${cmd}`);
      return handler(args ?? {});
    },
  );
}

/** Standard-Antworten: leerer Baum, leere Liste, neutrale Mutationen. */
function defaultHandlers(
  overrides: Record<string, (args: Record<string, unknown>) => unknown> = {},
): void {
  respond({
    folders_list: () => ({
      nodes: TREE.map((f) => ({ ...f })),
      rootCount: TREE_RESPONSE.rootCount,
    }),
    notes_list: () => [],
    notes_tag_counts: () => ({}),
    folder_create: (args) => ({
      id: "f-neu",
      name: args.name,
      parentId: args.parentId ?? null,
    }),
    folder_rename: (args) => ({ id: args.id, name: args.name, parentId: null }),
    folder_delete: () => ({
      movedNotes: 2,
      subfolderNotes: 1,
      liftedFolders: 1,
    }),
    notes_set_folder: (args) => ({ id: args.noteId, folderId: args.folderId }),
    notes_duplicate: (args) => ({
      id: "n-kopie",
      title: "Kopie",
      folderId: args.folderId,
    }),
    ...overrides,
  });
}

beforeEach(() => {
  mocks.invoke.mockReset();
  setBackend(tauriBackend);
  // Modul-State der Tests zurücksetzen (State ist modul-global).
  foldersState.list.splice(0, foldersState.list.length);
  foldersState.rootCount = 0;
  ui.activeFolderId = null;
  ui.searchQuery = "";
  ui.activeTagId = null;
  ui.notesLoaded = false;
});

describe("refreshFolders", () => {
  it("lädt den Baum aus dem Backend", async () => {
    defaultHandlers();
    await refreshFolders();
    expect(foldersState.list).toEqual(TREE);
    expect(foldersState.rootCount).toBe(TREE_RESPONSE.rootCount);
    expect(mocks.invoke).toHaveBeenCalledWith("folders_list");
  });

  it("lässt einen nicht mehr vorhandenen aktiven Filter auf die Wurzel fallen", async () => {
    ui.activeFolderId = "f-geloescht";
    defaultHandlers({ folders_list: () => ({ nodes: [], rootCount: 0 }) });
    await refreshFolders();
    expect(ui.activeFolderId).toBeNull();
  });

  it("behält einen aktiven Filter, wenn der Ordner noch existiert", async () => {
    ui.activeFolderId = "f1";
    defaultHandlers();
    await refreshFolders();
    expect(ui.activeFolderId).toBe("f1");
  });
});

describe("Ordner-Mutationen laden den Baum neu", () => {
  it("createFolder ruft folder_create und lädt danach den Baum", async () => {
    const calls: string[] = [];
    defaultHandlers({
      folders_list: () => {
        calls.push("folders_list");
        return { nodes: [], rootCount: 0 };
      },
      folder_create: (args) => {
        calls.push("folder_create");
        return { id: "f-neu", name: args.name, parentId: args.parentId ?? null };
      },
    });
    const folder = await createFolder("Seminar", null);
    expect(folder.name).toBe("Seminar");
    expect(calls).toEqual(["folder_create", "folders_list"]);
    expect(mocks.invoke).toHaveBeenCalledWith("folder_create", {
      name: "Seminar",
      parentId: null,
    });
  });

  it("renameFolder ruft folder_rename mit ID und Name", async () => {
    defaultHandlers();
    await renameFolder("f1", "Neu");
    expect(mocks.invoke).toHaveBeenCalledWith("folder_rename", {
      id: "f1",
      name: "Neu",
    });
  });

  it("deleteFolder ruft folder_delete und lädt Liste + Baum neu", async () => {
    const calls: string[] = [];
    defaultHandlers({
      folder_delete: () => {
        calls.push("folder_delete");
        return { movedNotes: 2, subfolderNotes: 1, liftedFolders: 1 };
      },
      folders_list: () => {
        calls.push("folders_list");
        return { nodes: [], rootCount: 0 };
      },
      notes_list: () => {
        calls.push("notes_list");
        return [];
      },
    });
    const result = await deleteFolder("f1");
    expect(result).toEqual({
      movedNotes: 2,
      subfolderNotes: 1,
      liftedFolders: 1,
    });
    expect(mocks.invoke).toHaveBeenCalledWith("folder_delete", { id: "f1" });
    expect(calls).toEqual(["folder_delete", "folders_list", "notes_list"]);
  });
});

describe("Verschieben und Kopieren", () => {
  it("moveNoteToFolder ruft notes_set_folder und lädt Liste + Baum", async () => {
    const calls: string[] = [];
    defaultHandlers({
      notes_set_folder: (args) => {
        calls.push("notes_set_folder");
        return { id: args.noteId, folderId: args.folderId };
      },
      folders_list: () => {
        calls.push("folders_list");
        return { nodes: TREE, rootCount: TREE_RESPONSE.rootCount };
      },
      notes_list: () => {
        calls.push("notes_list");
        return [];
      },
    });
    await moveNoteToFolder("n1", "f2");
    expect(mocks.invoke).toHaveBeenCalledWith("notes_set_folder", {
      noteId: "n1",
      folderId: "f2",
    });
    expect(calls).toEqual(["notes_set_folder", "folders_list", "notes_list"]);
  });

  it("copyNoteToFolder ruft notes_duplicate mit Zielordner", async () => {
    defaultHandlers();
    const copy = await copyNoteToFolder("n1", null);
    expect(mocks.invoke).toHaveBeenCalledWith("notes_duplicate", {
      noteId: "n1",
      folderId: null,
    });
    expect(copy.id).toBe("n-kopie");
  });
});

describe("Ordner-Filter", () => {
  it("setActiveFolder setzt den Filter und fragt die Liste mit folder ab", async () => {
    const listArgs: Array<Record<string, unknown>> = [];
    defaultHandlers({
      notes_list: (args) => {
        listArgs.push(args);
        return [];
      },
    });
    await setActiveFolder("f1");
    expect(ui.activeFolderId).toBe("f1");
    expect(listArgs.at(-1)).toMatchObject({ folder: "f1" });
  });

  it("refreshNotes übergibt den aktiven Ordner-Filter", async () => {
    ui.activeFolderId = "f2";
    const listArgs: Array<Record<string, unknown>> = [];
    defaultHandlers({
      notes_list: (args) => {
        listArgs.push(args);
        return [];
      },
    });
    const { refreshNotes } = await import("./state.svelte");
    await refreshNotes();
    expect(listArgs.at(-1)).toMatchObject({ folder: "f2" });
  });
});