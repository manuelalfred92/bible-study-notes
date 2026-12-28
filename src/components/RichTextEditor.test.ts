/**
 * RichTextEditor (Tasks 7.6/7.10): Inline-Markierung erkannter
 * Bibelstellen (an/aus, Ganz-Wörter-Regel), Klick-Aktivierung und der
 * Tippvorschlag-Chip („Meintest du …?“ — Übernehmen ersetzt bewusst nur
 * die Referenz-Spanne, Ignorieren lässt den Text unverändert).
 *
 * Der Vorschlag-Check ist debounced; ein Settings-Toggle stößt ihn nach
 * dem Mount garantiert neu an (der Editor-View ist dann gesetzt).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import RichTextEditor from "./RichTextEditor.svelte";
import { resetSettings, setSetting } from "../lib/settings.svelte";
import type { DocJSON } from "../lib/richtext";

function docWithText(text: string): DocJSON {
  return {
    type: "doc",
    content: [{ type: "paragraph", content: [{ type: "text", text }] }],
  };
}

function refSpans(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>(".bible-ref"));
}

/** Wartet, bis der Editor gemountet ist (Werkzeugleiste = sicherster Marker). */
async function waitMounted(): Promise<void> {
  await vi.waitFor(() => expect(screen.getByTestId("editor-toolbar")).toBeTruthy());
}

/** Stößt den debounced Vorschlag-Check nach dem Mount neu an. */
function retriggerSuggestionCheck(): void {
  setSetting("typoSuggestions", false);
  setSetting("typoSuggestions", true);
}

beforeEach(() => {
  resetSettings();
});

afterEach(() => {
  cleanup();
});

describe("Werkzeugleiste: Einfügen-Icon (Task 4.3)", () => {
  it("zeigt ein Plus-Icon mit deutschem Label „Bibelstelle einfügen“", async () => {
    render(RichTextEditor, { props: { value: docWithText("Text") } });
    await waitMounted();
    const btn = screen.getByTestId("insert-bible-quote");
    expect(btn.getAttribute("aria-label")).toBe("Bibelstelle einfügen");
    expect(btn.getAttribute("title")).toBe("Bibelstelle einfügen");
    // Plus-Glyphe: zwei orthogonale Linien (kein Buch-Symbol mehr).
    const paths = Array.from(btn.querySelectorAll("svg path")).map((p) =>
      p.getAttribute("d"),
    );
    expect(paths).toContain("M12 5v14M5 12h14");
    expect(btn.textContent).toContain("Bibelstelle einfügen");
  });
});

describe("Inline-Markierung erkannter Bibelstellen (7.6)", () => {
  it("markiert Referenzen und trägt Buch-/Positions-Attribute", async () => {
    render(RichTextEditor, {
      props: { value: docWithText("Vergleiche Psalm 37:10–12 mit Johannes 3,16.") },
    });
    await vi.waitFor(() => expect(refSpans().length).toBe(2));
    const texts = refSpans().map((el) => el.textContent);
    expect(texts).toContain("Psalm 37:10–12");
    expect(texts).toContain("Johannes 3,16");
    const books = refSpans().map((el) => el.getAttribute("data-ref-book"));
    expect(books).toContain("19"); // Psalm
    expect(books).toContain("43"); // Johannes
  });

  it("„Bibelstellen im Text markieren“ aus blendet aus, an blendet ein", async () => {
    render(RichTextEditor, { props: { value: docWithText("Siehe Psalm 23.") } });
    await vi.waitFor(() => expect(refSpans().length).toBe(1));
    setSetting("highlightReferences", false);
    await vi.waitFor(() => expect(refSpans().length).toBe(0));
    setSetting("highlightReferences", true);
    await vi.waitFor(() => expect(refSpans().length).toBe(1));
  });

  it("Ganz-Wörter-Regel: mitten im Wort beginnt keine Markierung", async () => {
    render(RichTextEditor, { props: { value: docWithText("GrenzfallPsalm 37,10") } });
    await waitMounted();
    // Ein Makrotask reicht, damit der Mount-Deko-Lauf abgeschlossen ist.
    await new Promise((r) => setTimeout(r, 50));
    expect(refSpans().length).toBe(0);
  });

  it("Klick auf eine Markierung meldet das Buch und aktiviert sie", async () => {
    const onActivate = vi.fn();
    render(RichTextEditor, {
      props: {
        value: docWithText("Vergleiche Psalm 37:10 mit Johannes 3,16."),
        onReferenceActivate: onActivate,
      },
    });
    await vi.waitFor(() => expect(refSpans().length).toBe(2));
    const psalm = refSpans().find((el) => el.textContent === "Psalm 37:10");
    expect(psalm).toBeTruthy();
    await fireEvent.click(psalm as HTMLElement);
    expect(onActivate).toHaveBeenCalledTimes(1);
    const arg = onActivate.mock.calls[0][0] as { book: number; from: number; to: number };
    expect(arg.book).toBe(19);
    expect(arg.from).toBe(arg.to); // Editor meldet die Startposition.
    await vi.waitFor(() =>
      expect((psalm as HTMLElement).className).toContain("bible-ref-active"),
    );
  });

  it("externe Dokumentänderung baut die Markierungen neu auf (keine veralteten Spans)", async () => {
    const { rerender } = render(RichTextEditor, {
      props: { value: docWithText("Siehe Psalm 23.") },
    });
    await vi.waitFor(() => expect(refSpans().length).toBe(1));
    expect(refSpans()[0].textContent).toBe("Psalm 23");
    // Neuer Inhalt: alte Deko muss verschwinden, neue erscheinen.
    await rerender({ value: docWithText("Siehe Römer 8.") });
    await vi.waitFor(() => expect(refSpans().length).toBe(1));
    expect(refSpans()[0].textContent).toBe("Römer 8");
    expect(refSpans()[0].getAttribute("data-ref-book")).toBe("45");
  });

  it("Klick ohne Markierung meldet nichts", async () => {
    const onActivate = vi.fn();
    const { container } = render(RichTextEditor, {
      props: { value: docWithText("Nur Text."), onReferenceActivate: onActivate },
    });
    await waitMounted();
    const mount = container.querySelector(".editor-mount") as HTMLElement;
    await fireEvent.click(mount);
    expect(onActivate).not.toHaveBeenCalled();
  });
});

