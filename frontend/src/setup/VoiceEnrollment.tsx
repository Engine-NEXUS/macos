import { useState, useRef, useCallback, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ENROLLMENT_PHRASES, enrollmentDelay, withEnrollmentMicrophone } from "./enrollmentSession";

/**
 * Voice Enrollment component for the NEXUS setup page.
 *
 * Records five varied trigger+command enrollment clips and five held-out
 * calibration clips, preferring native Rust `cpal` capture (with WebAudio fallback)
 * and validating each phrase immediately for SNR, clipping, and dead-mic issues.
 *
 * The voice profile is stored locally and never leaves the device.
 * Voice Lock remains off until the user enables it after enrollment.
 */

interface VoiceProfileStatus {
  enrolled: boolean;
  num_clips: number;
  threshold: number;
  vt_threshold?: number;
  turn_threshold?: number;
  model_id?: string;
  embedding_dim?: number;
  created_at: number;
  updated_at: number;
}

interface EnrollmentMicRoute {
  device_name: string;
  bluetooth_warning: boolean;
}

interface ClipQualityReport {
  ok: boolean;
  reason: string;
  duration_s: number;
  active_speech_s: number;
  snr_db: number;
  peak: number;
  max_zero_run: number;
}

const NUM_CLIPS = ENROLLMENT_PHRASES.length;
const CLIP_DURATION_MS = 3800; // Fallback WebAudio timer when native cpal VAD isn't active
const MAX_RETRIES_PER_PHRASE = 3;

function qualityMessage(reason: string): string {
  switch (reason) {
    case "dead_mic_zeros":
      return "Microphone delivered silence. Check your mic input and try again.";
    case "clipped_audio":
      return "Too loud / distorted. Step back slightly and say it again.";
    case "low_snr":
      return "Room noise was too high. Speak clearly closer to the mic.";
    case "too_quiet_or_short":
      return "Didn't catch enough speech. Say the full sentence clearly.";
    default:
      return "Clip check failed. Please repeat the sentence.";
  }
}

