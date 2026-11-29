import type { OrbDesign } from "../avatar/dotted/resolveOrb";

/**
 * What the onboarding tour teaches: every user-facing NEXUS feature, the phrases that trigger it and what it
 * needs first. `beta` follows docs/testing/feature-readiness-2026-11-03.md: level 3 (partial / known defect)
 * and unscored features are Beta; level 2 (works, not yet proven live) is not tagged. Update both together.
 * `design` is the orb shape the tour shows for the chapter (the same vocabulary the stage orb uses).
 */
export interface FeatureChapter {
  id: string;
  title: string;
  /** One line, butler register: what NEXUS does for you. */
  line: string;
  phrases: string[];
  /** What must be set up first; omitted when it works out of the box. */
  needs?: string;
  beta?: boolean;
  developer?: boolean;
  design: OrbDesign;
}

export const FEATURE_CHAPTERS: FeatureChapter[] = [
  {
    id: "apps", title: "Apps and the web", design: "working",
    line: "I open, close and switch your apps, and search the web for you.",
    phrases: ["open Chrome", "close Spotify", "search for cats", "always open YouTube in the browser"],
  },
  {
    id: "music", title: "Music", design: "composing",
    line: "I play, pause and skip your music.",
    phrases: ["play Bohemian Rhapsody on Spotify", "pause", "next song"],
    needs: "The Spotify app installed.",
  },
  {
    id: "maps", title: "Directions and places", design: "searching",
    line: "I find places and give turn-by-turn directions.",
    phrases: ["directions to work", "nearest pharmacy", "make it walking", "remind me to leave for the airport at 5 pm"],
  },
  {
    id: "reminders", title: "Reminders and timers", design: "breathing", beta: true,
    line: "I remind you at the right moment.",
    phrases: ["remind me to call mom at 5 pm", "set a timer for 10 minutes"],
  },
  {
    id: "dictation", title: "Typing for you", design: "shaping", beta: true,
    line: "I type what you say into whatever is in front of you.",
    phrases: ["start dictation", "type what I say", "take a letter"],
  },
  {
    id: "files", title: "Files", design: "square",
    line: "I tidy files. Anything I delete goes to quarantine, so you can undo it.",
    phrases: ["delete the PDFs in Downloads", "undo that"],
    needs: "Choose the folders I may touch: Command Hub → Actions & Permissions.",
  },
  {
    id: "screen", title: "Your screen", design: "searching",
    line: "I look at your screen and talk you through it.",
    phrases: ["analyse my screen", "analyse this and add section 2 to my timetable"],
    needs: "A free Gemini key. Screenshots are sent to Google.",
  },
  {
    id: "ghost", title: "Ghost mode", design: "connecting", beta: true,
    line: "I drive the keyboard and mouse while you talk.",
    phrases: ["ghost mode", "click the third option", "press enter", "exit ghost mode"],
    needs: "A Gemini key for clicking on what I see.",
  },
  {
    id: "hand", title: "Hand mode", design: "triangle", beta: true,
    line: "Point with your hand and I move the cursor.",
    phrases: ["hand mode", "exit hand mode"],
    needs: "A camera. Arm it with palm, fist, palm, fist. Frames never leave this computer.",
  },
  {
    id: "messages", title: "WhatsApp", design: "connecting", beta: true,
    line: "I send WhatsApp messages for you, and always ask before sending.",
    phrases: ["send mom a WhatsApp message saying I'll be late"],
    needs: "Pair WhatsApp once: Command Hub → MCP.",
  },
  {
    id: "memory", title: "Memory", design: "weaving", beta: true,
    line: "I remember what matters to you, encrypted on this computer.",
    phrases: ["what do you remember about me", "where did I leave off", "forget my birthday"],
  },
  {
    id: "google", title: "Mail and calendar", design: "connecting",
    line: "I watch for important mail and manage your calendar.",
    phrases: ["any important emails", "what's on my calendar today", "add dentist to my calendar tomorrow at 5 pm"],
    needs: "Your own Google sign-in: Command Hub → Advanced → Add Account.",
  },
  {
    id: "shopping", title: "Food and shopping", design: "working", beta: true,
    line: "I search Amazon and order food from Swiggy.",
    phrases: ["search for Sony headphones on Amazon", "order pizza from Domino's"],
    needs: "Sign in to each service: Command Hub → MCP.",
  },
  {
    id: "alerts", title: "Alerts", design: "breathing", beta: true,
    line: "I tell you what you missed, and stay quiet when you ask.",
    phrases: ["what did I miss", "open the last alert", "mute alerts from GitHub"],
  },
  {
    id: "power", title: "Power", design: "square",
    line: "I shut down, restart, sleep or lock, and always ask first.",
    phrases: ["shut down my laptop", "lock", "good night"],
  },
  {
    id: "github", title: "GitHub", design: "solving", developer: true,
    line: "I review pull requests and run repo commands by voice.",
    phrases: ["list PRs in owner/repo", "analyse PR 23 in owner/repo", "open GitHub dashboard"],
    needs: "Connect GitHub (an earlier step, or Command Hub → Advanced).",
  },
  {
    id: "agents", title: "Coding agents", design: "solving", developer: true, beta: true,
    line: "I watch Claude, Codex and the others, and tell you when they finish.",
    phrases: ["track all agents and tell me when they're done", "hook up Claude"],
  },
  {
    id: "reverse", title: "Reverse engineer", design: "searching", developer: true,
    line: "I tell you what a website is built with.",
    phrases: ["reverse engineer nextjs.org"],
  },
  {
    id: "architect", title: "Architecture mapper", design: "connecting", developer: true,
    line: "I draw a map of a repository's structure.",
    phrases: ["open architecture mapper"],
  },
];
