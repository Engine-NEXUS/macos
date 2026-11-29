import { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import { setSidecarBaseUrl, connectOAuth, getOAuthStatus, type OAuthStatus } from "./oauth";
import { identityBanner, type IdentityBanner } from "./identityBanner";
import { applySetupKeys } from "./setupKeys";
import { CURATED_VOICES, previewVoice, stopTts, speak, type VoiceOption, ICONIC_PERSONAS } from "../audio/ttsPlayer";
import { initThemeSync } from "../sidebar/theme";
import { DottedOrb } from "../avatar/dotted/DottedOrb";
import type { OrbDesign } from "../avatar/dotted/resolveOrb";
import { useReducedMotion } from "../avatar/dotted/theme";
import { ENROLLMENT_PHRASES } from "./enrollmentSession";
import { NUM_CLIPS, useVoiceEnrollment } from "./useVoiceEnrollment";
import { FEATURE_CHAPTERS, type FeatureChapter } from "./onboardingFeatures";
import { dockPosition, setupRegion, spotFromRect, fallbackSpot, timeGreeting, type Spot } from "./onboardingLayout";
import "./onboarding.css";

/**
 * First-run onboarding: a spotlight tour on the user's real desktop. The setup window covers the monitor
 * (transparent); a veil dims the desktop and a ring marks where the real orb lives. Setup steps run in a
 * centred coach card; then the card's orb flies to the ring ("the handoff"), the veil opens a spotlight there,
 * and the card docks beside it for the tour, which ticks off when the real orb wakes and answers.
 */

type SetupStep = "welcome" | "voice" | "mic" | "train" | "keys" | "accounts" | "privacy";
type TourStep = "place" | "wake" | "control" | "features" | "done";
const SETUP_STEPS: SetupStep[] = ["welcome", "voice", "mic", "train", "keys", "accounts", "privacy"];
const TOUR_STEPS: TourStep[] = ["place", "wake", "control", "features", "done"];
type Phase = "setup" | "handoff" | "tour";

const SETUP_ORB: Record<SetupStep, OrbDesign> = {
  welcome: "breathing", voice: "composing", mic: "listening", train: "listening",
  keys: "connecting", accounts: "connecting", privacy: "circle",
};
const SETUP_CARD = { w: 460, h: 620 };
const TOUR_CARD = { w: 392, h: 520 };
const HANDOFF_MS = 820;
const FLYER_PX = 120;
const TRY_PHRASE = "open Calculator";
const IS_MAC = /Mac/i.test(navigator.userAgent);
// macOS registers the literal Control key (Cmd+Space is Spotlight): see hotkey.rs HOTKEYS_MACOS.
const MOD = IS_MAC ? "Control" : "Ctrl";
const ALT = IS_MAC ? "Option" : "Alt";

type Provider = "google" | "github" | "swiggy";
type MicStatus = "checking" | "granted" | "denied" | "no_device";

function isLightTheme(): boolean {
  return document.documentElement.dataset.theme === "light";
}

/** Starting point for the dev preview (dev-onboarding.html); the app itself always starts at the welcome. */
export interface SetupDevStart {
  phase?: Phase;
  setupStep?: SetupStep;
  tourStep?: TourStep;
  reply?: string;
  openChapter?: string;
}

export function SetupApp({ devStart }: { devStart?: SetupDevStart } = {}) {
  const reducedMotion = useReducedMotion();
  const [phase, setPhase] = useState<Phase>(devStart?.phase ?? "setup");
  const [setupStep, setSetupStep] = useState<SetupStep>(devStart?.setupStep ?? "welcome");
  const [tourStep, setTourStep] = useState<TourStep>(devStart?.tourStep ?? "place");
  const [entered, setEntered] = useState(false);
  const [viewport, setViewport] = useState({ w: window.innerWidth, h: window.innerHeight });
  const [spot, setSpot] = useState<Spot>(() => fallbackSpot(window.innerWidth, window.innerHeight));
  const cardOrbRef = useRef<HTMLDivElement | null>(null);
  // The card is as tall as its content (measured), so its height can glide between steps instead of jumping.
  const [innerH, setInnerH] = useState<number | null>(null);
  const resizeRef = useRef<ResizeObserver | null>(null);
  const measureRef = useCallback((el: HTMLDivElement | null) => {
    resizeRef.current?.disconnect();
    if (!el) return;
    const ro = new ResizeObserver(() => setInnerH(el.offsetHeight));
    ro.observe(el);
    resizeRef.current = ro;
    setInnerH(el.offsetHeight);
  }, []);
  const flyerRef = useRef<HTMLDivElement | null>(null);

  // ── Settings & accounts state (unchanged behaviour from the 4-step wizard) ──
  const [serverUrl, setServerUrl] = useState("");
  const [userId, setUserId] = useState("");
  const [selectedVoice, setSelectedVoice] = useState<string>("en-GB-RyanNeural");
  const [playingVoice, setPlayingVoice] = useState<string | null>(null);
  const [autostart, setAutostart] = useState(true);
  const [agentAutoHook, setAgentAutoHook] = useState(true);
  const [groqKey, setGroqKey] = useState("");
  const [geminiKey, setGeminiKey] = useState("");
  const [ttsVolume, setTtsVolume] = useState(75);
  const [micStatus, setMicStatus] = useState<MicStatus>("checking");
  const [micTesting, setMicTesting] = useState(false);
  const [micSkipped, setMicSkipped] = useState(false);
  const micPollRef = useRef<ReturnType<typeof setInterval> | null>(null);
  const [oauthStatus, setOauthStatus] = useState<Record<string, OAuthStatus>>({});
  const [connecting, setConnecting] = useState<Provider | null>(null);
  const [connectingPhase, setConnectingPhase] = useState<"opening" | "waiting" | "done">("opening");
  const [identity, setIdentity] = useState<{ state: string; reason?: string | null } | null>(null);
  const [claiming, setClaiming] = useState(false);
  const [learnedIdentity, setLearnedIdentity] = useState<Record<string, { name?: string; email?: string; picture?: string }>>({});
  const [error, setError] = useState<string | null>(null);

  // ── Tour verification: the real orb's wake and answer ──
  const [heard, setHeard] = useState(!!devStart?.reply);
  const [reply, setReply] = useState<string | null>(devStart?.reply ?? null);
  const [tryError, setTryError] = useState<string | null>(null);
  const [openChapter, setOpenChapter] = useState<string | null>(devStart?.openChapter ?? null);

  useEffect(() => { initThemeSync(); }, []);
  useEffect(() => {
    const id = requestAnimationFrame(() => setEntered(true));
    return () => cancelAnimationFrame(id);
  }, []);
  useEffect(() => {
    const onResize = () => setViewport({ w: window.innerWidth, h: window.innerHeight });
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  // Where the real orb lives (physical px from Rust → CSS px), kept current while the tour runs.
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    invoke<{ x: number; y: number; w: number; h: number } | null>("get_pending_orb_rect")
      .then((r) => { if (r) setSpot(spotFromRect(r)); })
      .catch(() => {});
    listen<{ x: number; y: number; w: number; h: number }>("stage:orb_rect", (ev) => setSpot(spotFromRect(ev.payload)))
      .then((fn) => { unlisten = fn; })
      .catch(() => {});
    return () => unlisten?.();
  }, []);

  useEffect(() => {
    invoke<{ serverUrl: string; userId: string; deviceId: string }>("get_server_config")
      .then((cfg) => { setServerUrl(cfg.serverUrl); setUserId(cfg.userId); })
      .catch(() => {});
    invoke<any>("get_settings")
      .then((s) => {
        if (!s) return;
        // Only a cloud (Edge) voice id is valid here; Kokoro ids such as "af_sky" are rejected by Edge.
        const savedVoice = s.edgeTtsVoice || s.ttsVoice;
        if (savedVoice && /Neural$/.test(savedVoice)) setSelectedVoice(savedVoice);
        if (typeof s.autostart === "boolean") setAutostart(s.autostart);
        if (typeof s.ttsVolume === "number") setTtsVolume(s.ttsVolume);
        if (typeof s.agentAutoHook === "boolean") setAgentAutoHook(s.agentAutoHook);
      })
      .catch(() => {});
  }, []);

  // ── Persistence ──
  const saveAllSettings = useCallback(async () => {
    try {
      const current = (await invoke<any>("get_settings").catch(() => ({}))) || {};
      const updated = applySetupKeys(
        { ...current, ttsVoice: selectedVoice, edgeTtsVoice: selectedVoice, autostart, ttsVolume, agentAutoHook },
        { groq: groqKey, gemini: geminiKey },
      );
      await invoke("save_settings", { settings: updated });
      const persona = ICONIC_PERSONAS.find((p) => p.cloudId === selectedVoice);
      if (persona) invoke("set_voice_preference", { voiceKey: persona.key }).catch(() => {});
    } catch (e) {
      console.warn("Failed to persist settings:", e);
    }
  }, [selectedVoice, autostart, ttsVolume, agentAutoHook, groqKey, geminiKey]);

  const closeWithoutFinishing = useCallback(() => {
    stopTts();
    invoke("close_setup_window", { firstRun: false }).catch(() => {});
  }, []);

  const handleFinish = useCallback(async () => {
    try {
      await saveAllSettings();
      try { await invoke("set_autostart", { enabled: autostart }); } catch (e) { console.warn("set_autostart failed:", e); }
      await invoke("close_setup_window", { firstRun: true });
    } catch (err) {
      setError(`Failed to finish: ${err instanceof Error ? err.message : String(err)}`);
    }
  }, [saveAllSettings, autostart]);

  // Esc: during setup it closes without the first-run greeting (as before); during the tour it finishes.
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      if (phase === "tour") void handleFinish();
      else closeWithoutFinishing();
    };
    window.addEventListener("keydown", handler, { capture: true });
    return () => window.removeEventListener("keydown", handler, { capture: true });
  }, [phase, handleFinish, closeWithoutFinishing]);

  // ── Microphone permission (Rust probe, then getUserMedia; auto-retry while denied) ──
  const stopMicPoll = useCallback(() => {
    if (micPollRef.current) { clearInterval(micPollRef.current); micPollRef.current = null; }
  }, []);
  const runMicCheckRef = useRef<(isAutoRetry?: boolean) => Promise<void>>(async () => {});
  const startMicPoll = useCallback(() => {
    if (micPollRef.current) return;
    micPollRef.current = setInterval(() => { void runMicCheckRef.current(true); }, 3000);
  }, []);
  const runMicCheck = async (isAutoRetry = false) => {
    if (!isAutoRetry) setMicStatus("checking");
    setMicSkipped(false);
    try {
      const result = await invoke<string>("check_mic_permission");
      if (result === "no_device") { setMicStatus("no_device"); stopMicPoll(); return; }
      if (result === "denied") { setMicStatus("denied"); startMicPoll(); return; }
    } catch (e) {
      console.warn("check_mic_permission failed:", e);
    }
    if (!isAutoRetry) setMicTesting(true);
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true } });
      stream.getTracks().forEach((t) => t.stop());
      setMicStatus("granted");
      stopMicPoll();
    } catch (err) {
      const name = (err as Error)?.name;
      if (name === "NotFoundError" || name === "DevicesNotFoundError") { setMicStatus("no_device"); stopMicPoll(); return; }
      setMicStatus("denied");
      startMicPoll();
    } finally {
      setMicTesting(false);
    }
  };
  useEffect(() => { runMicCheckRef.current = runMicCheck; });
  useEffect(() => {
    if (phase === "setup" && setupStep === "mic") void runMicCheck();
    else stopMicPoll();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [phase, setupStep]);
  useEffect(() => () => stopMicPoll(), [stopMicPoll]);

  // ── Accounts (Worker OAuth; identity learn never blocks) ──
  const checkServer = useCallback(async () => {
    if (!serverUrl || !userId) return;
    setSidecarBaseUrl(serverUrl);
    try { setOauthStatus(await getOAuthStatus(userId)); setError(null); } catch { /* server unreachable */ }
  }, [serverUrl, userId]);
  useEffect(() => {
    if (phase === "setup" && setupStep === "accounts") void checkServer();
  }, [phase, setupStep, checkServer]);
  useEffect(() => {
    if (!(phase === "setup" && setupStep === "accounts")) return;
    let cancelled = false;
    setClaiming(true);
    invoke<{ state: string; reason?: string | null }>("claim_profile")
      .then((st) => { if (!cancelled) setIdentity(st); })
      .catch(() => { if (!cancelled) setIdentity({ state: "provisional", reason: "offline" }); })
      .finally(() => { if (!cancelled) setClaiming(false); });
    return () => { cancelled = true; };
  }, [phase, setupStep]);

  const fetchSetupIdentity = async (provider: Provider, base: string, uid: string) => {
    try {
      const tokenResp = await fetch(`${base}/oauth/${provider}-token?user_id=${encodeURIComponent(uid)}`);
      if (!tokenResp.ok) return null;
      const { token } = (await tokenResp.json()) as { token?: string };
      if (!token) return null;
      let id: { name?: string; email?: string; picture?: string } | null = null;
      if (provider === "google") {
        const u = await fetch("https://www.googleapis.com/oauth2/v2/userinfo", { headers: { Authorization: `Bearer ${token}` } });
        if (!u.ok) return null;
        const j = (await u.json()) as { name?: string; email?: string; picture?: string };
        id = { name: j.name, email: j.email, picture: j.picture };
      } else if (provider === "github") {
        const u = await fetch("https://api.github.com/user", { headers: { Authorization: `Bearer ${token}`, Accept: "application/vnd.github+json" } });
        if (!u.ok) return null;
        const j = (await u.json()) as { login?: string; name?: string; email?: string; avatar_url?: string };
        id = { name: j.name ?? j.login, email: j.email, picture: j.avatar_url };
      }
      if (id) await invoke("memory_seed_setup_identity", { name: id.name ?? null, email: id.email ?? null, picture: id.picture ?? null }).catch(() => {});
      return id;
    } catch {
      return null;
    }
  };

  const handleConnect = async (provider: Provider) => {
    let url = serverUrl;
    let uid = userId;
    if (!url) {
      try {
        const cfg = await invoke<{ serverUrl: string; userId: string; deviceId: string }>("get_server_config");
        url = cfg.serverUrl; uid = cfg.userId;
        setServerUrl(cfg.serverUrl); setUserId(cfg.userId);
      } catch {
        setError("The NEXUS service is not configured.");
        return;
      }
    }
    if (!url) { setError("The NEXUS service is not configured."); return; }
    setConnecting(provider);
    setConnectingPhase("opening");
    setError(null);
    try {
      setSidecarBaseUrl(url);
      await connectOAuth(provider, uid, () => setConnectingPhase("waiting"));
      setConnectingPhase("done");
      await checkServer();
      void fetchSetupIdentity(provider, url, uid).then((id) => {
        if (id) setLearnedIdentity((prev) => ({ ...prev, [provider]: id }));
      });
    } catch (err) {
      setError(`${provider === "google" ? "Google" : "GitHub"} did not connect: ${err instanceof Error ? err.message : String(err)}`);
    } finally {
      setConnecting(null);
    }
  };

  // ── Voice preview ──
  const handlePreview = async (voice: VoiceOption, e: React.MouseEvent) => {
    e.stopPropagation();
    if (playingVoice === voice.id) { stopTts(); setPlayingVoice(null); return; }
    setPlayingVoice(voice.id);
    await previewVoice(voice, undefined, () => setPlayingVoice(null));
  };

  // ── Voice training ──
  const enrollment = useVoiceEnrollment();

  // ── Offline speech (macOS): a Mac app has no speech engine until NEXUS installs its own Python environment ──
  const [speechReady, setSpeechReady] = useState<boolean | null>(null);
  const [speechInstall, setSpeechInstall] = useState<"idle" | "installing" | "failed">("idle");
  const [speechError, setSpeechError] = useState<string | null>(null);
  useEffect(() => {
    if (!IS_MAC) return;
    invoke<boolean>("local_speech_status").then(setSpeechReady).catch(() => setSpeechReady(false));
  }, []);
  const installSpeech = async () => {
    setSpeechInstall("installing");
    setSpeechError(null);
    try {
      await invoke("install_local_speech");
      setSpeechReady(true);
      setSpeechInstall("idle");
    } catch (e) {
      setSpeechInstall("failed");
      setSpeechError(e instanceof Error ? e.message : String(e));
    }
  };

  // ── Navigation ──
  const setupIndex = SETUP_STEPS.indexOf(setupStep);
  const tourIndex = TOUR_STEPS.indexOf(tourStep);

  const goSetup = async (next: SetupStep) => {
    setError(null);
    await saveAllSettings();
    setSetupStep(next);
  };

  /** The handoff: the card's orb flies to the real orb's ring while the veil opens a spotlight there. */
  const startHandoff = useCallback(async () => {
    if (enrollment.enrolling) enrollment.cancel();
    stopTts();
    await saveAllSettings();
    const from = cardOrbRef.current?.getBoundingClientRect();
    setPhase("handoff");
    const flyer = flyerRef.current;
    if (from && flyer && !reducedMotion) {
      // The flyer is a fixed FLYER_PX box centred on the card orb; scale carries it from the card orb's size
      // to the spotlight's.
      const cx = from.left + from.width / 2;
      const cy = from.top + from.height / 2;
      flyer.style.left = `${cx - FLYER_PX / 2}px`;
      flyer.style.top = `${cy - FLYER_PX / 2}px`;
      const dx = spot.x - cx;
      const dy = spot.y - cy;
      const s0 = from.width / FLYER_PX;
      const s1 = (spot.r * 2) / FLYER_PX;
      flyer.animate(
        [
          { transform: `translate(0, 0) scale(${s0})`, opacity: 1 },
          { transform: `translate(${dx}px, ${dy}px) scale(${s1})`, opacity: 1, offset: 0.82 },
          { transform: `translate(${dx}px, ${dy}px) scale(${s1})`, opacity: 0 },
        ],
        { duration: HANDOFF_MS + 200, easing: "cubic-bezier(0.16, 1, 0.3, 1)", fill: "forwards" },
      );
    }
    window.setTimeout(() => {
      setPhase("tour");
      setTourStep("place");
      speak("This is where I will appear, sir.").catch(() => {});
    }, reducedMotion ? 0 : HANDOFF_MS);
  }, [enrollment, saveAllSettings, spot, reducedMotion]);

  // Tour: tick when the real orb hears its name, and again when it answers.
  useEffect(() => {
    if (phase !== "tour" || tourStep !== "wake") return;
    const unlisteners: Array<() => void> = [];
    listen("orb:wake", () => setHeard(true)).then((fn) => unlisteners.push(fn)).catch(() => {});
    listen<{ type?: string; text?: string; message?: string }>("orchestrator:event", (ev) => {
      const p = ev.payload || {};
      if (p.type === "result" && p.text) {
        setHeard(true);
        setReply(p.text);
        setTryError(null);
        // The app the user opened may now cover the tour; bring the coach back after a beat.
        window.setTimeout(() => {
          import("@tauri-apps/api/window").then(({ getCurrentWindow }) => getCurrentWindow().setFocus()).catch(() => {});
        }, 1600);
      } else if (p.type === "error") {
        setTryError(p.message || "That did not go through.");
      }
    }).then((fn) => unlisteners.push(fn)).catch(() => {});
    return () => unlisteners.forEach((fn) => fn());
  }, [phase, tourStep]);

  // ── Layout ──
  const inTour = phase === "tour";
  const card = inTour ? TOUR_CARD : SETUP_CARD;
  const cardW = Math.min(card.w, viewport.w - 32);
  const region = setupRegion(spot, viewport.w, viewport.h, cardW);
  const cardH = Math.min(innerH ?? card.h, inTour ? viewport.h - 32 : region.height);
  const pos = inTour
    ? dockPosition(spot, viewport.w, viewport.h, cardW, cardH)
    : { left: region.left, top: region.top };
  const waiting = inTour && tourStep === "wake" && !reply;
  const openFeature = FEATURE_CHAPTERS.find((c) => c.id === openChapter) ?? null;
  const tourOrb: OrbDesign = openFeature ? openFeature.design : "circle";
  const veilStyle = {
    "--spot-x": `${spot.x}px`,
    "--spot-y": `${spot.y}px`,
    "--spot-r": phase === "setup" ? "0px" : `${spot.r + 10}px`,
    "--spot-soft": phase === "setup" ? "0px" : "10px",
    "--veil-a": entered ? (phase === "setup" ? "0.86" : "0.7") : "0",
  } as React.CSSProperties;
  const dark = !isLightTheme();
  const compact = viewport.h < 800;
  const heavyStep = setupStep === "voice" || setupStep === "keys" || setupStep === "privacy";

  return (
    <div className={`ob-root ${reducedMotion ? "ob-root--still" : ""} ${compact ? "ob-root--compact" : ""}`}>
      <div className="ob-veil" style={veilStyle} aria-hidden="true" />
      <div
        className={`ob-ring ${phase === "setup" ? "ob-ring--faint" : ""} ${waiting ? "ob-ring--wait" : ""} ${reply ? "ob-ring--done" : ""}`}
        style={{ left: spot.x - spot.r, top: spot.y - spot.r, width: spot.r * 2, height: spot.r * 2 }}
        aria-hidden="true"
      />
      <div ref={flyerRef} className={`ob-flyer ${phase === "handoff" ? "ob-flyer--on" : ""}`} aria-hidden="true">
        {phase === "handoff" && <DottedOrb design="circle" size={FLYER_PX} dark={dark} reducedMotion={reducedMotion} />}
      </div>

      {(
        <section
          key={inTour ? "tour" : "setup"}
          className={`ob-card ${inTour ? "ob-card--tour" : ""} ${phase === "handoff" ? "ob-card--leaving" : ""}`}
          style={{ left: pos.left, top: pos.top, width: cardW, height: cardH }}
          role="dialog"
          aria-modal="true"
          aria-label={inTour ? "NEXUS tour" : "NEXUS setup"}
        >
          <div className="ob-card-inner" ref={measureRef}>
          <header className="ob-card-head" data-tauri-drag-region>
            <Progress count={inTour ? TOUR_STEPS.length : SETUP_STEPS.length} index={inTour ? tourIndex : setupIndex} />
            {inTour ? (
              <button type="button" className="ob-quiet" onClick={() => void handleFinish()}>End tour</button>
            ) : (
              <button type="button" className="ob-quiet" onClick={() => void startHandoff()}>Skip setup</button>
            )}
          </header>

          {error && <div className="ob-alert" role="alert">{error}</div>}

          <div className="ob-body" key={inTour ? tourStep : setupStep}>
            {!inTour && (
              <div className="ob-orb" ref={cardOrbRef}>
                <DottedOrb
                  design={SETUP_ORB[setupStep]}
                  size={heavyStep ? (compact ? 44 : 72) : compact ? 96 : 120}
                  dark={dark}
                  reducedMotion={reducedMotion}
                  voiceDriven={setupStep === "train" && enrollment.recording}
                  getLevel={() => enrollment.levelRef.current}
                />
              </div>
            )}
            {inTour && tourStep === "features" && (
              <div className="ob-legend">
                <DottedOrb design={tourOrb} size={56} dark={dark} reducedMotion={reducedMotion} />
              </div>
            )}

            {!inTour && setupStep === "welcome" && (
              <>
                <h1 className="ob-title">{timeGreeting(new Date())}. I am NEXUS.</h1>
                <p className="ob-lede">Allow me a few minutes to prepare things for you. Nothing here is permanent; you may change it all later.</p>
                <p className="ob-meta">About four minutes. Works without any accounts.</p>
              </>
            )}

            {!inTour && setupStep === "voice" && (
              <>
                <h1 className="ob-title">Choose my voice.</h1>
                <p className="ob-lede">I shall speak to you in this voice. Press play to hear it.</p>
                <div className="ob-scroll">
                  <div className="ob-voices" role="radiogroup" aria-label="Voice">
                    {CURATED_VOICES.map((voice) => {
                      const selected = selectedVoice === voice.id;
                      return (
                        <div
                          key={voice.id}
                          role="radio"
                          aria-checked={selected}
                          tabIndex={0}
                          className={`ob-voice ${selected ? "ob-voice--on" : ""}`}
                          onClick={() => setSelectedVoice(voice.id)}
                          onKeyDown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); setSelectedVoice(voice.id); } }}
                        >
                          <span className="ob-voice-dot" aria-hidden="true" />
                          <span className="ob-voice-text">
                            <span className="ob-voice-name">{voice.name}<span className="ob-voice-accent">{voice.accent}</span></span>
                            <span className="ob-voice-desc">{voice.description}</span>
                          </span>
                          <button
                            type="button"
                            className="ob-icon-btn"
                            aria-label={playingVoice === voice.id ? `Stop ${voice.name}` : `Play ${voice.name}`}
                            onClick={(e) => handlePreview(voice, e)}
                          >
                            {playingVoice === voice.id ? <IconStop /> : <IconPlay />}
                          </button>
                        </div>
                      );
                    })}
                  </div>
                </div>
                <label className="ob-range">
                  <span>Speaking volume</span>
                  <input type="range" min={0} max={100} step={5} value={ttsVolume} onChange={(e) => setTtsVolume(parseInt(e.target.value, 10))} />
                  <span className="ob-range-val">{ttsVolume}%</span>
                </label>
              </>
            )}

            {!inTour && setupStep === "mic" && (
              <>
                <h1 className="ob-title">May I hear you?</h1>
                <p className="ob-lede">I need the microphone to hear my name and your commands. I listen for my name on this computer; nothing is recorded before you call me.</p>
                <div className={`ob-status ob-status--${micStatus}`} role="status">
                  {micStatus === "checking" && <><span className="ob-spinner" />{micTesting ? "Please press Allow if your system asks." : "Checking the microphone…"}</>}
                  {micStatus === "granted" && <><IconCheck />The microphone is ready.</>}
                  {micStatus === "denied" && <><IconAlert />Microphone access is off. Turn it on in {IS_MAC ? "System Settings → Privacy & Security → Microphone" : "Windows Settings → Privacy → Microphone"}. I will notice the moment you do.</>}
                  {micStatus === "no_device" && <><IconAlert />I cannot find a microphone. Connect one and try again.</>}
                </div>
                <div className="ob-row">
                  {micStatus === "denied" && <button type="button" className="ob-btn" onClick={() => invoke("open_mic_settings").catch(() => {})}>{IS_MAC ? "Open System Settings" : "Open Windows Settings"}</button>}
                  {(micStatus === "denied" || micStatus === "no_device") && <button type="button" className="ob-btn" onClick={() => void runMicCheck(false)}>Try again</button>}
                </div>
                {micStatus !== "granted" && micStatus !== "checking" && !micSkipped && (
                  <button type="button" className="ob-link" onClick={() => { stopMicPoll(); setMicSkipped(true); }}>Continue without a microphone</button>
                )}
                {micSkipped && micStatus !== "granted" && <p className="ob-note">I will not hear you until the microphone is on. The hotkey and Command Hub still work.</p>}
              </>
            )}

            {!inTour && setupStep === "train" && (
              <TrainStep enrollment={enrollment} />
            )}

            {!inTour && setupStep === "keys" && (
              <>
                <h1 className="ob-title">Two free keys, if you wish.</h1>
                <p className="ob-lede">I run without them. With them I am quicker, and I can look at your screen. They stay on this computer.</p>
                <div className="ob-scroll">
                  <KeyField
                    label="Groq" placeholder="gsk_…" value={groqKey} onChange={setGroqKey} href="https://console.groq.com/keys"
                    note={IS_MAC
                      ? "Understands speech in the cloud. Without it, install offline speech below. Your spoken commands are then sent to Groq."
                      : "Faster answers and speech recognition. Your spoken commands are then sent to Groq."}
                  />
                  <KeyField
                    label="Gemini" placeholder="AIza…" value={geminiKey} onChange={setGeminiKey} href="https://aistudio.google.com/apikey"
                    note="Lets me see your screen, about 500 looks a day. Screenshots are sent to Google when you ask."
                  />
                  {IS_MAC && speechReady === false && (
                    <div className="ob-field">
                      <span className="ob-field-label">Offline speech</span>
                      <span className="ob-field-note">Understands speech on this Mac without any key, and your voice stays on this computer. A one-time download of a few hundred MB.</span>
                      <div className="ob-row">
                        <button type="button" className="ob-btn" disabled={speechInstall === "installing"} onClick={() => void installSpeech()}>
                          {speechInstall === "installing" ? "Installing…" : speechInstall === "failed" ? "Try again" : "Install offline speech"}
                        </button>
                        {speechInstall === "installing" && <span className="ob-spinner" aria-label="Installing" />}
                      </div>
                      {speechInstall === "installing" && <span className="ob-field-note">This takes a few minutes. You may continue; I will finish in the background.</span>}
                      {speechError && <p className="ob-note ob-note--warn">{speechError}</p>}
                    </div>
                  )}
                  {IS_MAC && speechReady && <p className="ob-note">Offline speech is installed on this Mac.</p>}
                </div>
              </>
            )}

            {!inTour && setupStep === "accounts" && (
              <>
                <h1 className="ob-title">Your accounts.</h1>
                <p className="ob-lede">Optional. You may connect these later from Command Hub.</p>
                <div className="ob-accounts">
                  <AccountRow
                    name="Google" icon={<IconGoogle />} connected={!!oauthStatus.google?.connected}
                    busy={connecting === "google" ? connectingPhase : null}
                    line={learnedIdentity.google?.email ?? learnedIdentity.google?.name ?? "Lets me greet you by name. Mail and calendar need one more step in Command Hub."}
                    onConnect={() => void handleConnect("google")}
                  />
                  <AccountRow
                    name="GitHub" icon={<IconGitHub />} connected={!!oauthStatus.github?.connected}
                    busy={connecting === "github" ? connectingPhase : null}
                    line={learnedIdentity.github?.name ?? learnedIdentity.github?.email ?? "Pull requests and repositories by voice."}
                    onConnect={() => void handleConnect("github")}
                  />
                </div>
                {(() => {
                  if (claiming && !identity) return null;
                  const banner: IdentityBanner | null = identity ? identityBanner(identity) : null;
                  return banner ? <div className={`ob-banner ob-banner--${banner.tone}`}><strong>{banner.title}</strong><span>{banner.subtitle}</span></div> : null;
                })()}
                {(learnedIdentity.google || learnedIdentity.github) && (
                  <p className="ob-note">Kept on this device only. Ask me “what do you remember about me” to review it.</p>
                )}
              </>
            )}

            {!inTour && setupStep === "privacy" && (
              <>
                <h1 className="ob-title">What stays, and what leaves.</h1>
                <div className="ob-scroll">
                  <div className="ob-ledger">
                    <div>
                      <h2 className="ob-ledger-head">Stays on this computer</h2>
                      <ul>
                        <li>Listening for my name</li>
                        <li>Your memory, encrypted</li>
                        <li>Your voice profile</li>
                        <li>Camera frames in Hand mode</li>
                        <li>The log of file actions</li>
                      </ul>
                    </div>
                    <div>
                      <h2 className="ob-ledger-head">Leaves only when used</h2>
                      <ul>
                        <li>Spoken commands, to Groq, with a Groq key</li>
                        <li>My replies, as text, to Microsoft's voice service</li>
                        <li>Questions, to Cerebras, Groq or Gemini, or the NEXUS service</li>
                        <li>Screenshots, to Google Gemini, when you ask</li>
                        <li>Sign-ins, through the NEXUS service</li>
                      </ul>
                    </div>
                  </div>
                  <p className="ob-note">No analytics. Command Hub → Memory logs every cloud request.</p>
                </div>
              </>
            )}

            {inTour && tourStep === "place" && (
              <>
                <h1 className="ob-title">This is where I will appear.</h1>
                <p className="ob-lede">When you call me, I rise here, in the ring. When I have nothing to say, I keep out of your way.</p>
              </>
            )}

            {inTour && tourStep === "wake" && (
              <>
                <h1 className="ob-title">Call me.</h1>
                <p className="ob-lede">Say <q>Nexus, {TRY_PHRASE}</q>. Or press <Keys keys={[MOD, "Space"]} /> and say <q>{TRY_PHRASE}</q>.</p>
                <ol className="ob-checks">
                  <li className={heard ? "is-done" : "is-wait"}>{heard ? <IconCheck /> : <span className="ob-pending" />}I hear my name</li>
                  <li className={reply ? "is-done" : "is-wait"}>{reply ? <IconCheck /> : <span className="ob-pending" />}I carry it out</li>
                </ol>
                {reply && <blockquote className="ob-reply">{reply}</blockquote>}
                {tryError && !reply && <p className="ob-note ob-note--warn">{tryError} Try once more, or continue.</p>}
              </>
            )}

            {inTour && tourStep === "control" && (
              <>
                <h1 className="ob-title">You are in charge.</h1>
                <dl className="ob-controls">
                  <dt>Stop me</dt><dd>Press <Keys keys={[MOD, "Space"]} />, or simply start talking.</dd>
                  <dt>Command Hub</dt><dd>Press <Keys keys={[MOD, "Shift", "S"]} />, or say <q>open command hub</q>.</dd>
                  <dt>My manner</dt><dd>Say <q>talk like a friend</q> or <q>be formal</q>.</dd>
                  <dt>Clear the screen</dt><dd>Press <Keys keys={[MOD, ALT, "X"]} /> to remove my overlay at once.</dd>
                </dl>
              </>
            )}

            {inTour && tourStep === "features" && (
              <>
                <h1 className="ob-title">Everything I can do.</h1>
                <div className="ob-scroll ob-scroll--tall">
                  <FeatureList
                    chapters={FEATURE_CHAPTERS}
                    open={openChapter}
                    onToggle={(id) => setOpenChapter((cur) => (cur === id ? null : id))}
                    extra={{
                      agents: (
                        <Toggle
                          label="Connect coding agents automatically"
                          note="Lets me tell you when Claude, Codex and others finish. I change their settings and keep a backup."
                          checked={agentAutoHook}
                          onChange={setAgentAutoHook}
                        />
                      ),
                    }}
                  />
                </div>
              </>
            )}

            {inTour && tourStep === "done" && (
              <>
                <h1 className="ob-title">At your service.</h1>
                <p className="ob-lede">Call me whenever you need me. Say <q>open settings</q> to change anything we set up today.</p>
                <Toggle label={IS_MAC ? "Start NEXUS when you log in" : "Start NEXUS with Windows"} checked={autostart} onChange={setAutostart} />
              </>
            )}
          </div>

          <footer className="ob-foot">
            {!inTour ? (
              <>
                {setupIndex > 0 ? <button type="button" className="ob-btn ob-btn--ghost" onClick={() => void goSetup(SETUP_STEPS[setupIndex - 1])}>Back</button> : <span />}
                <SetupPrimary
                  step={setupStep}
                  micReady={micStatus === "granted" || micSkipped}
                  enrolling={enrollment.enrolling}
                  trained={!!(enrollment.success || enrollment.status?.enrolled)}
                  onNext={() => (setupStep === "privacy" ? void startHandoff() : void goSetup(SETUP_STEPS[setupIndex + 1]))}
                />
              </>
            ) : (
              <>
                {tourIndex > 0 ? <button type="button" className="ob-btn ob-btn--ghost" onClick={() => setTourStep(TOUR_STEPS[tourIndex - 1])}>Back</button> : <span />}
                {tourStep === "done" ? (
                  <button type="button" className="ob-btn ob-btn--primary" onClick={() => void handleFinish()}>Finish</button>
                ) : (
                  <button
                    type="button"
                    className={`ob-btn ${tourStep === "wake" && !reply ? "" : "ob-btn--primary"}`}
                    onClick={() => setTourStep(TOUR_STEPS[tourIndex + 1])}
                  >
                    {tourStep === "wake" && !reply ? "Skip this" : "Continue"}
                  </button>
                )}
              </>
            )}
          </footer>
          </div>
        </section>
      )}
    </div>
  );
}

