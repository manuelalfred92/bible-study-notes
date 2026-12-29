/**
 * Hinweise bei leerem Import (Issue #22): jw.org-Links und Download-Hinweis
 * für NWT und Arbeitsheft, Öffnen über den Systembrowser.
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import ImportHint from "./ImportHint.svelte";
import {
  NWT_DOWNLOAD_URL,
  WORKBOOK_DOWNLOAD_URL,
} from "../lib/importLinks";

const mocks = vi.hoisted(() => ({ openUrl: vi.fn(async () => {}) }));

vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: mocks.openUrl,
}));

afterEach(() => {
  cleanup();
  mocks.openUrl.mockReset();
});

describe("ImportHint (#22)", () => {
  it("zeigt den NWT-Link und öffnet ihn im Systembrowser", async () => {
    render(ImportHint, { props: { kind: "bible" } });
    const link = screen.getByTestId("import-link-bible");
    expect(link.textContent).toContain("NWT-EPUB herunterladen und importieren");
    await fireEvent.click(link);
    expect(mocks.openUrl).toHaveBeenCalledWith(NWT_DOWNLOAD_URL);
  });

  it("zeigt den Arbeitsheft-Link und öffnet ihn im Systembrowser", async () => {
    render(ImportHint, { props: { kind: "workbook" } });
    const link = screen.getByTestId("import-link-workbook");
    expect(link.textContent).toContain(
      "Arbeitsheft-EPUB herunterladen und importieren",
    );
    await fireEvent.click(link);
    expect(mocks.openUrl).toHaveBeenCalledWith(WORKBOOK_DOWNLOAD_URL);
  });
});