export function VoiceEnrollment({ onStatusChange }: { onStatusChange?: (enrolled: boolean) => void } = {}) {
  const [status, setStatus] = useState<VoiceProfileStatus | null>(null);
  const [enrolling, setEnrolling] = useState(false);
  const [currentClip, setCurrentClip] = useState(0);
  const [recording, setRecording] = useState(false);
  const [countdown, setCountdown] = useState(0);
  const [liveLevel, setLiveLevel] = useState(0);
  const [micRoute, setMicRoute] = useState<EnrollmentMicRoute | null>(null);
  const [retryHint, setRetryHint] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const mediaStreamRef = useRef<MediaStream | null>(null);
  const audioCtxRef = useRef<AudioContext | null>(null);
  const recorderRef = useRef<ScriptProcessorNode | null>(null);
  const enrollmentRef = useRef<AbortController | null>(null);
  const mountedRef = useRef(true);

  // Load status on mount
  const refreshStatus = useCallback(async () => {
    try {
      const s = await invoke<VoiceProfileStatus>("get_voice_profile_status");
      setStatus(s);
      onStatusChange?.(s.enrolled);
    } catch (err) {
      setError(`Could not read voice profile: ${String(err)}`);
      onStatusChange?.(false);
    }
  }, [onStatusChange]);

  useEffect(() => {
    refreshStatus();
  }, [refreshStatus]);

  // Get microphone stream at 16kHz mono
  const getStream = useCallback(async (signal: AbortSignal): Promise<MediaStream> => {
    if (mediaStreamRef.current) return mediaStreamRef.current;
    const stream = await navigator.mediaDevices.getUserMedia({
      audio: {
        channelCount: 1,
        sampleRate: 16000,
        echoCancellation: true,
        noiseSuppression: true,
      },
    });
    if (signal.aborted) {
      stream.getTracks().forEach((track) => track.stop());
      signal.throwIfAborted();
    }
    mediaStreamRef.current = stream;
    return stream;
  }, []);

  // Record a single clip
  const recordClip = useCallback(async (signal: AbortSignal): Promise<Float32Array> => {
    const stream = await getStream(signal);
    signal.throwIfAborted();
    const audioCtx = new AudioContext({ sampleRate: 16000, latencyHint: "interactive" });
    audioCtxRef.current = audioCtx;

    const source = audioCtx.createMediaStreamSource(stream);

    // Use ScriptProcessor for simplicity (works everywhere)
    const processor = audioCtx.createScriptProcessor(4096, 1, 1);
    recorderRef.current = processor;

    const chunks: Float32Array[] = [];

    processor.onaudioprocess = (e) => {
      const input = e.inputBuffer.getChannelData(0);
      // Copy the data (the buffer is reused)
      chunks.push(new Float32Array(input));
    };

    source.connect(processor);
    processor.connect(audioCtx.destination);

    try {
      await enrollmentDelay(CLIP_DURATION_MS, signal);
    } finally {
      processor.onaudioprocess = null;
      processor.disconnect();
      source.disconnect();
      if (audioCtx.state !== "closed") await audioCtx.close();
      if (audioCtxRef.current === audioCtx) audioCtxRef.current = null;
      recorderRef.current = null;
    }

    // Concatenate all chunks
    const totalLen = chunks.reduce((sum, c) => sum + c.length, 0);
    const result = new Float32Array(totalLen);
    let offset = 0;
    for (const chunk of chunks) {
      result.set(chunk, offset);
      offset += chunk.length;
    }
    return result;
  }, [getStream]);

  const stopMicrophone = useCallback(async () => {
    mediaStreamRef.current?.getTracks().forEach((track) => track.stop());
    mediaStreamRef.current = null;
    recorderRef.current?.disconnect();
    const context = audioCtxRef.current;
    if (context && context.state !== "closed") await context.close();
    audioCtxRef.current = null;
  }, []);

  // Record one clip: try native Rust cpal+VAD first (matches runtime DSP),
  // falling back to WebAudio getUserMedia if native wake stream is unavailable.
  const recordClipWithFallback = useCallback(async (signal: AbortSignal): Promise<Float32Array> => {
    try {
      const nativeSamples = await invoke<number[]>("record_enrollment_clip_native", { maxMs: 4500 });
      signal.throwIfAborted();
      return new Float32Array(nativeSamples);
    } catch (nativeErr) {
      const msg = String(nativeErr);
      if (!msg.includes("cpal_unavailable")) {
        throw nativeErr;
      }
      // Native wake stream not active — fall back to browser capture (with baton pause)
      return await withEnrollmentMicrophone(
        signal,
        () => invoke("pause_wakeword").catch(() => undefined),
        () => recordClip(signal),
        stopMicrophone,
        () => invoke("resume_wakeword").catch(() => undefined),
      );
    }
  }, [recordClip, stopMicrophone]);

  // Capture all 10 clips with immediate per-phrase SNR/clipping validation + retry
  const handleEnroll = useCallback(async () => {
    if (enrollmentRef.current) return;
    const controller = new AbortController();
    enrollmentRef.current = controller;
    const { signal } = controller;
    setEnrolling(true);
    setError(null);
    setSuccess(null);
    setRetryHint(null);
    setCurrentClip(0);
    setLiveLevel(0);

    let unlistenRms: (() => void) | undefined;
    try {
      const route = await invoke<EnrollmentMicRoute>("check_enrollment_mic_route").catch(() => null);
      if (mountedRef.current && route) setMicRoute(route);
      unlistenRms = await listen<number>("enrollment:rms", (ev) => {
        if (mountedRef.current) setLiveLevel(Math.max(0, Math.min(1, ev.payload)));
      });

      const collectedClips: Float32Array[] = [];
      for (let i = 0; i < NUM_CLIPS; i++) {
        signal.throwIfAborted();
        setCurrentClip(i + 1);
        setRetryHint(null);

        let acceptedClip: Float32Array | null = null;
        for (let attempt = 1; attempt <= MAX_RETRIES_PER_PHRASE; attempt++) {
          signal.throwIfAborted();
          for (let c = attempt === 1 ? 2 : 1; c > 0; c--) {
            setCountdown(c);
            await enrollmentDelay(800, signal);
          }
          setCountdown(0);
          setRecording(true);
          const candidate = await recordClipWithFallback(signal);
          setRecording(false);
          setLiveLevel(0);

          const report = await invoke<ClipQualityReport>("validate_enrollment_clip", {
            samples: Array.from(candidate),
          });
          if (report.ok) {
            acceptedClip = candidate;
            setRetryHint(null);
            break;
          }
          if (attempt < MAX_RETRIES_PER_PHRASE) {
            setRetryHint(`${qualityMessage(report.reason)} (retry ${attempt}/${MAX_RETRIES_PER_PHRASE - 1})`);
            await enrollmentDelay(600, signal);
          } else {
            throw new Error(`Phrase ${i + 1} failed quality check: ${qualityMessage(report.reason)}`);
          }
        }
        if (acceptedClip) {
          collectedClips.push(acceptedClip);
        }
        await enrollmentDelay(350, signal);
      }
      signal.throwIfAborted();
      await invoke("enroll_voice", {
        clips: collectedClips.map((clip) => Array.from(clip)),
        threshold: null,
      });
      if (mountedRef.current) {
        setSuccess("Profile enrolled with a threshold measured from five held-out calibration phrases. Live non-owner trials are still required.");
        await refreshStatus();
      }
    } catch (err) {
      if (mountedRef.current) setError(`Enrollment failed: ${err instanceof Error ? err.message : String(err)}`);
    } finally {
      unlistenRms?.();
      enrollmentRef.current = null;
      if (mountedRef.current) {
        setEnrolling(false);
        setRecording(false);
        setCountdown(0);
        setLiveLevel(0);
        setRetryHint(null);
      }
    }
  }, [recordClipWithFallback, refreshStatus]);

  // Delete profile
  const handleDelete = useCallback(async () => {
    try {
      await invoke("delete_voice_profile");
      setSuccess("Profile deleted. If Voice Lock was on, voice turns remain blocked until you re-enroll or turn it off in Command Hub.");
      await refreshStatus();
    } catch (err) {
      setError(`Failed to delete: ${err instanceof Error ? err.message : String(err)}`);
    }
  }, [refreshStatus]);

  // Abort waits/recording on navigation. The session's finally releases the baton.
  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      enrollmentRef.current?.abort(new Error("Enrollment cancelled"));
      mediaStreamRef.current?.getTracks().forEach((track) => track.stop());
    };
  }, []);

  return (
    <section className="setup-section">
      <h2>Voice Lock</h2>
      <p className="setup-hint">
        Record your voice so NEXUS can check who is speaking. The profile stays
        encrypted on this device. Keep Voice Lock off until the live owner and
        non-owner trials are complete. Record “Nexus”, “Hey Nexus”, and “OK Nexus”
        as prompted. Wake listening is paused throughout enrollment.
      </p>

      {micRoute?.bluetooth_warning && (
        <div className="setup-error">
          Bluetooth headset detected ({micRoute.device_name}). Narrowband Bluetooth SCO audio reduces speaker accuracy — switch to your built-in or USB mic if possible.
        </div>
      )}
      {retryHint && <div className="setup-error">{retryHint}</div>}
      {error && <div className="setup-error">{error}</div>}
      {success && <div className="setup-saved">{success}</div>}

      {/* Status display */}
      {status && (
        <div className="voice-status">
          {status.enrolled ? (
            <div className="voice-status-enrolled">
              <span className="setup-badge setup-badge--ok">
                Profile enrolled ({status.num_clips} clips)
              </span>
              <button
                className="setup-btn setup-btn--small setup-btn--danger"
                onClick={handleDelete}
                disabled={enrolling}
              >
                Delete Profile
              </button>
            </div>
          ) : (
            <span className="setup-badge setup-badge--warn">
              No valid voice profile enrolled
            </span>
          )}
        </div>
      )}

      {/* Enrollment UI */}
      {enrolling && (
        <div className="voice-enroll-progress">
          <div className="voice-enroll-clip">
            Clip {currentClip} of {NUM_CLIPS} — {currentClip <= 5 ? "enrollment" : "held-out calibration"}
          </div>
          {countdown > 0 ? (
            <div className="voice-enroll-countdown">
              Get ready... {countdown}
            </div>
          ) : recording ? (
            <div className="voice-enroll-recording">
              🎙️ Say “{ENROLLMENT_PHRASES[currentClip - 1]}” now{currentClip >= 8 ? " (from a slightly farther distance)" : ""}!
              <div className="voice-enroll-bar" style={{ marginTop: 6, height: 6 }}>
                <div
                  className="voice-enroll-bar-fill"
                  style={{ width: `${Math.round(liveLevel * 100)}%`, transition: "width 60ms linear" }}
                />
              </div>
            </div>
          ) : (
            <div className="voice-enroll-wait">Processing...</div>
          )}
          {/* Progress bar */}
          <div className="voice-enroll-bar">
            <div
              className="voice-enroll-bar-fill"
              style={{ width: `${(currentClip / NUM_CLIPS) * 100}%` }}
            />
          </div>
        </div>
      )}

      {/* Enroll button */}
      {!enrolling && (
        <button
          className="setup-btn"
          onClick={handleEnroll}
          disabled={enrolling}
        >
          {status?.enrolled ? "Re-enroll Voice" : "Enroll Voice"}
        </button>
      )}
    </section>
  );
}