// ─── Steps and parts ─────────────────────────────────────────────

function SetupPrimary({ step, micReady, enrolling, trained, onNext }: { step: SetupStep; micReady: boolean; enrolling: boolean; trained: boolean; onNext: () => void }) {
  // Until the voice is recorded, "Start" in the step is the primary action and moving on is the quiet one.
  const skipTraining = step === "train" && !trained;
  const label = step === "welcome" ? "Begin" : step === "privacy" ? "Show me around" : skipTraining ? "Skip for now" : "Continue";
  return (
    <button
      type="button"
      className={`ob-btn ${skipTraining ? "ob-btn--ghost" : "ob-btn--primary"}`}
      disabled={(step === "mic" && !micReady) || enrolling}
      onClick={onNext}
    >
      {label}
    </button>
  );
}

function TrainStep({ enrollment }: { enrollment: ReturnType<typeof useVoiceEnrollment> }) {
  const { status, enrolling, currentClip, recording, countdown, retryHint, error, success, micRoute, start, cancel } = enrollment;
  const done = !enrolling && (success || status?.enrolled);
  const sentence = currentClip > 0 ? ENROLLMENT_PHRASES[currentClip - 1] : ENROLLMENT_PHRASES[0];
  return (
    <>
      <h1 className="ob-title">Teach me your voice. <span className="ob-tag">Beta</span></h1>
      {!enrolling && !done && (
        <p className="ob-lede">Read ten short sentences aloud, about a minute. I learn how you sound, so I can tell you from others later. Your voice profile stays on this computer.</p>
      )}
      {enrolling && (
        <div className="ob-train" aria-live="polite">
          <p className="ob-sentence">“{sentence}”</p>
          <p className="ob-train-cue">
            {countdown > 0 ? `Get ready… ${countdown}` : recording ? (currentClip >= 8 ? "Speak now, from a little farther back" : "Speak now") : "Listening back…"}
          </p>
          <div className="ob-dots" aria-label={`Sentence ${currentClip} of ${NUM_CLIPS}`}>
            {Array.from({ length: NUM_CLIPS }, (_, i) => (
              <span key={i} className={i + 1 < currentClip ? "is-done" : i + 1 === currentClip ? "is-now" : ""} />
            ))}
          </div>
        </div>
      )}
      {done && (
        <div className="ob-status ob-status--granted" role="status">
          <IconCheck />{success ? "I know your voice now." : "Your voice is already enrolled."} Voice Lock stays off while it is in Beta; turn it on in Command Hub → Audio.
        </div>
      )}
      {micRoute?.bluetooth_warning && <p className="ob-note ob-note--warn">{micRoute.device_name} is a Bluetooth headset. Its narrow audio blurs your voice; the built-in microphone is better for this.</p>}
      {retryHint && <p className="ob-note ob-note--warn">{retryHint}</p>}
      {error && !enrolling && <p className="ob-note ob-note--warn">{error}</p>}
      <div className="ob-row">
        {!enrolling && <button type="button" className={`ob-btn ${done ? "" : "ob-btn--primary"}`} onClick={() => void start()}>{done ? "Record again" : error ? "Try again" : "Start"}</button>}
        {enrolling && <button type="button" className="ob-btn ob-btn--ghost" onClick={cancel}>Stop</button>}
      </div>
    </>
  );
}

