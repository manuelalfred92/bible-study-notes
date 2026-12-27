import { describe, expect, it } from "vitest";
import { layoutForWidth } from "./layout.svelte";

describe("layoutForWidth (Task 3.1 Breakpoints)", () => {
  it("ordnet 390px dem compact-Layout zu", () => {
    expect(layoutForWidth(390)).toBe("compact");
  });

  it("ordnet 599px noch compact zu (Grenzwert)", () => {
    expect(layoutForWidth(599)).toBe("compact");
  });

  it("ordnet 600px und 768px dem medium-Layout zu", () => {
    expect(layoutForWidth(600)).toBe("medium");
    expect(layoutForWidth(768)).toBe("medium");
  });

  it("ordnet 1023px noch medium und 1024px expanded zu (Grenzwerte)", () => {
    expect(layoutForWidth(1023)).toBe("medium");
    expect(layoutForWidth(1024)).toBe("expanded");
  });

  it("ordnet 1440px dem expanded-Layout zu", () => {
    expect(layoutForWidth(1440)).toBe("expanded");
  });
});