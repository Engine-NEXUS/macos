import { useState, type ReactNode } from "react";
import { initialOf, type HubAccount, type UsageStats } from "./hubModel";

export type HubPage = "home" | "keys" | "features" | "memory" | "actions" | "alerts" | "device-links" | "activity" | "audio" | "display" | "connections" | "advanced" | "appearance";

interface AccountsApi {
  accounts: HubAccount[];
  googleNeedsSignin?: boolean;
  /** Emails that need the sign-in; when empty and googleNeedsSignin is true, every Google row is marked (older status). */
  googleSigninAccounts?: string[];
  busy: string | null;
  error: string | null;
  dismissError: () => void;
  addGoogle: () => void;
  addGithub: () => void;
  makePrimary: (email: string) => void;
  remove: (a: HubAccount) => void;
}

interface Props {
  acc: AccountsApi;
  insights: { keyCount: number | null; usage: UsageStats | null; mcp: number | null };
  themeMode: "light" | "dark";
  onTheme: (m: "light" | "dark") => void;
  onOpen: (p: HubPage) => void;
}

const Svg = ({ children }: { children: ReactNode }) => (
  <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    {children}
  </svg>
);

const ICONS = {
  key: (
    <Svg>
      <circle cx="8" cy="15" r="4" />
      <path d="M11 12l9-9M16 7l3 3" />
    </Svg>
  ),
  orb: (
    <Svg>
      <circle cx="12" cy="12" r="8" />
      <circle cx="12" cy="12" r="3" />
    </Svg>
  ),
  audio: (
    <Svg>
      <path d="M4 10v4h4l5 4V6L8 10H4z" />
      <path d="M16 9a4 4 0 010 6M18.5 6.5a8 8 0 010 11" />
    </Svg>
  ),
  display: (
    <Svg>
      <rect x="3" y="4" width="18" height="12" rx="2" />
      <path d="M8 20h8M12 16v4" />
    </Svg>
  ),
  plug: (
    <Svg>
      <path d="M9 3v5M15 3v5M6 8h12v3a6 6 0 01-12 0V8zM12 17v4" />
    </Svg>
  ),
  theme: (
    <Svg>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
    </Svg>
  ),
  advanced: (
    <Svg>
      <path d="M4 7h10M18 7h2M4 17h2M10 17h10" />
      <circle cx="16" cy="7" r="2" />
      <circle cx="8" cy="17" r="2" />
    </Svg>
  ),
  chart: (
    <Svg>
      <path d="M4 20V10M10 20V4M16 20v-7M22 20H2" />
    </Svg>
  ),
  vault: (
    <Svg>
      <ellipse cx="12" cy="6" rx="7" ry="3" />
      <path d="M5 6v6c0 1.7 3.1 3 7 3s7-1.3 7-3V6M5 12v6c0 1.7 3.1 3 7 3s7-1.3 7-3v-6" />
    </Svg>
  ),
  shield: (
    <Svg>
      <path d="M12 3l7 3v5c0 4.5-3 8-7 10-4-2-7-5.5-7-10V6l7-3z" />
      <path d="M9 12l2 2 4-4" />
    </Svg>
  ),
  clock: (
    <Svg>
      <circle cx="12" cy="12" r="8" />
      <path d="M12 7v5l3 2" />
    </Svg>
  ),
  bell: (
    <Svg>
      <path d="M18 8A6 6 0 006 8c0 7-3 9-3 9h18s-3-2-3-9" />
      <path d="M13.73 21a2 2 0 01-3.46 0" />
    </Svg>
  ),
};

function Avatar({ a, size }: { a: HubAccount; size: number }) {
  const [broken, setBroken] = useState(false);
  const cls = `hx-avatar hx-avatar--${size}`;
  if (a.picture && !broken) {
    return <img className={cls} src={a.picture} alt="" referrerPolicy="no-referrer" onError={() => setBroken(true)} />;
  }
  return (
    <div className={`${cls} hx-avatar--fallback`} aria-hidden="true">
      {initialOf(a)}
    </div>
  );
}

function Row({ icon, title, sub, onClick, right }: { icon: ReactNode; title: string; sub: string; onClick?: () => void; right?: ReactNode }) {
  return (
    <div
      className={`hx-row ${onClick ? "hx-row--tap" : ""}`}
      onClick={onClick}
      role={onClick ? "button" : undefined}
      tabIndex={onClick ? 0 : undefined}
      onKeyDown={onClick ? (e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), onClick()) : undefined}
    >
      <span className="hx-row-icon">{icon}</span>
      <span className="hx-row-text">
        <span className="hx-row-title">{title}</span>
        <span className="hx-row-sub">{sub}</span>
      </span>
      {right ?? (
        <svg className="hx-chevron" width="7" height="12" viewBox="0 0 7 12" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
          <path d="M1 1l5 5-5 5" />
        </svg>
      )}
    </div>
  );
}

