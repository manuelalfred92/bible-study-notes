/**
 * Mobile Tastatur (#21): Blur des aktiven Eingabefelds und native Brücke
 * nur auf Mobile, auf Desktop kein Eingriff.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  platform: vi.fn(() => "desktop" as "desktop" | "android"),
  hideMobileKeyboard: vi.fn(async () => {}),
}));

vi.mock("./platform.svelte", () => ({
  platform: mocks.platform,
}));
vi.mock("./api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("./api")>();
  return {
    ...actual,
    hideMobileKeyboard: mocks.hideMobileKeyboard,
  };
});

import { blurActiveInput, dismissMobileKeyboard } from "./mobileKeyboard";

beforeEach(() => {
  mocks.platform.mockReturnValue("desktop");
  mocks.hideMobileKeyboard.mockReset();
  mocks.hideMobileKeyboard.mockResolvedValue(undefined);
  document.body.innerHTML = "";
});

describe("mobileKeyboard (#21)", () => {
  it("blurrt ein fokussiertes Eingabefeld", () => {
    const input = document.createElement("textarea");
    document.body.append(input);
    input.focus();
    expect(document.activeElement).toBe(input);
    blurActiveInput();
    expect(document.activeElement).not.toBe(input);
  });

  it("auf Desktop bleibt Tastatur und Editor-Fokus unangetastet", () => {
    const input = document.createElement("textarea");
    document.body.append(input);
    input.focus();
    dismissMobileKeyboard();
    expect(document.activeElement).toBe(input);
    expect(mocks.hideMobileKeyboard).not.toHaveBeenCalled();
  });

  it("auf Mobile blurrt es und ruft die native Brücke auf", () => {
    mocks.platform.mockReturnValue("android");
    const input = document.createElement("input");
    document.body.append(input);
    input.focus();
    dismissMobileKeyboard();
    expect(document.activeElement).not.toBe(input);
    expect(mocks.hideMobileKeyboard).toHaveBeenCalledTimes(1);
  });
});