function FeatureList({ chapters, open, onToggle, extra }: { chapters: FeatureChapter[]; open: string | null; onToggle: (id: string) => void; extra?: Record<string, React.ReactNode> }) {
  const everyday = chapters.filter((c) => !c.developer);
  const developer = chapters.filter((c) => c.developer);
  const row = (c: FeatureChapter) => {
    const isOpen = open === c.id;
    return (
      <li
        key={c.id}
        className={`ob-feature ${isOpen ? "is-open" : ""}`}
        ref={isOpen ? (el) => el?.scrollIntoView({ block: "nearest", behavior: "smooth" }) : undefined}
      >
        <button type="button" className="ob-feature-head" aria-expanded={isOpen} onClick={() => onToggle(c.id)}>
          <span className="ob-feature-title">{c.title}</span>
          {c.beta && <span className="ob-tag">Beta</span>}
          <IconChevron />
        </button>
        <div className="ob-feature-body" hidden={!isOpen}>
          <p>{c.line}</p>
          <ul className="ob-phrases">{c.phrases.map((p) => <li key={p}><q>{p}</q></li>)}</ul>
          {c.needs && <p className="ob-needs">{c.needs}</p>}
          {extra?.[c.id]}
        </div>
      </li>
    );
  };
  return (
    <>
      <ul className="ob-features">{everyday.map(row)}</ul>
      <h2 className="ob-ledger-head ob-dev-head">For developers</h2>
      <ul className="ob-features">{developer.map(row)}</ul>
    </>
  );
}