describe("Tippvorschlag-Chip (7.10)", () => {
  it("„Johaness 3,16“ ergibt „Meintest du Johannes 3:16?“", async () => {
    render(RichTextEditor, { props: { value: docWithText("Johaness 3,16") } });
    await waitMounted();
    retriggerSuggestionCheck();
    await screen.findByTestId("ref-suggestion");
    expect(screen.getByText("Meintest du Johannes 3:16?")).toBeTruthy();
  });

  it("Übernehmen ersetzt nur die Referenz-Spanne (Kurz-Form „Joh 3:16“)", async () => {
    const onChange = vi.fn();
    render(RichTextEditor, {
      props: { value: docWithText("Johaness 3,16"), onChange },
    });
    await waitMounted();
    retriggerSuggestionCheck();
    await screen.findByTestId("ref-suggestion");
    await fireEvent.click(screen.getByTestId("suggestion-apply"));
    await vi.waitFor(() => {
      const calls = onChange.mock.calls;
      expect(calls.length).toBeGreaterThan(0);
      const json = JSON.stringify(calls.at(-1)?.[0]);
      expect(json).toContain("Joh 3:16");
      expect(json).not.toContain("Johaness");
    });
    // Nach Übernehmen bleibt kein Vorschlag übrig.
    expect(screen.queryByTestId("ref-suggestion")).toBeNull();
  });

  it("Ignorieren lässt den Text unverändert und blendet den Chip aus", async () => {
    const onChange = vi.fn();
    render(RichTextEditor, {
      props: { value: docWithText("Johaness 3,16"), onChange },
    });
    await waitMounted();
    retriggerSuggestionCheck();
    await screen.findByTestId("ref-suggestion");
    await fireEvent.click(screen.getByTestId("suggestion-ignore"));
    expect(screen.queryByTestId("ref-suggestion")).toBeNull();
    expect(onChange).not.toHaveBeenCalled();
  });

  it("mit „Tippfehler-Vorschläge“ aus erscheint kein Chip", async () => {
    render(RichTextEditor, { props: { value: docWithText("Johaness 3,16") } });
    await waitMounted();
    retriggerSuggestionCheck();
    setSetting("typoSuggestions", false); // am Ende muss AUS stehen.
    await new Promise((r) => setTimeout(r, 400)); // Debounce abwarten.
    expect(screen.queryByTestId("ref-suggestion")).toBeNull();
  });
});

describe("Cursor bleibt beim Speichern-Rückspiegel stehen (Regression)", () => {
  /**
   * Der Debounced-Autosave spiegelt den gerade getippten Text vom Backend
   * zurück — inhaltlich identisch, aber mit anderer JSON-Schlüsselreihenfolge.
   * Frühere Fassungen haben den Editor-Zustand dadurch neu aufgebaut und den
   * Cursor mitten im Tippen an den Dokumentanfang gesprungen. `applyValue`
   * vergleicht deshalb inhaltlich (kanonische Editor-Form), nicht die rohe
   * JSON-Reihenfolge, und baut den Zustand bei Gleichheit NICHT neu auf.
   */
  it("selbst gleicher Inhalt mit anderer Schlüsselreihenfolge setzt den Cursor nicht zurück", async () => {
    const { rerender } = render(RichTextEditor, {
      props: { value: docWithText("Hallo Welt") },
    });
    await waitMounted();
    const editor = screen.getByTestId("rich-editor");
    // Editor fokussieren und Cursor ans Textende legen (wie beim Tippen).
    editor.focus();
    const textNode = editor.querySelector("p")?.firstChild;
    expect(textNode, "Absetz mit Textknoten").toBeTruthy();
    const range = document.createRange();
    range.setStart(textNode!, "Hallo Welt".length);
    range.setEnd(textNode!, "Hallo Welt".length);
    const sel = window.getSelection();
    sel?.removeAllRanges();
    sel?.addRange(range);
    // An ProseMirror melden, damit die Auswahl in den Zustand wandert.
    document.dispatchEvent(new Event("selectionchange"));
    await new Promise((r) => setTimeout(r, 60));

    // Rückspiegelung: gleicher Inhalt, andere Schlüsselreihenfolge.
    const reordered: DocJSON = {
      content: [{ content: [{ text: "Hallo Welt", type: "text" }], type: "paragraph" }],
      type: "doc",
    };
    await rerender({ value: reordered });
    await new Promise((r) => setTimeout(r, 60));

    // Cursor steht weiter am Textende, nicht am Dokumentanfang.
    const after = window.getSelection();
    expect(after?.anchorNode).toBe(textNode);
    expect(after?.anchorOffset).toBe("Hallo Welt".length);
  });
});