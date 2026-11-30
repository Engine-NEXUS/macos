---
name: NEXUS
description: A voice-first desktop assistant whose dotted particle orb is the identity.
colors:
  accent-solid: "#0a6cf0"
  accent-text: "#6cb0ff"
  on-accent: "#ffffff"
  focus-ring: "#8ab4ff"
  surface-app: "#0a0a0c"
  surface-card: "#141418"
  surface-raised: "#1e1e26"
  surface-hover: "#1e1e24"
  surface-sunken: "#0f0f13"
  ink-primary: "#ffffff"
  ink-secondary: "rgba(255, 255, 255, 0.72)"
  ink-tertiary: "rgba(255, 255, 255, 0.52)"
  ink-inverse: "#000000"
  border-subtle: "rgba(255, 255, 255, 0.12)"
  border-strong: "rgba(255, 255, 255, 0.40)"
  success-solid: "#30d158"
  success-text: "#34d399"
  warning-text: "#fbbf24"
  danger-text: "#ff7b72"
  danger-soft: "rgba(239, 68, 68, 0.12)"
  light-surface-app: "#f8f9fa"
  light-surface-card: "#ffffff"
  light-ink-primary: "#111827"
  light-accent-solid: "#0062cc"
  light-focus-ring: "#1d4ed8"
  light-border-strong: "rgba(0, 0, 0, 0.52)"
  stage-surface: "#151515"
  orb-surface: "#000000"
typography:
  title:
    fontFamily: "-apple-system, \"Segoe UI\", \"Inter\", Roboto, sans-serif"
    fontSize: "23px"
    fontWeight: 620
    lineHeight: 1.22
    letterSpacing: "-0.012em"
  body:
    fontFamily: "-apple-system, \"Segoe UI\", \"Inter\", Roboto, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.58
  control:
    fontFamily: "-apple-system, \"Segoe UI\", \"Inter\", Roboto, sans-serif"
    fontSize: "13.5px"
    fontWeight: 560
  label:
    fontFamily: "-apple-system, \"Segoe UI\", \"Inter\", Roboto, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.45
  tag:
    fontFamily: "-apple-system, \"Segoe UI\", \"Inter\", Roboto, sans-serif"
    fontSize: "10.5px"
    fontWeight: 600
    letterSpacing: "0.02em"
  mono:
    fontFamily: "\"SF Mono\", \"Cascadia Code\", Consolas, monospace"
rounded:
  sm: "6px"
  md: "10px"
  lg: "12px"
  full: "9999px"
spacing:
  "1": "4px"
  "2": "8px"
  "3": "12px"
  "4": "16px"
  "5": "20px"
  "6": "24px"
  "8": "32px"
  "10": "40px"
components:
  button-primary:
    backgroundColor: "{colors.ink-primary}"
    textColor: "{colors.ink-inverse}"
    typography: "{typography.control}"
    rounded: "9px"
    padding: "9px 20px"
  button-secondary:
    backgroundColor: "transparent"
    textColor: "{colors.ink-primary}"
    typography: "{typography.control}"
    rounded: "9px"
    padding: "9px 16px"
  button-secondary-hover:
    backgroundColor: "{colors.surface-hover}"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.ink-secondary}"
    rounded: "9px"
    padding: "9px 16px"
  coach-card:
    backgroundColor: "{colors.surface-card}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.md}"
    width: "440px"
  tag-beta:
    backgroundColor: "transparent"
    textColor: "{colors.ink-secondary}"
    typography: "{typography.tag}"
    rounded: "{rounded.full}"
    padding: "1px 7px 2px"
  field-input:
    backgroundColor: "{colors.surface-sunken}"
    textColor: "{colors.ink-primary}"
    rounded: "9px"
    padding: "9px 12px"
  status-well:
    backgroundColor: "{colors.surface-sunken}"
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.md}"
    padding: "12px 14px"
---

# Design System: NEXUS

## Overview

**Creative North Star: "The Butler in the Dark Room"**

NEXUS lives on top of someone else's desktop, so its world is quiet, opaque and nearly colourless: pitch-black solid surfaces, white ink in three strengths, hairline 1px borders and 10px corners. The only illustration is the dotted particle orb (`frontend/src/avatar/dotted/`), which morphs into a named shape for each thing NEXUS is doing. Everything else steps back so the orb and the words can carry the meaning.

The system is two token layers in one file, `frontend/src/theme/tokens.css`: legacy `--nx-*` values that existing views use, and `--ui-*` semantic roles that new CSS uses. Both a solid dark theme (default) and a solid light theme exist; every text/surface pair is checked against WCAG 2.2 AA by `scripts/check-theme-contrast.mjs` in CI. Stage overlays (`--stage-*`) stay solid dark in both themes because they must read on any wallpaper.

The first-run onboarding (`frontend/src/setup/`) is the documented surface pattern for teaching on the real desktop: a veil, a spotlight and ring at the orb's true position, one floating coach card, and a single authored handoff moment.