function KeyField({ label, placeholder, value, onChange, href, note }: { label: string; placeholder: string; value: string; onChange: (v: string) => void; href: string; note: string }) {
  return (
    <label className="ob-field">
      <span className="ob-field-label">{label}<a href={href} target="_blank" rel="noreferrer">Get a free key</a></span>
      <input type="password" autoComplete="off" spellCheck={false} placeholder={placeholder} value={value} onChange={(e) => onChange(e.target.value)} />
      <span className="ob-field-note">{note}</span>
    </label>
  );
}

function AccountRow({ name, icon, connected, busy, line, onConnect }: { name: string; icon: React.ReactNode; connected: boolean; busy: "opening" | "waiting" | "done" | null; line: string; onConnect: () => void }) {
  const status = busy === "opening" ? `Opening ${name}…` : busy === "waiting" ? "Waiting for you to approve in the browser…" : busy === "done" ? "Connected." : line;
  return (
    <div className="ob-account">
      <span className="ob-account-icon">{icon}</span>
      <span className="ob-account-text"><span className="ob-account-name">{name}</span><span className="ob-account-line">{status}</span></span>
      {connected ? <span className="ob-tag ob-tag--ok">Connected</span> : busy ? <span className="ob-spinner" /> : <button type="button" className="ob-btn ob-btn--small" onClick={onConnect}>Connect</button>}
    </div>
  );
}

