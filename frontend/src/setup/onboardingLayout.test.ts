import { describe, expect, it } from "vitest";
import { dockPosition, setupRegion, spotFromRect, timeGreeting } from "./onboardingLayout";

describe("onboarding layout", () => {
  it("converts the physical orb rect to a CSS-px spotlight", () => {
    const s = spotFromRect({ x: 1720, y: 40, w: 400, h: 400 }, 2);
    expect(s).toEqual({ x: 960, y: 120, r: 78 });
  });

  it("docks the card to the right of a top-centre orb", () => {
    const pos = dockPosition({ x: 960, y: 120, r: 78 }, 1920, 1080, 392, 520);
    expect(pos).toEqual({ left: 960 + 78 + 32, top: 42 });
  });

  it("falls back to the left side, then below, and stays on screen", () => {
    expect(dockPosition({ x: 1800, y: 300, r: 78 }, 1920, 1080, 392, 520).left).toBe(1800 - 78 - 32 - 392);
    const narrow = dockPosition({ x: 400, y: 120, r: 78 }, 800, 900, 392, 520);
    expect(narrow.top).toBe(120 + 78 + 32);
    expect(narrow.left).toBeGreaterThanOrEqual(16);
    const bottom = dockPosition({ x: 400, y: 820, r: 78 }, 800, 900, 392, 520);
    expect(bottom.top + 520).toBeLessThanOrEqual(820 - 78);
  });

  it("keeps the setup card clear of the ring", () => {
    const top = setupRegion({ x: 720, y: 124, r: 78 }, 1440, 900, 460);
    expect(top).toEqual({ left: 490, top: 218, height: 666 });
    const bottomOrb = setupRegion({ x: 720, y: 780, r: 78 }, 1440, 900, 460);
    expect(bottomOrb.top + bottomOrb.height).toBe(780 - 78 - 16);
  });

  it("greets by time of day", () => {
    expect(timeGreeting(new Date(2026, 0, 1, 9))).toBe("Good morning");
    expect(timeGreeting(new Date(2026, 0, 1, 14))).toBe("Good afternoon");
    expect(timeGreeting(new Date(2026, 0, 1, 21))).toBe("Good evening");
  });
});
