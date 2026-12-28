/**
 * Bereinigungsregeln der externen Suche (Task 9.2): der markierte Text
 * wird getrimmt und Zeilenumbrüche/Mehrfach-Leerzeichen auf einfache
 * Leerzeichen gefasst — TS-Spiegel von Rust `normalize_selection`.
 */
import { describe, expect, it } from "vitest";
import { cleanSelectionText } from "./externalSearch";

describe("cleanSelectionText", () => {
  it("schneidet führende und abschließende Leerzeichen ab", () => {
    expect(cleanSelectionText("  eine Hoffnung  ")).toBe("eine Hoffnung");
    expect(cleanSelectionText("\teine Hoffnung\n")).toBe("eine Hoffnung");
  });

  it("fasst Zeilenumbrüche und Mehrfach-Leerzeichen zusammen", () => {
    expect(cleanSelectionText("Zeile eins\nZeile  zwei\r\nZeile drei")).toBe(
      "Zeile eins Zeile zwei Zeile drei",
    );
    expect(cleanSelectionText("a \t\t b \n\n c")).toBe("a b c");
  });

  it("lässt einfachen Text unverändert", () => {
    expect(cleanSelectionText("Größe ß ä ö ü")).toBe("Größe ß ä ö ü");
  });

  it("liefert bei leerer Auswahl einen leeren String", () => {
    expect(cleanSelectionText("")).toBe("");
    expect(cleanSelectionText("   \n\t ")).toBe("");
  });
});