/**
 * Update-Grundlogik (Tasks 12.2/12.3): semantischer Versionsvergleich,
 * Fehlerübersetzung der Installation und der stille Start-Check
 * (runAutoUpdateCheck) inkl. Abschaltung über die Einstellung
 * „Automatisch nach Updates suchen“.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  compareVersions,
  installUpdate,
  mapInstallError,
  RELEASE_URL,
  setUpdatesAdapter,
  type UpdatesAdapter,
} from "./updates";
import { resetUpdateFlow, updateFlow, runAutoUpdateCheck } from "./updateFlow.svelte";
import { resetSettings, setBool } from "./settings.svelte";

describe("compareVersions (Task 12.2)", () => {
  it("neuere Versionen liegen über älteren", () => {
    expect(compareVersions("1.2.3", "1.2.2")).toBeGreaterThan(0);
    expect(compareVersions("1.10.0", "1.9.9")).toBeGreaterThan(0);
    expect(compareVersions("2.0.0", "1.99.99")).toBeGreaterThan(0);
  });

  it("ältere Versionen liegen unter neueren", () => {
    expect(compareVersions("1.2.2", "1.2.3")).toBeLessThan(0);
    expect(compareVersions("0.9.0", "1.0.0")).toBeLessThan(0);
  });

  it("gleiche Versionen ergeben 0", () => {
    expect(compareVersions("1.2.3", "1.2.3")).toBe(0);
    expect(compareVersions("1.2", "1.2.0")).toBe(0);
    expect(compareVersions("v1.2.3", "1.2.3")).toBe(0);
  });
});

describe("mapInstallError (Task 12.3)", () => {
  it("Signaturfehler wird als Signatur abgelehnt gemeldet", () => {
    const out = mapInstallError(new Error("Invalid signature for update"));
    expect(out.kind).toBe("failed");
    if (out.kind !== "failed") return;
    expect(out.message).toContain("Signatur ist ungültig");
    expect(out.releaseUrl).toBe(RELEASE_URL);
  });

  it("nicht beschreibbare App-Datei meldet den Release-Link", () => {
    const out = mapInstallError(new Error("AppImage is not writable"));
    expect(out.kind).toBe("failed");
    if (out.kind !== "failed") return;
    expect(out.message).toContain("nicht beschreibbar");
    expect(out.releaseUrl).toBe(RELEASE_URL);
  });

  it("Downloadfehler bekommt eine eigene Meldung", () => {
    const out = mapInstallError(new Error("download failed: network offline"));
    expect(out.kind).toBe("failed");
    if (out.kind !== "failed") return;
    expect(out.message).toContain("Download ist fehlgeschlagen");
  });

  it("unbekannte Fehler tragen den Originaltext", () => {
    const out = mapInstallError(new Error("etwas ganz anderes"));
    expect(out.kind).toBe("failed");
    if (out.kind !== "failed") return;
    expect(out.message).toContain("etwas ganz anderes");
  });
});

describe("installUpdate (Task 12.3)", () => {
  beforeEach(() => {
    setUpdatesAdapter(null);
  });

  it("ohne Adapter bleibt die Installation eine Meldung mit Release-Link", async () => {
    const out = await installUpdate({ status: "available", version: "9.9.9" });
    expect(out.kind).toBe("failed");
    if (out.kind !== "failed") return;
    expect(out.releaseUrl).toBe(RELEASE_URL);
  });

  it("ein Fehler des Adapters wird übersetzt", async () => {
    setUpdatesAdapter({
      check: async () => ({ status: "available", version: "9.9.9" }),
      install: async () => {
        throw new Error("signature verification failed");
      },
    });
    const out = await installUpdate({ status: "available", version: "9.9.9" });
    expect(out.kind).toBe("failed");
    if (out.kind !== "failed") return;
    expect(out.message).toContain("Signatur ist ungültig");
  });

  it("Erfolg und Fortschritt werden durchgereicht", async () => {
    const seen: number[] = [];
    setUpdatesAdapter({
      check: async () => ({ status: "available", version: "9.9.9" }),
      install: async (_version, onProgress) => {
        onProgress?.({ received: 10, total: 100 });
        onProgress?.({ received: 100, total: 100 });
        return { kind: "installed" };
      },
    });
    const out = await installUpdate(
      { status: "available", version: "9.9.9" },
      (p) => seen.push(p.received),
    );
    expect(out.kind).toBe("installed");
    expect(seen).toEqual([10, 100]);
  });
});

describe("runAutoUpdateCheck (Task 12.2)", () => {
  beforeEach(async () => {
    resetUpdateFlow();
    resetSettings();
    setUpdatesAdapter(null);
  });

  it("prüft beim Start und speichert einen Fund still", async () => {
    const check = vi.fn(async () => ({
      status: "available" as const,
      version: "9.9.9",
    }));
    setUpdatesAdapter({ check });
    await runAutoUpdateCheck();
    expect(check).toHaveBeenCalledTimes(1);
    expect(updateFlow.autoChecked).toBe(true);
    expect(updateFlow.autoResult?.version).toBe("9.9.9");
  });

  it("lässt die Prüfung ganz weg, wenn die Einstellung aus ist", async () => {
    const check = vi.fn(async () => ({ status: "up-to-date" as const }));
    setUpdatesAdapter({ check });
    await setBool("autoUpdateCheck", false);
    await runAutoUpdateCheck();
    expect(check).not.toHaveBeenCalled();
    expect(updateFlow.autoChecked).toBe(false);
    expect(updateFlow.autoResult).toBeNull();
  });

  it("bleibt bei einem Fehlschlag still (kein Fund, kein Blocker)", async () => {
    setUpdatesAdapter({
      check: async () => {
        throw new Error("offline");
      },
    });
    await runAutoUpdateCheck();
    expect(updateFlow.autoChecked).toBe(true);
    expect(updateFlow.autoResult).toBeNull();
  });

  it("aktivierte Prüfung ohne Fund speichert nichts", async () => {
    const adapter: UpdatesAdapter = {
      check: async () => ({ status: "up-to-date", version: "0.1.0" }),
    };
    setUpdatesAdapter(adapter);
    await runAutoUpdateCheck();
    expect(updateFlow.autoChecked).toBe(true);
    expect(updateFlow.autoResult).toBeNull();
  });
});