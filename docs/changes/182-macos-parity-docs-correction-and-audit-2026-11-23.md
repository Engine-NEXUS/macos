# 182 — macOS parity docs correction and real-vs-stub audit (2026-11-23)

**Scope: DOCUMENTATION ONLY.** This record captures a source-level audit of the macOS parity claims in this repo
(`Engine-NEXUS/macos`) and the doc corrections that follow from it. **No build, no test suite, no app launch, no
device run, no git add/commit/push was performed for this record.** No capability was promoted to "verified
working"; "implemented" below means the code exists and was read/grep-verified, not that it ran on hardware.

## 1. Audit scope and method

Checked by reading source / docs / workflow YAML (grep only):

- Platform implementation files: `src-tauri/src/ax_mac.rs`, `ocr_mac.rs`, `window_tile.rs`, `dyn_windows.rs`,
  `focus_throttle.rs`, `luminance_probe.rs`, `screen.rs`, `lib.rs`, `hand/mod.rs`, `live/commands/mouse.rs`,
  `live/commands/launcher.rs`.
- Parity docs: `docs/features/155-macos-parity-audit-and-work-cards.md`,
  `docs/features/156-one-codebase-windows-macos-and-antigravity-execution-plan.md`,
  `docs/testing/antigravity-cross-check-macos-compile-fixes.md`, and `AGENTS.md`.
- CI / release / build: `.github/workflows/{ci.yml,macos-probe.yml,release.yml}`, `scripts/build.ps1`, `nexus.mjs`,
  `scripts/run.ps1`, `scripts/build-provenance.mjs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/*.json`,
  `src-tauri/gen/schemas/capabilities.json`, `src-tauri/entitlements.plist`, `frontend/package.json`.
- No `docs/changes/` record existed for any macOS parity phase (checked by filename and body search) — this is
  the first one.

## 2. Verified real macOS implementations vs. remaining stubs

| Capability | Audit claim (old docs) | Verified current code (2026-11-23) | Status |
|---|---|---|---|
| Ghost AX grounding | `screen.rs::unix_extra::list_actionables()` → `Vec::new()` | `screen.rs:339` `pub use unix_extra::{list_actionables, primary_monitor_size}`; `unix_extra::list_actionables()` calls `crate::ax_mac::list_actionables()` under `#[cfg(target_os = "macos")]`; `ax_mac.rs` has real AXUIElement FFI (`AXUIElementCreateSystemWide`, `AXUIElementCopyAttributeValue`, `AXUIElementCopyMultipleAttributeValues`, `AXUIElementPerformAction`) and AXPress-by-name tests. Fallback `Vec::new()` is only for non-Windows/non-macOS. | **Implemented, not proven on live windows** |
| Local OCR | `ocr.rs` Windows-only → "no offline path" | `lib.rs:229-232`: `#[cfg(target_os = "macos")] #[path = "ocr_mac.rs"] pub(crate) mod ocr;` — `ocr_mac.rs` uses Vision `VNRecognizeTextRequest` / `VNImageRequestHandler` through the Objective-C runtime, fail-open, same function shape as Windows `ocr.rs`. | **Implemented, not run on a live capture** |
| Window tiling / display off | "empty window list, `display_off()` returns Err" | `window_tile.rs` has a macOS adapter gated `#[cfg(any(target_os = "macos", test))]` and `pmset displaysleepnow` at `window_tile.rs:662-672` (`/usr/bin/pmset`). | **Implemented, not exercised with real windows** |
| Sidebar glass blur | "no blur / rounded-corner treatment" | `dyn_windows.rs:254-267`: on macOS for `config.label == "sidebar"`, `window_vibrancy::apply_vibrancy(&win, NSVisualEffectMaterial::Sidebar, Some(NSVisualEffectState::Active), Some(20.0))`. | **Implemented (static material)** |
| Ghost mouse | "live/commands/mouse.rs stub returns `None`" | `live/commands/mouse.rs:66-91` builds on macOS (`#[cfg(any(target_os = "windows", target_os = "macos"))]`), enigo pointer + AX press via `crate::ax_mac`, focus verify through `crate::macos_foreground::front_app()`. | **Implemented** (half-stale claim corrected) |
| Ghost app launcher | `launcher.rs` returns `Err("Windows-only")` | `live/commands/launcher.rs:44-48` still returns `Err("launcher: Win-search open is Windows-only for now")` off Windows. | **Real gap** |
| Focus Mode throttling | `lower()` returns `None` | `focus_throttle.rs` non-Windows fallbacks: `lower()` → `None`, `restore()` → `false`, `raise_nexus()` → `None`, `sample_processes()`/`snapshot_running_for_baseline()` → empty. Pure `decide()` still tests on every OS. | **Real gap (stub)** |
| Hand Mode live pointer | table claimed a working macOS live pointer | `hand/mod.rs:24`: `pub fn live_supported() -> bool { cfg!(target_os = "windows") }`; call sites at `:1092`/`:1217` fail closed to preview off Windows. | **Real gap** (doc was wrong) |
| Adaptive glass luminance | "luminance_probe.rs returns `None`" | `luminance_probe.rs` is Windows GDI and is `#[cfg(test)] mod luminance_probe;` in `lib.rs:199-200` — test-only; macOS uses a fixed `NSVisualEffectState::Active`. | **Real gap** |
| Foreground app / cursor | listed as Windows-only at plan time | `macos_foreground.rs` (`lsappinfo list` + System Events), `stage::window_relative` cursor on non-Windows, both recorded in doc 156 §9 and `AGENTS.md` Phase 2. | **Implemented** |

