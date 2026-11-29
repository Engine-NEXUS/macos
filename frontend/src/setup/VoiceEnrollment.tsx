import { ENROLLMENT_PHRASES } from "./enrollmentSession";
import { NUM_CLIPS, useVoiceEnrollment } from "./useVoiceEnrollment";

/**
 * Voice Enrollment card (Command Hub → Audio). The session logic lives in `useVoiceEnrollment`, which the
 * onboarding voice-training step shares. The voice profile is stored locally and never leaves the device;
 * Voice Lock remains off until the user enables it after enrollment.
 */
export function VoiceEnrollment({ onStatusChange }: { onStatusChange?: (enrolled: boolean) => void } = {}) {
  const {
    status, enrolling, currentClip, recording, countdown, liveLevel, micRoute, retryHint, error, success,
    start, remove,
  } = useVoiceEnrollment(onStatusChange);

  return (
    <section className="setup-section">
      <h2>Voice Lock</h2>
      <p className="setup-hint">
        Record your voice so NEXUS can check who is speaking. The profile stays
        encrypted on this device. Keep Voice Lock off until the live owner and
        non-owner trials are complete. Read each sentence as prompted.
        Wake listening is paused throughout enrollment.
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
                onClick={remove}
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
          onClick={start}
          disabled={enrolling}
        >
          {status?.enrolled ? "Re-enroll Voice" : "Enroll Voice"}
        </button>
      )}
    </section>
  );
}
