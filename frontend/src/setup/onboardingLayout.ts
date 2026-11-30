/** Pure layout helpers for the onboarding spotlight tour (unit-tested in onboardingLayout.test.ts). */

export interface Spot {
  /** Centre of the real orb, CSS px in the setup window (which covers the orb's monitor from its origin). */
  x: number;
  y: number;
  /** Spotlight radius, CSS px. */
  r: number;
}

/** The orb's rect arrives in physical pixels (window_manager::orb_rect); the dots fill ~78% of that box. */
export function spotFromRect(rect: { x: number; y: number; w: number; h: number }, dpr = window.devicePixelRatio || 1): Spot {
  return { x: (rect.x + rect.w / 2) / dpr, y: (rect.y + rect.h / 2) / dpr, r: (Math.min(rect.w, rect.h) / 2 / dpr) * 0.78 };
}

/** Default orb placement (top centre, 200 px) when the real rect is unavailable (browser preview). */
export function fallbackSpot(w: number, h: number): Spot {
  return { x: w / 2, y: Math.min(132, h * 0.14), r: 78 };
}

const EDGE = 16;
const GAP = 32;

/** Dock the tour card beside the spotlight: right of it, else left, else below/above; always inside the viewport. */
export function dockPosition(spot: Spot, w: number, h: number, cw: number, ch: number): { left: number; top: number } {
  const clampTop = (t: number) => Math.min(Math.max(EDGE, t), h - ch - EDGE);
  const right = spot.x + spot.r + GAP;
  if (right + cw <= w - EDGE) return { left: right, top: clampTop(spot.y - spot.r) };
  const left = spot.x - spot.r - GAP - cw;
  if (left >= EDGE) return { left, top: clampTop(spot.y - spot.r) };
  const centred = Math.min(Math.max(EDGE, spot.x - cw / 2), w - cw - EDGE);
  const below = spot.y + spot.r + GAP;
  return { left: centred, top: clampTop(spot.y > h / 2 ? spot.y - spot.r - GAP - ch : below) };
}

/**
 * Where the centred setup card may sit: the band below the ring (or above it, for an orb in the lower half),
 * so the card never covers the ring or the real orb. The card hangs from the top of that band, capped to its height.
 */
export function setupRegion(spot: Spot, w: number, h: number, cw: number): { left: number; top: number; height: number } {
  const left = (w - cw) / 2;
  const below = spot.y <= h / 2;
  const top = below ? Math.min(spot.y + spot.r + 16, h - EDGE - 240) : EDGE;
  const bottom = below ? h - EDGE : Math.max(spot.y - spot.r - 16, EDGE + 240);
  return { left, top, height: bottom - top };
}

export function timeGreeting(now: Date): string {
  const hour = now.getHours();
  if (hour < 5) return "Good evening";
  if (hour < 12) return "Good morning";
  if (hour < 17) return "Good afternoon";
  return "Good evening";
}