**Key Characteristics:**
- Opaque, near-black surfaces in themed windows; depth by tone steps, not translucency.
- White ink in three strengths does most of the work; Signal Blue marks active, selected and linked things.
- 1px hairline borders and 10px radii throughout.
- The dotted orb is the only illustration and the visual identity.
- Motion decelerates hard (exponential ease-out) and is calmed, never hidden, under reduced motion.

## Colors

A monochrome ink-on-black palette with one blue accent and functional status colours, each defined for both themes.

### Primary
- **Signal Blue** (accent-solid): the accent fill role (`--ui-accent-solid`), used by sidebar and settings for selected and active controls, often as a color-mix tint; light theme uses Light Signal Blue (light-accent-solid).
- **Soft Signal Blue** (accent-text): accent as text on dark surfaces: links ("Get a free key"), the selected voice radio, the text caret.
- **Focus Blue** (focus-ring): the 2px keyboard focus ring on every surface, 3:1 checked.

### Neutral
- **Pitch Black** (surface-app): app background; the onboarding veil is a near-identical black at 70-86% alpha.
- **Card Black** (surface-card): cards, the coach card, sticky headers and footers.
- **Raised Graphite** (surface-raised) and **Hover Graphite** (surface-hover): selected rows, keycaps, account icons; hover fills.
- **Sunken Well** (surface-sunken): status wells, inputs, reply quotes.
- **White Ink** (ink-primary), **Secondary Ink** (ink-secondary), **Tertiary Ink** (ink-tertiary): headings and values; ledes and descriptions; notes, meta and quiet actions.
- **Hairline** (border-subtle) and **Strong Hairline** (border-strong): dividers and card edges; control outlines, tag outlines, the switch track.

### Status
- **Success** (success-solid fill for switches and the completed ring; success-text for ticks and "Connected"), **Warning** (warning-text), **Danger** (danger-text on danger-soft). Status appears as text, icon or outline colour, not as surface fills, except the danger alert well.

### Named Rules
**The Ink Before Accent Rule.** On the onboarding surface the primary action is a white-ink fill with black text, not a blue fill; blue there is reserved for links, selection marks, the caret and focus. Other windows (sidebar, settings) fill active controls with Signal Blue.

**The Solid Theme Rule.** Themed windows use opaque `--ui-surface-*` tokens (`--nx-glass-blur: none`). Stage chips and cards stay solid dark in both themes.

**The Mac Material Exception.** On macOS only (`data-platform="mac"`, set in `sidebar/main.tsx`), the Command Hub lets the native NSVisualEffectView Sidebar material through: the panel is the app surface at 38% (62% in light) over the blurred material, group fills at 58%, its corner radius is 20px to match the material view, and its rows sit in grouped inset lists (10px radius, 0.5px hairlines inset to the text column, graphite icon tiles). On Windows and Linux `.hx-group` is `display: contents`, so the Hub stays solid there.

## Typography

**Body and Display Font:** the platform UI stack `--nx-font` (-apple-system, Segoe UI, Inter, Roboto).
**Mono Font:** `--nx-font-mono` (SF Mono, Cascadia Code, Consolas).

**Character:** one native sans at several weights; hierarchy comes from size, weight and ink strength rather than a second family.

### Hierarchy
- **Title** (620, 23px, 1.22, -0.012em, balanced wrap): one per coach-card step, in butler voice. The voice-training sentence is a larger read-aloud variant (560, 25px, 1.3).
- **Body** (400, 14px, 1.58, max 60ch, secondary ink): ledes under titles.
- **Control** (560, 13.5px): buttons, field labels (600), feature titles.
- **Label** (400, 12-12.5px, tertiary ink): notes, meta lines, field notes, quiet actions.
- **Tag** (600, 10.5px, 0.02em): Beta and Connected tags.

The incumbent token scale is `--nx-text-xs` 11 / sm 13 / base 14 / md 15 / lg 18 / xl 24 / 2xl 32 px with weights 400/500/600/700; the onboarding uses off-scale steps (see Do's and Don'ts).

### Named Rules
**The Ink Ladder Rule.** Hierarchy within a block is carried by the three ink strengths (primary, secondary, tertiary) before size or weight changes.

## Layout

Spacing follows the 4px-based `--nx-space-*` scale (4, 8, 12, 16, 20, 24, 32, 40). The coach card is about 440px wide with 26px body padding and 22px header/footer padding; the header (progress bar, quiet skip) and footer (Back, primary action) are sticky inside the card, and the card scrolls internally.

During setup the card is centred in the band below the ring (above it if the orb is in the lower half), so it never covers the ring or the orb. During the tour it docks beside the spotlight with a 32px gap: right, else left, else below/above, always 16px inside the viewport (`onboardingLayout.ts`). On short screens (1280x720) a compact mode tightens vertical padding and shrinks the card orb from 120px to 96px. Below 520px the privacy ledger collapses from two columns to one.

## Elevation & Depth

Depth is tonal first: app, card, raised and sunken surfaces are distinct opaque greys. Shadows are soft, dark and ambient, used to lift floating panels off whatever is behind them.