/** Profile-style home: accounts card, insights card, grouped rows. */
export function HubHome({ acc, insights: _insights, themeMode, onTheme: _onTheme, onOpen }: Props) {
  const [confirm, setConfirm] = useState<string | null>(null);
  const hasGithub = acc.accounts.some((a) => a.provider === "github");

  return (
    <div className="hx-page">
      {acc.error && (
        <div className="hx-error" onClick={acc.dismissError} role="alert">
          {acc.error}
        </div>
      )}

      {/* ── Accounts ── */}
      <div className="hx-card hx-accounts">
        {acc.accounts.length === 0 && (
          <div className="hx-empty">No account connected. Add one to use Gmail, Calendar and GitHub features.</div>
        )}
        {acc.accounts.map((a) => {
          const key = `${a.provider}:${a.id}`;
          return (
            <div className="hx-account" key={key}>
              <Avatar a={a} size={44} />
              <div
                className={`hx-account-meta ${a.provider === "google" && !a.primary ? "hx-account-meta--tap" : ""}`}
                onClick={() => {
                  if (a.provider === "google" && !a.primary) acc.makePrimary(a.id);
                }}
                title={a.provider === "google" && !a.primary ? "Tap to make primary" : undefined}
              >
                <div className="hx-account-name">
                  {a.name}
                  {a.primary && <span className="hx-badge">Primary</span>}
                  <span className="hx-provider">{a.provider === "google" ? "Google" : "GitHub"}</span>
                  {needsSignin(acc, a) && (
                    <span className="hx-badge" style={{ background: "rgba(239, 68, 68, 0.15)", color: "#ef4444", marginLeft: 4 }}>
                      Needs Sign-In
                    </span>
                  )}
                </div>
                <div className="hx-account-handle">{a.handle}</div>
              </div>
              {needsSignin(acc, a) && confirm !== key && (
                <button
                  className="hx-btn hx-btn--tiny"
                  style={{ marginRight: 8, background: "color-mix(in srgb, var(--ui-accent-solid) 15%, transparent)", color: "var(--nx-accent-blue)", border: "1px solid var(--nx-accent-blue)", whiteSpace: "nowrap" }}
                  disabled={acc.busy !== null}
                  onClick={(e) => {
                    e.stopPropagation();
                    acc.addGoogle();
                  }}
                >
                  {acc.busy === "add-google" ? "Signing in…" : "Re-authenticate"}
                </button>
              )}
              {confirm === key ? (
                <div className="hx-confirm-inline">
                  <button className="hx-btn hx-btn--tiny" onClick={() => setConfirm(null)}>
                    Keep
                  </button>
                  <button
                    className="hx-btn hx-btn--tiny hx-btn--danger"
                    disabled={acc.busy !== null}
                    onClick={() => {
                      setConfirm(null);
                      acc.remove(a);
                    }}
                  >
                    Remove
                  </button>
                </div>
              ) : (
                <button className="hx-icon-btn" title={`Remove ${a.handle} from NEXUS`} onClick={() => setConfirm(key)} aria-label="Remove account">
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
                    <path d="M18 6L6 18M6 6l12 12" />
                  </svg>
                </button>
              )}
            </div>
          );
        })}
        <div className="hx-divider" />
        <div className="hx-add">
          <button className="hx-link" disabled={acc.busy !== null} onClick={acc.addGoogle}>
            {acc.busy === "add-google" ? "Signing in…" : "+ Add Google account"}
          </button>
          {!hasGithub && (
            <button className="hx-link" disabled={acc.busy !== null} onClick={acc.addGithub}>
              {acc.busy === "add-github" ? "Waiting…" : "+ Add GitHub"}
            </button>
          )}
        </div>
      </div>

      {/* ── Settings Navigation ── */}
      {/* Groups are layout-neutral on Windows (display: contents) and a grouped inset list on macOS (hub.css). */}
      <div className="hx-group">
        <Row icon={ICONS.advanced} title="Features" sub="Switch every feature on or off" onClick={() => onOpen("features")} />
        <Row icon={ICONS.key} title="API Keys & Models" sub="Groq, Gemini & Providers" onClick={() => onOpen("keys")} />
        <Row icon={ICONS.vault} title="Memory Core" sub="Vault & Cloud Recall" onClick={() => onOpen("memory")} />
        <Row icon={ICONS.shield} title="Actions & Permissions" sub="Safety & Boundaries" onClick={() => onOpen("actions")} />
      </div>
      <div className="hx-group">
        <Row icon={ICONS.bell} title="Alerts & History" sub="Notification Center & Controls" onClick={() => onOpen("alerts")} />
        <Row icon={ICONS.plug} title="Device Links" sub="Laptop Mesh" onClick={() => onOpen("device-links")} />
        <Row icon={ICONS.clock} title="Activity Manager" sub="Daily and weekly app usage" onClick={() => onOpen("activity")} />
      </div>
      <div className="hx-group">
        <Row icon={ICONS.orb} title="Orb Designs" sub="What the orb shows" onClick={() => onOpen("display")} />
        <Row icon={ICONS.audio} title="Audio & Personas" sub="Voices & Earcons" onClick={() => onOpen("audio")} />
        <Row icon={ICONS.display} title="Display & Position" sub="Notch & Aura" onClick={() => onOpen("display")} />
        <Row
          icon={ICONS.theme}
          title="Appearance"
          sub={themeMode === "dark" ? "Pitch Dark · Themes & FX" : "Pure White · Themes & FX"}
          onClick={() => onOpen("appearance")}
        />
      </div>
      <div className="hx-group">
        <Row icon={ICONS.plug} title="MCP Integrations" sub="Tools & Bridges" onClick={() => onOpen("connections")} />
        <Row icon={ICONS.advanced} title="Advanced" sub="Diagnostics & Auth" onClick={() => onOpen("advanced")} />
      </div>
    </div>
  );
}

/** Does this account row need the Google sign-in? Only the account that failed is marked. */
export function needsSignin(acc: Pick<AccountsApi, "googleNeedsSignin" | "googleSigninAccounts">, a: HubAccount): boolean {
  if (a.provider !== "google" || !acc.googleNeedsSignin) return false;
  const list = acc.googleSigninAccounts ?? [];
  if (list.length === 0) return true;
  return list.includes(String(a.id).toLowerCase());
}
