# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(A Tauri v2 desktop app on Windows first, with Linux and macOS ports. The UI is React 18 with plain CSS in WebView2/WebKit windows, so web design rules apply. Native OS affordances such as tray, hotkeys, autostart and mic privacy are reached through Rust commands.)

## Users

The primary users are everyday laptop users: family members and non-technical people who install NEXUS on their own Windows laptop and talk to it. They want to open apps, message people, get reminders and directions, and get help with what is on screen, without typing.

Developers are a secondary audience. They use the GitHub PR commands, coding-agent watch and reverse engineer. Onboarding offers them an optional chapter of their own and never leads with it. (Confirmed 2026-11-29.)

## Product Purpose

NEXUS is a voice-first desktop assistant. A small orb floats above your work. You say "NEXUS" (or press `Ctrl+Space`), speak a command, and NEXUS does it on your machine: opens and focuses apps, controls the desktop, messages on WhatsApp, reads mail deadlines, sets reminders, gives directions and explains your screen. It replies in a chosen voice persona.

Success means a new user gets a correct spoken result from their first command within minutes of installing.

## Positioning

- **Free to run.** Cloud features use the user's own free keys (Groq, Gemini, Cerebras), stored only on their PC. With no keys at all, NEXUS still works: wake word, local speech recognition (Moonshine), local voice replies and local commands.
- **Local by default.** The wake word, intent parsing and encrypted memory all run on the device. The memory core logs what is sent to the cloud.
- **The orb is the identity.** The dotted particle orb morphs into a distinct shape for each thing NEXUS is doing (listening, thinking, speaking, analysing the screen, hand mode, watching an agent).
- **Direct competitor:** Hitodama, a Windows voice assistant with a BYO Gemini key, ₹499 (`NEXUS-PAPERS/research/2026-10-competitive-audit/10-hitodama-direct-competitor-2026-11-06.md`).

## Operating Context

The user sits at a Windows laptop, often with a fan, a TV or family nearby. They use the built-in array mic (Intel Smart Sound mics are known to drop audio). Indian English accents are common, alongside Hindi and Telugu speakers. NEXUS runs in the background from login. Setup runs once at first launch in the `setup` window, opened by the Rust side (`close_setup_window { firstRun }`), and the user can reopen it later.

## Capabilities and Constraints

- **Voice:**
  - Wake word: openWakeWord with an own `nexus.onnx`. Speaker-independent accuracy is still poor: 67% recall measured on a non-owner speaker on 2026-11-29.
  - Speech to text: Groq cloud when the user has a key, local Moonshine otherwise.
  - Speech out: Edge neural voices, 10 personas, default "JARVIS"; local Kokoro when offline.
- **Voice Lock (speaker verification):** built but not yet reliable (41% on the readiness rubric). A dedicated speaker model is planned (WINDOWS issue #88).
- **Integrations:** Google (Gmail, Calendar, Meet, Maps) and GitHub through the Worker's OAuth. WhatsApp, Swiggy and Amazon through MCP servers. Spotify, Vercel and Render through tokens.
- **Readiness:** none of the 87 features is declared production-ready (`docs/testing/feature-readiness-2026-11-03.md`). **The onboarding shows every feature, and marks unfinished ones "Beta".** (Confirmed 2026-11-29.)
- **Windows conventions:**
  - Every window except the stage is created on demand (`dyn_windows.rs`).
  - Settings live in `settings.json` through `get_settings` / `save_settings` (camelCase `NexusSettings`). A new setting must be added to `NexusSettings`.
  - Stage window CSP drops React inline styles.
- **Privacy facts that must stay true in copy:**
  - With a Groq key, audio is sent to Groq.
  - Edge TTS sends reply text to Microsoft.
  - Gemini receives screenshots for screen analysis.
  - Without keys, speech stays on the device.

## Brand Commitments

- Name: NEXUS, in capitals.
- Voice: **a formal butler, Jarvis-style**, matching the shipped replies ("Opened Chrome, sir."). Onboarding copy and spoken lines use this register: courteous, composed, brief, never cute. (Confirmed 2026-11-29.)
- The dotted particle orb (`frontend/src/avatar/dotted/`) is the visual identity.
- The themes are the solid dark and light themes in `frontend/src/theme/tokens.css`.

## Evidence on Hand

There are no testimonials, customers, ratings or usage numbers, and none may be invented. Measured accuracy figures live in `docs/testing/` and in NEXUS-Training `candidates/` / `logs/`. Privacy and terms pages: `privacy.html`, `terms.html`.

## Product Principles

1. **First command wins.** Every setup step serves a successful first spoken command. Anything else can wait until the feature is first used.
2. **Honest about readiness and data.** Beta features say Beta. Copy never claims audio stays local when it does not.
3. **Works with nothing.** Keys, accounts and Voice Lock are always optional and skippable. NEXUS must be usable without any of them.
4. **The orb teaches.** Each orb shape means something, and onboarding is where a user learns what each one means.

## Accessibility & Inclusion

Contrast is checked by `scripts/check-theme-contrast.mjs` (WCAG 2.2 AA) in CI. Reduced motion calms the orb rather than hiding it. Voice-first does not mean voice-only: every voice step has a keyboard or click path, for users who cannot or will not speak right now.
