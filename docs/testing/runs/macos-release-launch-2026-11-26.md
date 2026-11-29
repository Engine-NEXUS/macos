# macOS release build + launch verification (2026-11-26)

Scope: build the macOS tree as it stood **before the 2026-11-26 second-pass port** (the Windows
baseline moved from `f5cfb09` to `04d698a` later the same day). This is a real device run, not a
source-only claim, but it does not cover the second-pass clusters (turn lifecycle/barge, universal
reminders, local speech-model readiness) or every ported feature interactively; see remaining
checks below. A fresh build + launch is required after the second pass lands.

## Commands and results

```
$ npm --prefix frontend run build
✓ built in 1.88s
(dist contains agent-island.html, notify-toast.html and matching agentIsland/notifyToast JS+CSS)

$ ./frontend/node_modules/.bin/tauri build --features custom-protocol,admin-brain --bundles app
    Finished `release` profile [optimized] target(s) in 3m 33s
    Built application at: .../macos/src-tauri/target/release/nexus
    Bundling NEXUS.app (.../macos/src-tauri/target/release/bundle/macos/NEXUS.app)
    Finished 1 bundle at: .../bundle/macos/NEXUS.app
```

Note: `tauri build` must run from the repo root, not `src-tauri/`, because `tauri.conf.json`'s
`beforeBuildCommand` is `npm run build` and only the root `package.json` defines that script.

## Launch (20 s, then terminated)

Log: `/private/var/folders/r6/slglxdwj3f7cc8cp0kt9227r0000gn/T/opencode/nexus_launch_20261126.log`

Evidence from the log:

```
INFO dyn_windows: creating 'stage' window on-demand
INFO dyn_windows: 'stage' window created
[PREFLIGHT] [OK] Layer 1 (Frontend & Animation): Bundle stage.html (1 KB) fresh | WebGL 6,240 particles | CSP Nonce verified
[PREFLIGHT] [OK] Layer 2a (Audio Hardware): Host: CoreAudio | Input Device: 'MacBook Air Microphone' (48000Hz, 1ch)
[PREFLIGHT] [OK] Layer 2b (Wake-Word Models): All 3 openWakeWord models verified in .../resources/oww
[PREFLIGHT] [OK] Layer 2c (TTS Engines): Edge-TTS cloud primary [ONLINE] (Kokoro shared model downloads on background demand)
[PREFLIGHT] [OK] Layer 3 (Main Command Center): Deterministic Grammar (4/4 tests) | Compound Splitter [OK] | Directed Gate [OK]
[PREFLIGHT] [OK] Layer 4 (15 Action Sub-Centers): 15/15 Sub-Centers Registered — Crawler: Ready | UFO UIA: Ready | YouTube Engine: Ready
INFO Registered global hotkey handler: Control+Space
INFO Registered global hotkey handler: Control+Shift+S
INFO Registered global hotkey handler: Control+Alt+X
INFO openWakeWord KWS engine initialized (wake word: NEXUS, 80ms sliding window, threshold: 0.68, device: 'Microphone Array (Intel® Smart ', ...)
INFO wake-engine: ONNX models loaded in 0.0s — KWS ready
INFO audio: mic .......... LIVE   rms=0.0109 (cb 420)
INFO tts-edge: synthesized 'Let me check that sir' (... 5 word boundaries, voice=en-US-AvaNeural)
```

- `grep -iE "error|panic|localhost|5173|failed|refused"` on the launch log: **no matches**.
- Embedded frontend is in use (no dev-server URL errors; `stage.html` reported fresh from the bundle).
- No macOS Keychain password dialog was observed; no system prompt was triggered by the launch.
- Process was terminated after the check; `pgrep -fl "target/release/nexus"` returned nothing.

## Not yet interactively verified on this run

Agent Island pill click-through / notch geometry, toast focus behaviour, cold-sidebar alert detail
(change 196), `coderabbit → assistant` routing (194), flows confirmation + stop, Directions
follow-ups/trip reminders, explain-line wording, and Windows-parity features added after the
2026-11-22 Windows baseline. Those need a scripted or owner-driven interactive pass.