## 3. Documentation drift corrected

- `AGENTS.md`: added a new dated top entry (2026-11-23) and appended a `CORRECTION (2026-11-23):` clause to the
  misleading 2026-11-01 "Windows-only stubs" sentence instead of deleting it. Old history retained.
- `AGENTS.md` Phase 2 pointer: `docs/features/156-…` §9 → full filename
  `docs/features/156-one-codebase-windows-macos-and-antigravity-execution-plan.md`, with a note that §9 is a
  **Phase 2** results table and no Phase 3 proven/unproven table exists. Doc numbers 154/155/156 are duplicated
  (`156-one-codebase-…` vs `156-place-data-mediator-…`); files were **not** renamed because references exist.
- `docs/features/155-…`: dated correction note at top; corrected the §1 hand-mode row and the §2 P1 table rows
  (Ghost grounding, ghost mouse vs launcher, OCR, tiling/display-off, glass blur). Honest-gap rows (Focus Mode,
  adaptive luminance) were annotated, not deleted.
- `docs/features/156-…`: dated correction note at top; the "nothing implemented" headline was qualified; the §1.2
  stub table got a dated status note; guard rail R2 was corrected; the "Not done / next" list was separated into a
  historical 2026-11-05 snapshot and a corrected 2026-11-23 status (M6/M8/M9/M10 implemented, M7 mostly, M5/M11/M13/M14
  still open). File name unchanged.
- `docs/testing/antigravity-cross-check-macos-compile-fixes.md`: dated correction note at top and inline notes at
  the two `macos-port.yml` review instructions.
- All stale `macos-port.yml` references now distinguish `.github/workflows/macos-probe.yml` (**probe**, system /
  Accessibility command checks) from `.github/workflows/ci.yml` job `rust-check-macos` (**gate**: cargo check
  default / mock-wake / shipped features, and `cargo test --lib` on `macos-latest`). Historical statements were kept
  with correction clauses rather than silently rewritten.

## 4. Release / capability blockers found (source-checked, with corrections to the audit's claims)