### Shadow Vocabulary
- **Panel** (`--nx-glass-shadow`): large floating panels in themed windows.
- **Stage** (`--stage-shadow`, `--stage-shadow-lg`): stage chips and cards; a dark drop plus a 1px white hairline ring so they read on any wallpaper.
- **Coach card** (`0 24px 64px rgba(0,0,0,0.55), 0 2px 6px rgba(0,0,0,0.35)`): the onboarding card over the veiled desktop.
- **Ring** (`0 0 0 1px rgba(0,0,0,0.35), 0 18px 48px rgba(0,0,0,0.45)`): keeps the orb ring legible on bright desktops.

### Named Rules
**The Veil Rule.** On the desktop, depth comes from the veil: a radial dim (black at 0.86 alpha in setup, 0.7 in the tour) that opens a soft-edged spotlight exactly where the real orb sits.

## Shapes

Gentle corners: 10px (`--nx-radius`) for cards, rows, wells and the coach card; 6px for small quiet controls; full pills for tags and switches; circles for the orb ring, icon buttons, radio dots and progress dots. Borders are 1px hairlines; keycaps alone carry a 2px bottom edge. Onboarding buttons and inputs sit at 9px.

## Components

### Buttons
Calm and outlined; one filled action per view.
- **Shape:** softly rounded (9px).
- **Primary:** white-ink fill, black text, 9px 20px; hover drops to 0.88 opacity.
- **Secondary:** transparent with a strong hairline outline; hover fills with Hover Graphite. Press scales to 0.98.
- **Ghost:** no outline, secondary ink (Back, Stop).
- **Quiet / link:** tertiary-ink text actions ("Skip setup", "Continue without a microphone"); ink brightens on hover.
- **Focus:** 2px Focus Blue outline, 2px offset, keyboard only.

### Tags
- **Beta:** an outlined pill, strong hairline border, secondary ink, 10.5px/600. Never a colour wash.
- **Connected:** the same pill with success-text ink and a 55% success outline.

### Cards / Containers
- **Coach card:** Card Black, 1px hairline, 10px radius, coach-card shadow, sticky head and foot, internal scroll.
- **Wells:** status, banner and reply blocks sit in Sunken Well at 10px radius with no border.

### Inputs / Fields
- **Style:** Sunken Well fill, strong hairline, 9px radius, 9px 12px padding.
- **Focus:** border turns Focus Blue (no outline).
- **Switch:** 36x21 pill on the strong hairline; checked fills Success; the knob travels on the onboarding ease.

### Selection rows
- **Voice option:** 10px-radius row, transparent border; selected gains a strong hairline and Raised Graphite, and its radio dot fills with Soft Signal Blue.

### Signature: the Dotted Orb
The orb is canvas-drawn particles in white ink on dark (black ink on light), sized per context (120px card hero, 56px tour legend, 72/44px on heavy steps). Each design (circle, breathing, working, searching, composing, and the rest of `ORB_DESIGNS`) means one thing NEXUS is doing; designs cross-fade. Under reduced motion it paints one still frame instead of animating.

### Signature: Veil, Spotlight and Ring (surface pattern)
The setup window covers the orb's monitor transparently. The veil dims the desktop; the spotlight radius and softness and the veil alpha are registered custom properties that animate (900ms spotlight, 700ms veil). The ring is a 1px white circle at the real orb rect: faint (16% opacity, 0.86 scale) during setup, full in the tour, breathing (2.6s) while waiting for the wake word, success-green when the first command completes.

### Signature: the Handoff (the one authored moment)
The card's orb flies along the exponential ease-out (`cubic-bezier(0.16, 1, 0.3, 1)`, about 1s) from the card into the ring, scaling to the spotlight's size, while the veil opens and the card blurs out (260ms) and redocks beside the spotlight (560ms slide from 18px with a blur clearing). Under reduced motion the flight is skipped and the phase changes at once.

### Motion grammar (onboarding)
Entrances use the same ease: card in 520ms (14px rise, 0.985 scale), each step's body 380ms (8px rise), ticks 420ms from 0.6 scale. State changes (hover, colour) use 150-300ms plain ease. Reduced motion swaps travel, pulse and blur for 200ms fades.

## Do's and Don'ts

### Do:
- **Do** use `--ui-*` semantic roles in new CSS and keep every new text/surface pair inside `scripts/check-theme-contrast.mjs`.
- **Do** make the onboarding primary action white ink on black (dark theme), keeping blue there for links, selection and focus.
- **Do** mark unfinished features with the outlined Beta pill.
- **Do** use the dotted orb as the only illustration, and keep it visible (still frame) under reduced motion.
- **Do** use `cubic-bezier(0.16, 1, 0.3, 1)` for onboarding travel and entrances, and give every travelling animation a fade-only reduced-motion path.
- **Do** keep stage chips and cards solid dark in both themes.

### Don't:
- **Don't** fill Beta or status tags with a colour wash; status is ink and outline colour.
- **Don't** add illustrations, mascots or imagery beside the orb.
- **Don't** let the coach card cover the ring or the real orb.
- **Don't** use blue as a large surface fill; it belongs to controls, marks and tints.
