/**
 * Plattform-Kennungs-Modul (add-android-build Task 2.3): liest `platform_kind`
 * aus dem Rust-Kern, bleibt bei Fehlern und unbekannten Werten bei „desktop".
 *
 * Mockt `./api` wie tauriBootstrap.test.ts (deterministisch, kein IPC).
 */
import { beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  platformKind: vi.fn(),
}));

vi.mock("./api", () => ({
  platformKind: mocks.platformKind,
}));

import { initPlatform, platform } from "./platform.svelte";

beforeEach(() => {
  mocks.platformKind.mockReset();
});

describe("platform.svelte", () => {
  it("ist ohne Aufruf „desktop“ (Browser-Standard)", () => {
    expect(platform()).toBe("desktop");
  });

  it("übernimmt „android“ aus dem Rust-Kern", async () => {
    mocks.platformKind.mockResolvedValue("android");
    await initPlatform();
    expect(platform()).toBe("android");
  });

  it("übernimmt ios aus dem Rust-Kern", async () => {
    mocks.platformKind.mockResolvedValue("ios");
    await initPlatform();
    expect(platform()).toBe("ios");
  });

  it("bildet „desktop“ und jeden unbekannten Wert auf „desktop“ ab", async () => {
    mocks.platformKind.mockResolvedValue("desktop");
    await initPlatform();
    expect(platform()).toBe("desktop");
    mocks.platformKind.mockResolvedValue("toaster" as never);
    await initPlatform();
    expect(platform()).toBe("desktop");
  });

  it("fällt bei einem fehlgeschlagenen Aufruf auf „desktop“ zurück", async () => {
    mocks.platformKind.mockResolvedValue("android");
    await initPlatform();
    expect(platform()).toBe("android");
    mocks.platformKind.mockRejectedValue(new Error("kein IPC"));
    await initPlatform();
    expect(platform()).toBe("desktop");
  });
});