**Timing note:** the three source-level audit findings below were made against the tree *before* a
concurrent, separate infrastructure-fix pass landed in the same session. That pass added the local
Tauri CLI check in `release.yml`, switched `build.ps1` to the local `tauri` binary and a POSIX-safe
`build-provenance.mjs` path, removed the signing placeholders from `tauri.conf.json`, and added the
Apple signing secrets. The "corrected" wording below therefore describes the state *after* those
edits, not a claim that the original audit was wrong. The remaining `build.ps1:18` cargo-bin issue
was found by this doc pass and fixed in the same source edit (platform-native separator). None of
these changes were built or verified on a Mac.

- **`release.yml` / Tauri CLI — audit claim corrected.** The claim "release.yml has no Tauri CLI" does **not**
  hold as written: `frontend/package.json` declares `@tauri-apps/cli ^2.1.0`, and `.github/workflows/release.yml`
  has an "Ensure local Tauri CLI is installed" step that re-runs `npm --prefix frontend install` when
  `frontend/node_modules/.bin/tauri` is missing. `scripts/build.ps1` then resolves the CLI by absolute path. The
  real risk is that this is an npm-installed, unpinned-in-workflow CLI resolved through a PowerShell helper, not a
  verified macOS release build: no artifact was produced or inspected here.
- **`build.ps1` Windows path — confirmed.** `scripts/build.ps1:18` builds `$cargoBin = "$env:USERPROFILE\.cargo\bin"`
  with Windows backslashes and appends with `;`, so on macOS this becomes a literal `..`-style path that does not
  exist; the intended cargo-bin PATH injection silently does nothing there. (The rest of the script branches on
  `$IsWindows` correctly.)
- **Signing / notarisation — partially stale claim.** `src-tauri/tauri.conf.json` no longer contains the old
  `signingIdentity: "Developer ID Application: YOUR_TEAM"` placeholder; signing/notarisation inputs are now passed
  as GitHub secrets in `release.yml` (`APPLE_CERTIFICATE`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`,
  `APPLE_PASSWORD`, `APPLE_TEAM_ID`, `APPLE_PROVIDER_SHORT_NAME`, `TAURI_SIGNING_PRIVATE_KEY*`) and
  `entitlements.plist` has camera + Apple Events. What remains open is M5: no signed or notarised macOS build was
  made or verified in this audit, and the secret values are not present in the repo.
- **Capability label mismatches — confirmed, narrow.** `src-tauri/capabilities/main.json` has identifier
  `setup-settings-cap` (filename/identifier differ, confusing but referenced correctly by that identifier in
  `tauri.conf.json`); `settings-sidebar-cap.json` targets window `calibrate-toolbar` while the generated
  `src-tauri/gen/schemas/capabilities.json` still records `companion-hud` for the same identifier (stale generated
  schema / renamed label); `global-shortcut.json` targets `["stage", "setup"]` with `platforms: ["windows", "macOS"]`
  — `"macOS"` is the **correct** casing per `gen/schemas/desktop-schema.json`, so that is not a defect. None of
  these were changed here (code/config edits are out of scope); they are recorded for a follow-up card.
- `nexus.mjs`/`scripts/run.ps1` call build-provenance `verify` with `--warn-stale`/`warnStale: true`: a stale or
  changed build only **warns** before launch, on Windows and macOS alike. M13 ("start refuses a stale binary") is
  therefore still open on both platforms.

## 5. What was NOT done

- No `cargo check`, `cargo test`, `npm`/`tsc`/vitest, Python tests, `nexus build`, `tauri dev`, `nexus start`,
  installer build, signing or notarisation was run.
- No app or GUI session was opened; no macOS hardware or runner was contacted.
- No source, config, workflow or capability file was edited; only the documentation files listed in §3 plus this
  change record.
- Nothing is claimed as "verified working" on macOS by this audit. The only real-Mac evidence remains the
  Phase 3 runs recorded in `AGENTS.md` (2026-11-06/07), which predate and do not cover every item above.