function Toggle({ label, note, checked, onChange }: { label: string; note?: string; checked: boolean; onChange: (v: boolean) => void }) {
  return (
    <label className="ob-toggle">
      <span className="ob-toggle-text"><span>{label}</span>{note && <span className="ob-field-note">{note}</span>}</span>
      <input type="checkbox" role="switch" checked={checked} onChange={(e) => onChange(e.target.checked)} />
      <span className="ob-switch" aria-hidden="true" />
    </label>
  );
}

function Progress({ count, index }: { count: number; index: number }) {
  return (
    <div className="ob-progress" role="progressbar" aria-valuemin={1} aria-valuemax={count} aria-valuenow={index + 1}>
      {Array.from({ length: count }, (_, i) => <span key={i} className={i < index ? "is-done" : i === index ? "is-now" : ""} />)}
    </div>
  );
}

function Keys({ keys }: { keys: string[] }) {
  return <span className="ob-keys">{keys.map((k) => <kbd key={k}>{k}</kbd>)}</span>;
}

// ─── Icons (one stroke family, 1.75 px) ─────────────────────────

const svgProps = { width: 16, height: 16, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", strokeWidth: 1.75, strokeLinecap: "round" as const, strokeLinejoin: "round" as const, "aria-hidden": true };
const IconCheck = () => <svg {...svgProps}><polyline points="20 6 9 17 4 12" /></svg>;
const IconAlert = () => <svg {...svgProps}><circle cx="12" cy="12" r="9" /><line x1="12" y1="8" x2="12" y2="12.5" /><line x1="12" y1="16" x2="12" y2="16" /></svg>;
const IconPlay = () => <svg {...svgProps}><polygon points="8 5 19 12 8 19 8 5" /></svg>;
const IconStop = () => <svg {...svgProps}><rect x="7" y="7" width="10" height="10" rx="1.5" /></svg>;
const IconChevron = () => <svg {...svgProps} className="ob-chevron"><polyline points="9 6 15 12 9 18" /></svg>;
const IconGitHub = () => (
  <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M12 .5a11.5 11.5 0 0 0-3.64 22.41c.58.1.79-.25.79-.56v-2c-3.2.7-3.87-1.37-3.87-1.37-.53-1.33-1.28-1.69-1.28-1.69-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.56-.29-5.25-1.28-5.25-5.69 0-1.26.45-2.29 1.19-3.1-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.17 1.18a11 11 0 0 1 5.77 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.84 1.19 3.1 0 4.42-2.7 5.4-5.27 5.68.41.36.78 1.06.78 2.14v3.17c0 .31.21.67.8.56A11.5 11.5 0 0 0 12 .5z" />
  </svg>
);
const IconGoogle = () => (
  <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
    <path d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z" fill="#4285F4" />
    <path d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z" fill="#34A853" />
    <path d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z" fill="#FBBC05" />
    <path d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84C6.71 7.31 9.14 5.38 12 5.38z" fill="#EA4335" />
  </svg>
);
