import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  initPanes,
  listWidthPx,
  resetPanes,
  setListWidth,
  unloadPanes,
  LIST_WIDTH_DEFAULT,
  LIST_WIDTH_MAX,
  LIST_WIDTH_MIN,
} from "./panes.svelte";

const STORAGE_KEY = "bnotes.panes.listWidth.v1";

describe("panes.svelte.ts (Task 8.1, Issue #10)", () => {
  beforeEach(() => {
    localStorage.clear();
    resetPanes();
  });

  afterEach(() => {
    localStorage.clear();
    resetPanes();
  });

  it("startet mit der Default-Breite", () => {
    expect(listWidthPx()).toBe(LIST_WIDTH_DEFAULT);
  });

  it("klemt die Breite auf Min/Max und rundet", () => {
    setListWidth(100);
    expect(listWidthPx()).toBe(LIST_WIDTH_MIN);
    setListWidth(9999);
    expect(listWidthPx()).toBe(LIST_WIDTH_MAX);
    setListWidth(332.6);
    expect(listWidthPx()).toBe(333);
  });

  it("persistiert die Breite und liest sie beim Initialisieren wieder", () => {
    setListWidth(420);
    expect(localStorage.getItem(STORAGE_KEY)).toBe("420");
    // „Neustart“: In-Memory verwerfen, Storage bleibt, neu laden.
    unloadPanes();
    initPanes();
    expect(listWidthPx()).toBe(420);
  });

  it("ignoriert beschädigten oder fremden Storage-Wert", () => {
    localStorage.setItem(STORAGE_KEY, "kaputt");
    initPanes();
    expect(listWidthPx()).toBe(LIST_WIDTH_DEFAULT);
    localStorage.setItem(STORAGE_KEY, "99999");
    unloadPanes();
    initPanes();
    // Begrenzt statt übernommen.
    expect(listWidthPx()).toBe(LIST_WIDTH_MAX);
  });

  it("resetPanes stellt den Default wieder her und leert den Storage", () => {
    setListWidth(500);
    resetPanes();
    expect(listWidthPx()).toBe(LIST_WIDTH_DEFAULT);
    expect(localStorage.getItem(STORAGE_KEY)).toBeNull();
  });
});