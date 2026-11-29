// Dev-only preview of the onboarding (dev-onboarding.html, not a rollup input): mocks the Tauri bridge so the
// spotlight tour renders in a plain browser over a stand-in desktop. Pick a screen with the URL, e.g.
// ?phase=setup&step=voice  or  ?phase=tour&step=wake&reply=Opened%20Calculator%2C%20sir.
import React from "react";
import ReactDOM from "react-dom/client";
import { SetupApp, type SetupDevStart } from "./SetupApp";
import "./setup.css";

const dpr = window.devicePixelRatio || 1;
const MOCK: Record<string, unknown> = {
  get_server_config: { serverUrl: "", userId: "", deviceId: "" },
  get_settings: { autostart: true, ttsVolume: 75, agentAutoHook: true },
  get_pending_orb_rect: { x: (window.innerWidth / 2 - 100) * dpr, y: 24 * dpr, w: 200 * dpr, h: 200 * dpr },
  check_mic_permission: "granted",
  get_voice_profile_status: { enrolled: false, num_clips: 0, threshold: 0.5, created_at: 0, updated_at: 0 },
  claim_profile: { state: "provisional", reason: "offline" },
};
let nextId = 1;
(window as any).__TAURI_INTERNALS__ = {
  transformCallback: (cb: (v: unknown) => void) => {
    const id = nextId++;
    (window as any)[`_${id}`] = cb;
    return id;
  },
  invoke: async (cmd: string) => {
    if (cmd.startsWith("plugin:event|")) return nextId++;
    return MOCK[cmd] ?? null;
  },
};

// The preview never asks the real browser for the microphone: the mic step sees a silent stream.
if (navigator.mediaDevices) {
  navigator.mediaDevices.getUserMedia = async () => new MediaStream();
}

const q = new URLSearchParams(location.search);
const phase = q.get("phase") as SetupDevStart["phase"];
const step = q.get("step") ?? undefined;
const devStart: SetupDevStart = {
  phase: phase ?? "setup",
  setupStep: phase === "tour" ? undefined : (step as SetupDevStart["setupStep"]),
  tourStep: phase === "tour" ? (step as SetupDevStart["tourStep"]) : undefined,
  reply: q.get("reply") ?? undefined,
  openChapter: q.get("open") ?? undefined,
};

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <SetupApp devStart={devStart} />
  </React.StrictMode>,
);
