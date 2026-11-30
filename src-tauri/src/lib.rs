//! NEXUS — Tauri v2 main process.
//!
//! Wires up: window manager (click-through), global hotkey, autostart, tray,
//! wake-word engine, the WSS network bridge, deep-link (OAuth redirects),
//! and window positioning (bottom-center sidebar).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// `--features mock-wake` compiles the wake-word engine out, so everything only that engine uses is unused by design.
// The default and shipped builds (and the dead-code ratchet, which runs without this feature) are unaffected.
#![cfg_attr(
    feature = "mock-wake",
    expect(dead_code, reason = "mock-wake compiles the wake-word engine out; the code only it uses is unused")
)]

mod window_manager;
// Smart Turn end-of-turn model — standalone prototype, not yet wired into capture.
#[allow(dead_code)]
pub(crate) mod turn_detect;
pub(crate) mod turn_complete;
pub(crate) mod turn_continue;
pub(crate) mod turn_pending;
pub(crate) mod barge_gate;
pub(crate) mod barge_classify;
// Silero VAD (Handy-derived) — used by the STT capture loop when "vadSilero" is on.
pub(crate) mod vad;
// Phase 8: directed-speech gate for open-mic (ghost hot-mic) turns
pub(crate) mod directed;
// Phase 9: when proactive alerts may speak (breakpoints, urgency, meeting policy)
pub(crate) mod proactive_policy;
// Feature 151: event keys — deterministic identity for the notification cooldown brain
pub(crate) mod notify;
pub(crate) mod notify_brain;
pub(crate) mod notify_event;
pub(crate) mod notify_links;
pub(crate) mod notify_hub;
pub(crate) mod coderabbit_review;
pub(crate) mod coderabbit_phrases;
pub(crate) mod ai_review;
pub(crate) mod background_tasks;
pub(crate) mod notify_activation;
pub(crate) mod notify_native;
pub(crate) mod notify_open;
pub(crate) mod notify_toast;
pub(crate) mod notify_selftest;
pub(crate) mod work_area;
pub(crate) mod github_repo_index;
pub(crate) mod screen_context;
mod device_grounding;
pub(crate) mod foreground_review;
pub(crate) mod rea_browser;
pub(crate) mod usage_counter;
pub(crate) mod api_keys;
pub(crate) mod brand_logo;
pub(crate) mod github_profile;
pub(crate) mod screen_tour;
pub(crate) mod site_probe;
pub(crate) mod render_proxy;
pub(crate) mod site_render;
pub mod site_eval;
pub(crate) mod reverse_scroll;
pub(crate) mod scan_window;
pub(crate) mod sidebar_keys;
pub(crate) mod app_probe;
pub(crate) mod reverse_engineer;
// Kokoro-82M local TTS (replaces Piper) — see docs/research/jarvis-landscape/09
pub(crate) mod tts_kokoro;
#[cfg(not(target_os = "linux"))]
mod hotkey;
// wakeword-oww (default): openWakeWord via tract-onnx (pure Rust, no C++ deps)
#[cfg(feature = "wakeword-oww")]
mod wakeword_oww;
#[cfg(feature = "wakeword-oww")]
mod wakeword {
    pub use crate::wakeword_oww::*;
}
// Offline wake-word replay harness (dev tool `wake_replay`, `nexus wake replay`).
#[cfg(all(feature = "wakeword-oww", not(feature = "mock-wake")))]
pub mod wake_eval;
// Offline wake/STT accuracy evaluation (drives the real engine + filter + parser;
// used by examples/wake_eval.rs and examples/stt_eval.rs — never by the app itself).
#[cfg(all(feature = "wakeword-oww", not(feature = "mock-wake")))]
pub mod voice_eval;
// Phase D: Speaker verification module (voice profile enrollment + cosine similarity)
pub(crate) mod speaker_encoder;
pub(crate) mod voice_profile;
pub(crate) mod capture_audit;
pub(crate) mod acoustic_profile;
mod network;
mod tray;
pub(crate) mod commands;
mod command_executor;
mod app_registry;
pub(crate) mod sound_match;
pub(crate) mod app_web_pref;
pub(crate) mod action_kernel;
pub(crate) mod action_receipt;
pub(crate) mod wake_names;
pub(crate) mod wake_dsp;
pub mod intent_parser;
mod nlu_client;
mod nlu_local;
mod admin_config;
mod admin_privilege;
mod device_activity;
mod activity_sites;
#[cfg(feature = "admin-brain")]
mod brain_client;
#[cfg(feature = "admin-brain")]
mod brain_monitor;
#[cfg(feature = "admin-brain")]
mod lazy_brain;
mod lazy_stt;
mod stt;
mod stt_diagnostics;
pub mod stt_groq;
pub(crate) mod stt_deepgram;
mod stt_learning;
mod stt_stream;
mod tts;
mod speech_sync;
mod wake_cue;
pub mod tts_edge;
mod tts_network;
mod contacts_book;
mod tts_cache_disk;
mod tts_health;
mod tts_system;
mod tts_wav;
pub(crate) mod tts_swap;
pub(crate) mod voice_catalog;
#[cfg(test)]
mod tts_bench;
mod pipeline_bench;
mod volume;
mod keep_awake;
pub(crate) mod focus_mode;
pub(crate) mod focus_throttle;
mod agent_watch;
// Phase D: Speaker verification is now wired via voice_profile module.
// The OWW engine uses the existing embedding_model.onnx for speaker embeddings.
mod meeting_detect;
mod mic_permissions;
mod mpris;
pub(crate) mod media_player;
mod architect;
mod browser_url;
mod symbol_extractor;
mod dyn_windows;
mod diagnostics;
pub(crate) mod orchestrator;
pub mod github_cmd;
pub(crate) mod github_data;
pub(crate) mod live;
pub(crate) mod router;
pub(crate) mod mcp_client;
mod coderabbit;
pub(crate) mod auth_vault;
pub(crate) mod identity_state;
pub(crate) mod worker_auth;
pub(crate) mod boot;
pub(crate) mod ghostwriter;
pub(crate) mod app_dirs;

#[cfg(target_os = "macos")]
pub(crate) mod screen_capture_mac;
// Frontmost app on macOS (lsappinfo + System Events). Pure parsers are compiled in tests on every OS.
#[cfg(any(target_os = "macos", test))]
pub(crate) mod macos_foreground;
// macOS Accessibility reading for screen grounding (the macOS side of UI Automation in screen.rs). Pure parts are
// compiled in tests on every OS.
#[cfg(any(target_os = "macos", test))]
pub(crate) mod ax_mac;
// macOS privacy permissions for the screen features (Accessibility, Screen Recording) and their spoken guidance.
#[cfg(target_os = "macos")]
pub(crate) mod mac_permissions;
#[cfg(any(target_os = "macos", test))]
pub(crate) mod mac_interpreters;

pub mod screen;
pub mod shortcuts;
pub(crate) mod telegram;
pub(crate) mod command_center;
pub(crate) mod flows;
pub(crate) mod ghost_center;
pub(crate) mod desktop_control;
pub(crate) mod desktop_choices;
#[cfg(target_os = "windows")]
pub(crate) mod desktop_native;
pub(crate) mod ghost_learning;
pub(crate) mod nlu_update;
pub(crate) mod power;
pub(crate) mod power_cmd;
pub(crate) mod watch_power;
pub(crate) mod power_plan;
pub(crate) mod agent_hooks;
// The verdict engine, the observer and the watch runner (doc 142 W2/W3/W5).
pub(crate) mod session_verdict;
pub(crate) mod agent_followup;
pub(crate) mod session_observer;
pub(crate) mod watch_runner;
pub(crate) mod battery_guard;
pub(crate) mod stt_model;
#[cfg(debug_assertions)]
pub(crate) mod debug_mic;
pub(crate) mod agent_tracker;
pub(crate) mod agent_outcomes;
pub(crate) mod agent_attention;
pub(crate) mod agent_lifecycle;
pub(crate) mod agent_lifecycle_runtime;
#[cfg(target_os = "windows")]
mod power_thread;
// Agent Island: monitor (sessions, approvals, screen hold), the hover window, and the approval reply contract
pub(crate) mod agent_autohook;
pub(crate) mod agent_monitor;
pub(crate) mod agent_island;
pub(crate) mod agent_watching;
pub(crate) mod agent_approval_reply;
pub(crate) mod repo_review;
pub(crate) mod pr_screen;
pub(crate) mod early_hello;
pub(crate) mod locked_probe;
pub(crate) mod early_orb;
pub(crate) mod howto;
pub(crate) mod email_brief;
pub(crate) mod repo_hint;
pub(crate) mod panel_layout;
pub(crate) mod maps_panel;
pub(crate) mod location;
pub(crate) mod no_window;
pub(crate) mod fares;
pub(crate) mod directions;
pub(crate) mod open_routing;
pub(crate) mod reminder;
pub(crate) mod voice_reminders;
pub(crate) mod quiet;
pub(crate) mod place_card;
pub(crate) mod power_close;
pub(crate) mod window_tile;
pub(crate) mod latency;
#[cfg(test)]
mod luminance_probe;
pub(crate) mod coder;
pub(crate) mod dictation;
pub(crate) mod dictation_text;
pub(crate) mod hand;
pub(crate) mod mode_intent;
// ── Phase B–D modules (recovered after a stale lib.rs rewrite) ──────────
mod agent_specs;
mod conversation;
mod browser_center;
pub(crate) mod center;
pub(crate) mod diary;
pub(crate) mod ghost;
pub(crate) mod google;
mod improve;
pub(crate) mod memcore;
pub(crate) mod memory;
pub(crate) mod persona;
mod missed_intent_logger;
mod pii_filter;
pub(crate) mod stage;
mod system_center;
mod vision;
mod webhook;
mod youtube_center;
// Windows.Media.Ocr — zero-RAM local screen text extraction (Feature 86).
#[cfg(target_os = "windows")]
pub(crate) mod ocr;
// macOS: Vision-framework OCR with the same functions, so `crate::ocr::…` callers work on both.
#[cfg(target_os = "macos")]
#[path = "ocr_mac.rs"]
pub(crate) mod ocr;
// Animation calibration (drag + scroll-wheel placement designer).
pub(crate) mod calibration;
#[cfg(target_os = "windows")]
mod dwm_corners;
#[cfg(target_os = "windows")]
mod sidebar_backdrop;
pub(crate) mod live_glass;

use tauri::{Emitter, Listener, Manager};
#[cfg(not(target_os = "windows"))]
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_deep_link::DeepLinkExt;
use tracing_subscriber::EnvFilter;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

/// Shared app state held across async tasks.
pub struct AppState {
    pub events: tauri::AppHandle,
}

// ─── WebView2 stale profile cleanup (Windows) ─────────────────────────────
//
// See the comment in run() for why this is a separate function called
// BEFORE tauri::Builder::default().
#[cfg(target_os = "windows")]
fn cleanup_webview2_profile() {
    // The WebView2 data directory is at %LOCALAPPDATA%\<identifier>\EBWebView.
    // The identifier is "com.nexus.assistant" (from tauri.conf.json).
    let local_appdata = match std::env::var("LOCALAPPDATA") {
        Ok(v) => v,
        Err(_) => return,
    };
    let base = std::path::PathBuf::from(&local_appdata).join(crate::app_dirs::APP_ID);
    let webview_dir = base.join("EBWebView");

    // Reset only when the build type changed (dev <-> release). Doing it on every start
    // (a PowerShell + WMI query, then deleting the profile) cost seconds at logon and made
    // WebView2 rebuild a brand-new profile each time; see boot.rs.
    let marker = base.join("webview_mode");
    let recorded = std::fs::read_to_string(&marker).ok();
    let mode = crate::boot::webview_mode_now();
    if webview_dir.exists() && crate::boot::needs_profile_reset(recorded.as_deref(), mode) {
        tracing::info!("webview2: build type changed ({:?} -> {mode}), resetting profile", recorded);
        reset_webview2_profile(&webview_dir);
    }
    if recorded.as_deref().map(str::trim) != Some(mode) {
        let _ = std::fs::create_dir_all(&base);
        let _ = std::fs::write(&marker, mode);
    }
}

/// Kill orphaned WebView2 processes of a previous instance and delete (or, if locked,
/// rename) the profile directory.
#[cfg(target_os = "windows")]
fn reset_webview2_profile(webview_dir: &std::path::Path) {
    let webview_dir = webview_dir.to_path_buf();

    // Step 1: Kill orphaned msedgewebview2.exe processes from a PREVIOUS
    // NEXUS instance. These processes reference our EBWebView directory
    // (--user-data-dir=...com.nexus.assistant\EBWebView) and hold file
    // locks that prevent deletion. The CURRENT instance hasn't created
    // any WebView2 processes yet (we're before the Tauri builder), so
    // any such process MUST be an orphan from a previous run.
    //
    // We use `taskkill /F /FI` with a window-title filter won't work, so
    // we use PowerShell to find processes by command-line match and kill
    // them. This is the most reliable approach on Windows.
    let ps_script = r#"
        $target = $env:NEXUS_WEBVIEW_TARGET
        $procs = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" |
            Where-Object { $_.CommandLine -like "*$target*" }
        if ($procs) {
            $procs | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
            Start-Sleep -Milliseconds 500
            Write-Output "KILLED:$($procs.Count)"
        } else {
            Write-Output "NONE"
        }
        "#;

    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
        .env("NEXUS_WEBVIEW_TARGET", format!("{}\\EBWebView", crate::app_dirs::APP_ID))
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output();

    // Step 2: Attempt to delete the EBWebView directory. Retry up to 3
    // times with 200ms between attempts — the killed processes may take
    // a moment to release their file handles.
    for attempt in 1..=3u8 {
        match std::fs::remove_dir_all(&webview_dir) {
            Ok(()) => {
                tracing::info!("cleared WebView2 profile (attempt {}): {}", attempt, webview_dir.display());
                return;
            }
            Err(e) if e.raw_os_error() == Some(32) => {
                // os error 32 = sharing violation (files still locked)
                tracing::debug!("WebView2 cleanup attempt {} failed (locked): {}", attempt, e);
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            Err(e) if e.raw_os_error() == Some(2) => {
                // os error 2 = not found (another thread already deleted it)
                return;
            }
            Err(e) => {
                tracing::warn!("WebView2 cleanup error (attempt {}): {}", attempt, e);
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }
    }

    // Step 3: If deletion still fails (stubborn locks), rename the
    // directory instead. WebView2 will create a fresh one, and the
    // stale rename target can be cleaned up by the OS or a future run.
    let stale_dir = webview_dir.with_extension("stale");
    // Remove any previous stale dir first
    let _ = std::fs::remove_dir_all(&stale_dir);
    match std::fs::rename(&webview_dir, &stale_dir) {
        Ok(()) => {
            tracing::info!(
                "WebView2 profile locked — renamed to stale: {} → {}",
                webview_dir.display(),
                stale_dir.display()
            );
        }
        Err(e) => {
            tracing::error!(
                "WebView2 profile cleanup FAILED — could not delete or rename {}: {e}",
                webview_dir.display()
            );
            tracing::error!(
                "This will likely cause 'localhost refused to connect' on this launch."
            );
        }
    }
}

/// True when this process has no usable standard output (a release build started at logon has no console).
#[cfg(target_os = "windows")]
fn no_stdout() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n: u32) -> isize;
    }
    // SAFETY: plain kernel32 query; STD_OUTPUT_HANDLE is (DWORD)-11.
    let h = unsafe { GetStdHandle(0xFFFF_FFF5) };
    h == 0 || h == -1
}

/// Point this process's standard output and error at the log file (Windows, no console).
#[cfg(target_os = "windows")]
fn redirect_std_to(file: &std::fs::File) {
    use std::os::windows::io::IntoRawHandle;
    #[link(name = "kernel32")]
    extern "system" {
        fn SetStdHandle(id: u32, handle: isize) -> i32;
    }
    for id in [0xFFFF_FFF5u32 /* STD_OUTPUT_HANDLE */, 0xFFFF_FFF4u32 /* STD_ERROR_HANDLE */] {
        if let Ok(dup) = file.try_clone() {
            // SAFETY: the duplicated handle is leaked on purpose: it must stay valid for the life of the process.
            unsafe {
                SetStdHandle(id, dup.into_raw_handle() as isize);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn log_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join(crate::app_dirs::APP_ID).join("logs"))
}

#[cfg(target_os = "macos")]
fn log_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Library").join("Logs").join("NEXUS"))
}

/// macOS: an app started from Finder, the Dock or at login has its standard output on /dev/null.
#[cfg(target_os = "macos")]
fn no_stdout() -> bool {
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    match (std::fs::metadata("/dev/fd/1"), std::fs::metadata("/dev/null")) {
        (Ok(out), Ok(null)) => out.file_type().is_char_device() && out.rdev() == null.rdev(),
        (Err(_), _) => true,
        _ => false,
    }
}

/// Point standard output and error at the log file (macOS, no console), so `println!` lines land there too.
#[cfg(target_os = "macos")]
fn redirect_std_to(file: &std::fs::File) {
    use std::os::fd::AsRawFd;
    extern "C" {
        fn dup2(src: i32, dst: i32) -> i32;
    }
    // SAFETY: dup2 only duplicates an open descriptor onto 1 and 2; the copies stay valid after `file` is dropped.
    unsafe {
        dup2(file.as_raw_fd(), 1);
        dup2(file.as_raw_fd(), 2);
    }
}

#[cfg(all(test, target_os = "macos"))]
mod mac_log_tests {
    #[test]
    fn the_log_file_lives_in_library_logs_and_a_test_run_has_a_console() {
        let dir = super::log_dir().expect("HOME is set");
        assert!(dir.ends_with("Library/Logs/NEXUS"), "{}", dir.display());
        assert!(!super::no_stdout(), "cargo test captures stdout through a pipe, not /dev/null");
    }
}

/// Logs go to the console/redirect when there is one (`nexus start`, development) and to a file otherwise, so a logon
/// start with no console can still be diagnosed: `%APPDATA%/com.nexus.assistant/logs/nexus.log` on Windows,
/// `~/Library/Logs/NEXUS/nexus.log` on macOS (where Console.app lists it).
fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,nexus=debug"));
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    if no_stdout() {
        if let Some(dir) = log_dir() {
            let _ = std::fs::create_dir_all(&dir);
            let file = dir.join("nexus.log");
            if std::fs::metadata(&file).map(|m| m.len() > 5_000_000).unwrap_or(false) {
                let _ = std::fs::rename(&file, dir.join("nexus.old.log"));
            }
            if let Ok(f) = std::fs::OpenOptions::new().create(true).append(true).open(&file) {
                // `println!` lines ([EARLY-HELLO], [BOOT], [WATCH-POWER] ...) go to the same file: with no console they
                // were lost, which hid why the early hello stayed silent at a real logon (2026-11-02).
                redirect_std_to(&f);
                tracing_subscriber::fmt().with_env_filter(filter).with_target(false).with_ansi(false).with_writer(std::sync::Mutex::new(f)).init();
                std::panic::set_hook(Box::new(|info| tracing::error!("panic: {info}")));
                return;
            }
        }
    }
    tracing_subscriber::fmt().with_env_filter(filter).with_target(false).init();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    crate::boot::mark("main");
    init_logging();
    // macOS development builds never show the Keychain password dialog: every rebuild is a new unsigned binary, so
    // macOS asked again for each saved secret on every start while start-up waited on it. Reads fail like "Deny"
    // instead. Installed (release) builds keep the normal macOS behaviour.
    #[cfg(all(target_os = "macos", debug_assertions))]
    if crate::mac_permissions::disable_keychain_prompts() {
        tracing::info!("keychain: password prompts off for this development build (saved secrets read as missing)");
    }
    // The greeting at logon: waits for the desktop, then plays a cached clip while the rest of the app is still starting.
    early_hello::start_if_logon();
    locked_probe::start_if_enabled();

    // ─── WebView2 stale profile cleanup ───────────────────────────────
    //
    // This MUST happen BEFORE tauri::Builder::default() because Tauri
    // creates WebView2 windows (and their child msedgewebview2.exe
    // processes) during builder initialization — BEFORE .setup() runs.
    // If we try to delete EBWebView in .setup(), the current instance's
    // own WebView2 is already holding the directory locked (os error 32).
    //
    // Root cause of "localhost refused to connect":
    //   WebView2 persists session state (Preferences, Sessions, etc.) in
    //   %LOCALAPPDATA%/<identifier>/EBWebView. If a dev build
    //   (localhost:5173) was ever run, the stale dev URL survives in
    //   Preferences and is restored on every subsequent launch — even
    //   release builds — causing ERR_CONNECTION_REFUSED.
    //
    // Fix: delete the entire EBWebView directory before Tauri starts so
    // WebView2 creates a fresh profile with the bundled frontend.
    // Also kill any orphaned msedgewebview2.exe processes from a previous
    // NEXUS instance that may still hold the directory locked.
    //
    // A SECOND launch (Start menu click while NEXUS is already running) must not do this:
    // it would kill the running instance's WebView2 and delete its profile, leaving the orb
    // dead until the stage watchdog rebuilt it. Only the first instance cleans up; a
    // secondary one falls through to the single-instance plugin, which hands the request to
    // the running instance and exits.
    let primary = crate::boot::claim_primary_instance();
    // The shared Windows boot mutex belongs to the personal instance too. Never touch its WebView.
    // Session refusal happens first in setup, AFTER the single-instance plugin has had
    // the chance to deliver a same-profile OAuth/notification activation and exit.
    #[cfg(target_os = "windows")]
    if primary {
        cleanup_webview2_profile();
    } else {
        tracing::info!("boot: secondary launch - leaving the running instance's WebView2 untouched");
    }
    crate::boot::mark_with("cleanup_done", if primary { "primary" } else { "secondary" });

    crate::power::enable_process_ecoqos();

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            tracing::info!("single-instance: secondary launch attempt with args: {:?}", args);
            // `nexus notify <scenario>`: run one notification scenario in this (running) instance.
            if let Some(scenario) = crate::notify_selftest::parse_args(&args) {
                let app_clone = app.clone();
                std::thread::spawn(move || crate::notify_selftest::run(&app_clone, scenario));
                return;
            }
            // Handle deep-link redirects on Windows/Linux (passed as CLI arg)
            if let Some(url) = args.iter().find(|a| a.starts_with(&format!("{}://", crate::app_dirs::DEEP_LINK_SCHEME))) {
                tracing::info!("single-instance: deep-link callback received");
                if let Some(event_id) = crate::notify_activation::parse_activation(url) {
                    let app_clone = app.clone();
                    tauri::async_runtime::spawn(crate::notify_hub::activate(app_clone, event_id));
                    return;
                }
                if url == &format!("{}://settings", crate::app_dirs::DEEP_LINK_SCHEME) {
                    // Open settings sidebar via deep link
                    let app_clone = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = crate::commands::show_settings_sidebar(app_clone).await;
                    });
                    return;
                }
                let _ = app.emit("deep-link://oauth-callback", url.clone());
                // OAuth callback — just emit the event and return.
                // Do NOT try to show/wake the main window here; the WebView2
                // environment may not be accessible from this callback context
                // (causes HRESULT 0x8007139F "group or resource not in correct
                // state"). The frontend listens for the event and handles UI.
                return;
            }

            // Check if secondary launch requested setup wizard or settings window
            let is_setup = args.iter().any(|a| a == "--setup" || a == "-s");
            let is_settings = args.iter().any(|a| a == "--settings");
            let is_background = args.iter().any(|a| a == "--background");

            if is_background && !is_setup && !is_settings {
                // Silent background launch — don't show the orb, just ensure the
                // tray is running. This handles the scheduled-task auto-start case.
                tracing::info!("single-instance: --background launch, staying hidden");
                return;
            }

            if is_setup {
                let _ = crate::commands::open_setup_window(app.clone());
            } else if is_settings {
                // Open the settings sidebar (liquid-glass, 720x1000)
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = crate::commands::show_settings_sidebar(app_clone).await;
                });
            } else {
                // Only wake the orb if we are NOT in the middle of setup
                let setup_active = app.get_webview_window("setup").is_some();
                if !setup_active {
                    crate::window_manager::wake_orb_src(app, "relaunch");
                }
            }
        }))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_positioner::init());

    // global-shortcut plugin is not available on Linux
    #[cfg(not(target_os = "linux"))]
    {
        builder = builder.plugin(tauri_plugin_global_shortcut::Builder::new().build());
    }

    builder.setup(move |app| {
        if cfg!(feature = "contributor") && (!primary || !crate::app_dirs::claim_contributor_session()) {
            return Err(std::io::Error::new(std::io::ErrorKind::AddrInUse,
                "Another NEXUS session or sidecar is active; contributor launch refused. No process was stopped.").into());
        }
        crate::boot::mark("setup_begin");
        stt_diagnostics::start_retention_sweep(app.handle());
        // Stage FIRST (docs/features/123, P3): WebView2's cold start (~8 s) now overlaps the rest of setup
        // (preflight audit, memory, registries) instead of following it.
        // ─── Stage: the always-on home for the orb + loading indicator ──
            // Single-Stage Shell step 2 (AGENTS.md 2026-09-25 planned this,
            // never executed until now): the voice orb and loading spinner
            // no longer get their own small OS windows ("main",
            // "loading-indicator") — they're positioned divs inside the one
            // fullscreen `stage` overlay, which must therefore be shown at
            // boot instead of the old on-demand/ghost-only model. Called
            // synchronously (not spawned) so the window exists in time for
            // `mic_permissions::init` to find it by label a few lines down.
            if let Err(e) = crate::stage::stage_show_sync(app.handle()) {
                tracing::error!("stage: failed to show at boot: {e}");
            }
            crate::boot::mark("stage_shown");

        // Immediate 5-layer preflight system audit — prints health matrix to stdout
        let audit_dir = app.path().app_data_dir().ok();
        {
            // It only prints and probes tools; it must not hold up the first hello (it ran on the main thread).
            let dir = audit_dir.clone();
            let _ = std::thread::Builder::new().name("boot-audit".into()).spawn(move || {
                diagnostics::run_full_system_audit(dir.as_deref());
            });
        }
        crate::boot::mark("setup_audit_started");

        // If a previous run died while NEXUS held the system volume at the TTS level, put the
        // user's original volume back before anything speaks.
        if let Some(dir) = audit_dir.clone() {
            volume::init(dir.clone());
            focus_throttle::recover_on_start(&dir);
            device_activity::start(&dir);
            crate::api_keys::scrub_settings_file(&dir);
            // One-time memory cleanup (junk episodes/turns/poisoned brief; originals backed up).
            let learned_dir = dir.clone();
            std::thread::spawn(move || memcore::hygiene::run_startup_cleanup(&dir));
            // Load the mishearings this user has corrected twice, so the parser applies them from the first command.
            let routines_dir = learned_dir.clone();
            std::thread::spawn(move || memcore::corrections::init(&learned_dir));
            // Know the user's routine names from the first command.
            std::thread::spawn(move || memcore::routines::init(&routines_dir));
        }

        // macOS: hide from the Dock and Cmd+Tab switcher (accessory/background app).
        #[cfg(target_os = "macos")]
        app.set_activation_policy(tauri::ActivationPolicy::Accessory);


            // ─── Stage hitbox loop + blackout watchdog ──────────────────
            // Both loops are permanent and self-guard (they idle while the
            // stage is hidden/disabled and re-arm on stage_show). Spawning
            // them once here wires:
            //   • click-through holes over registered hitboxes (without
            //     this the fullscreen stage swallows ALL desktop clicks)
            //   • ghost ring cursor ride-along (observe_cursor share)
            //   • blackout detection → destroy → auto-fix backoff
            crate::stage::spawn_hitbox_loop(app.handle().clone());
            crate::stage::spawn_stage_watchdog(app.handle().clone());

            // Ghost relisten watchdog: bounded self-heal (3 pokes/session)
            // for a live ghost session whose hot-mic loop died. It had zero
            // callers (lost in the lib.rs recovery), so a missed turn-end
            // left the orb "live" and the mic deaf with nothing to recover it.
            // REMOVED: PR 33 deleted the relisten watchdog as dead code.

            // WebView2 profile cleanup is done BEFORE tauri::Builder::default()
            // in run() — see cleanup_webview2_profile() above. Doing it here
            // in .setup() is too late: Tauri has already created WebView2
            // windows and their child processes hold the EBWebView directory
            // locked (os error 32).

            // Register the nexus:// deep-link scheme (Windows + Linux runtime registration).
            // macOS uses Info.plist CFBundleURLTypes (already configured).
            #[cfg(desktop)]
            {
                let _ = app.deep_link().register(crate::app_dirs::DEEP_LINK_SCHEME);
            }

            // ─── Autostart: respect settings.autostart ───────────────────
            //
            // On Windows, we use a Scheduled Task with "At log on" trigger
            // instead of the HKCU\...\Run registry key. This launches NEXUS
            // IMMEDIATELY when the user logs on — no 10-30s desktop-settle
            // delay. The task launches with --background for silent tray start.
            //
            // On macOS/Linux, we use tauri-plugin-autostart (LaunchAgent /
            // systemd user units are already zero-delay on those platforms).
            //
            // The autostart setting is read from settings.json. If the file
            // doesn't exist yet (first run), we default to enabled.
            // Contributor launches must not register, remove or overwrite the personal logon task.
            if !cfg!(feature = "contributor") {
            let autostart_enabled = {
                let dir = app.path().app_data_dir();
                let settings_path = dir
                    .as_ref()
                    .ok()
                    .map(|d| d.join("settings.json"));
                let mut enabled = true; // default: enabled
                if let Some(ref path) = settings_path {
                    if path.exists() {
                        if let Ok(content) = std::fs::read_to_string(path) {
                            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                                if let Some(v) = json.get("autostart").and_then(|v| v.as_bool()) {
                                    enabled = v;
                                }
                            }
                        }
                    }
                }
                enabled
            };

            #[cfg(target_os = "windows")]
            {
                let exe_path = std::env::current_exe()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();

                if !exe_path.is_empty() {
                  // Task registration shells out to PowerShell (~2 s measured at boot): off the setup
                  // path, so the first word is not delayed by it (docs/features/123, cause E).
                  let _ = std::thread::Builder::new().name("autostart-task".into()).spawn(move || {
                    // Not at the logon peak: the task already exists from the last run, and this PowerShell
                    // call (about 2 s of CPU) competes with startup. It only has to happen once per session.
                    std::thread::sleep(std::time::Duration::from_secs(120));
                    // Always remove old HKCU\Run entry (from the previous autostart plugin)
                    // to avoid double-launching.
                    let _ = std::process::Command::new("reg")
                        .args(["delete", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                               "/v", "NEXUS", "/f"])
                        .creation_flags(0x08000000) // CREATE_NO_WINDOW
                        .status();

                    if autostart_enabled {
                        // Create/update the scheduled task with --background flag
                        let ps_script = format!(
                            r#"$exe = '{}';
                            $user = [Security.Principal.WindowsIdentity]::GetCurrent().Name;
                            $action = New-ScheduledTaskAction -Execute $exe -Argument '--background';
                            $trigger = New-ScheduledTaskTrigger -AtLogOn -User $user;
                            $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable -Priority 4 -ExecutionTimeLimit (New-TimeSpan -Seconds 0);
                            $result = Register-ScheduledTask -TaskName 'NEXUS' -Action $action -Trigger $trigger -Settings $settings -User $user -Force;
                            if ($result) {{ Write-Output 'NEXUS_TASK_OK' }} else {{ Write-Output 'NEXUS_TASK_FAIL' }}"#,
                            exe_path
                        );

                        let result = std::process::Command::new("powershell")
                            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
                            .creation_flags(0x08000000) // CREATE_NO_WINDOW
                            .output();

                        match result {
                            Ok(out) if out.status.success()
                                && String::from_utf8_lossy(&out.stdout).contains("NEXUS_TASK_OK") =>
                            {
                                tracing::info!(
                                    "autostart: scheduled task 'NEXUS' created (AtLogOn, --background)"
                                );
                            }
                            Ok(out) => {
                                tracing::warn!(
                                    "autostart: Register-ScheduledTask failed: stdout={} stderr={}",
                                    String::from_utf8_lossy(&out.stdout).trim(),
                                    String::from_utf8_lossy(&out.stderr).trim()
                                );
                            }
                            Err(e) => {
                                tracing::warn!("autostart: failed to run PowerShell: {e}");
                            }
                        }
                    } else {
                        // Autostart disabled — remove the scheduled task if it exists
                        let _ = std::process::Command::new("powershell")
                            .args(["-NoProfile", "-NonInteractive", "-Command",
                                "Unregister-ScheduledTask -TaskName 'NEXUS' -Confirm:$false -ErrorAction SilentlyContinue"])
                            .creation_flags(0x08000000)
                            .output();
                        tracing::info!("autostart: disabled (scheduled task removed)");
                    }
                  });
                }
            }

            #[cfg(target_os = "macos")]
            {
                // LaunchAgent via tauri-plugin-autostart, registered only from the installed .app (boot::runs_from_app_bundle).
                let autostart = app.autolaunch();
                let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                if !crate::boot::runs_from_app_bundle(&exe) {
                    // A development build: never a login item. Remove one an earlier dev run left behind, but keep the
                    // installed app's own entry (same label) untouched.
                    let agent = std::env::var("HOME").map(|h| {
                        std::path::Path::new(&h).join("Library/LaunchAgents").join(format!("{}.plist", app.package_info().name))
                    });
                    let stale = agent
                        .ok()
                        .and_then(|p| std::fs::read_to_string(p).ok())
                        .is_some_and(|plist| !crate::boot::runs_from_app_bundle(&plist));
                    if stale {
                        let _ = autostart.disable();
                        tracing::info!("autostart: removed a login item that pointed at a development build");
                    } else {
                        tracing::info!("autostart: skipped (development build, not an installed .app)");
                    }
                } else if autostart_enabled {
                    let _ = autostart.enable();
                    tracing::info!("autostart: enabled (LaunchAgent)");
                } else {
                    let _ = autostart.disable();
                    tracing::info!("autostart: disabled");
                }
            }

            #[cfg(target_os = "linux")]
            {
                // Linux: use tauri-plugin-autostart (systemd / XDG autostart)
                let autostart = app.autolaunch();
                if autostart_enabled {
                    let _ = autostart.enable();
                    tracing::info!("autostart: enabled (LaunchAgent)");
                } else {
                    let _ = autostart.disable();
                    tracing::info!("autostart: disabled");
                }
            }

            }

            // Tray menu.
            crate::boot::mark("setup_before_tray");
            tray::setup(app.handle())?;
            crate::boot::mark("setup_tray_done");

            // ─── Meeting / privacy mode state ──────────────────────────
            let meeting_state = std::sync::Arc::new(meeting_detect::MeetingState::new());
            app.manage(meeting_state.clone());

            // ─── STT / TTS Local Engine State ──────────────────────────
            let stt_state = stt::SttState::new();
            app.manage(stt_state);

            // ─── Architect Cancellation Registry ──────────────────────
            // Required by analyze_repo_deep and cancel_architect_analysis.
            // Without this, Phase 2 deep scan invoke fails silently.
            app.manage(architect::ArchitectCancels::new());

            let tts_state = tts::TtsState::new();
            let prewarm_cache = tts_state.cache.clone();
            app.manage(tts_state);
            // Phase 2 TTS: edge-tts (cloud) primary, Kokoro (local) fallback.
            // No local engine to pre-warm — edge-tts is cloud (0 MB RAM).
            // Only the cached ack phrases are pre-synthesized at boot.

            // ─── STT Self-Learning State ──────────────────────────────
            app.manage(stt_learning::SttLearningState::new());

            // Wire the meeting state into the wake engine so the audio callback
            // can check `should_suppress_wake()` on every chunk.
            #[cfg(feature = "wakeword-oww")]
            wakeword_oww::set_meeting_state(meeting_state.clone());

            // Spawn the meeting detection polling loop (WASAPI on Windows,
            // process-name detection on macOS/Linux).
            let state_for_loop = meeting_state.clone();
            tauri::async_runtime::spawn(async move {
                meeting_detect::run_detection_loop(state_for_loop).await;
            });

            // Sleep/wake detection via time-jump monitoring.
            // thread::sleep uses the monotonic clock (stops while the system is
            // asleep); SystemTime is the wall clock (jumps forward across sleep).
            // A gap much larger than the sleep interval means the machine just
            // resumed from sleep/hibernate.
            //
            // The sleep-wake watcher remains for future use (e.g. re-init
            // audio device after sleep, refresh app registry, etc.).
            {
                let _state = meeting_state.clone();
                let app_for_resume = app.handle().clone();
                std::thread::Builder::new()
                    .name("sleep-wake-watch".into())
                    .spawn(move || loop {
                        let before = std::time::SystemTime::now();
                        std::thread::sleep(std::time::Duration::from_secs(10));
                        let gap = std::time::SystemTime::now()
                            .duration_since(before)
                            .unwrap_or_default();
                        if gap > std::time::Duration::from_secs(60) {
                            tracing::info!("system resumed from sleep (gap {gap:?})");
                            // The renderer was frozen: do not call its stale heartbeat a blackout.
                            stage::note_resume();
                            agent_attention::note_sleep(agent_hooks::now_ms());
                            // Speech that was in flight when the machine went to sleep must not play hours later.
                            orchestrator::request_barge_in("resume-from-sleep");
                            memcore::briefing::on_resume(app_for_resume.clone(), gap.as_secs());
                        }
                    })
                    .ok();
            }

            // Listen for TTS events from the frontend.
            // When NEXUS starts speaking, suppress wake detection to prevent
            // self-triggering (NEXUS hears its own TTS voice).
            // When TTS ends, resume after a short grace period.
            {
                let state_for_tts = meeting_state.clone();
                let app_for_tts = app.handle().clone();
                // Counts "tts-started" events. A "tts-ended" that is followed by a newer start within its grace
                // period is the end of the PREVIOUS utterance (stopping one sends it just before the next begins):
                // acting on it would lift the speaking flag 0.5 s into the new reply.
                let tts_starts = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
                let starts_on_start = tts_starts.clone();
                app.handle().listen("tts-started", move |_event| {
                    starts_on_start.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    state_for_tts.set_tts_playing(true);
                    tracing::debug!("meeting: TTS started - suppressing wake detection");
                });

                let state_for_tts_end = meeting_state.clone();
                app.handle().listen("tts-ended", move |_event| {
                    // Don't immediately resume - wait 500ms for audio to settle
                    let state = state_for_tts_end.clone();
                    let starts_seen = tts_starts.load(std::sync::atomic::Ordering::SeqCst);
                    let starts = tts_starts.clone();
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                        if tts::tts_end_applies(starts_seen, starts.load(std::sync::atomic::Ordering::SeqCst)) {
                            state.set_tts_playing(false);
                            tracing::debug!("meeting: TTS ended - resuming wake detection");
                        } else {
                            tracing::debug!("meeting: a newer TTS started during the grace period - the old end is ignored");
                        }
                    });
                    let _ = app_for_tts;
                });
            }

            // NOTE: Sidebar/setup/settings/architect windows are NO LONGER created
            // at startup. They are created on-demand by dyn_windows.rs when first
            // needed, and destroyed when closed. This saves ~1 GB of RAM at idle
            // (each WebView2 window spawns ~7 processes = ~250 MB).
            //
            // Platform-specific effects (DWM corners, macOS vibrancy) are applied
            // inside dyn_windows::get_or_create_window() at creation time.

            // WebView2 permission handler — auto-approves mic/camera for our
            // own app origins so the permission dialog never re-appears.
            mic_permissions::init(app);
            crate::boot::mark("setup_permissions_done");

            // Compute + cache the orb's bottom-center rect (just above the
            // taskbar/dock) so the stage frontend's pending-pull fallback
            // has something correct even if it mounts before this emit
            // reaches a live listener.
            window_manager::emit_orb_rect(app.handle());

            // Pre-index installed apps for instant launch (background thread).
            app_registry::init();

            // Start the foreground window tracker for architect repo detection.
            // This caches the last non-NEXUS foreground window title so that
            // `get_active_repo_url()` can detect the user's browser/GitHub
            // app even after the NEXUS orb steals focus during STT.
            architect::start_foreground_tracker();

            // Boot-time housekeeping (Phase B–D modules).
            if let Ok(app_data) = app.path().app_data_dir() {
                usage_counter::init(&app_data);
                tts::init_disk_cache(&app_data); // persisted stock voice lines (instant acks, no re-render per boot)
                diary::log_boot_rollup(&app_data);
                // Last session's resume points, captured BEFORE the recorder
                // writes anything for this session (boot briefing reads them).
                memcore::briefing::snapshot_at_boot(&app_data);
                memcore::account_seed::seed(&app_data); // owner's name from the Google account (fills a gap only)
                // What was open when the PC last went off becomes the pending
                // "shall I reopen it?" offer; only then may the 1-minute
                // snapshots start overwriting the rolling one.
                memcore::session::at_boot(&app_data, chrono::Utc::now().timestamp());
                memcore::session::start_recorder(app_data.clone());
                action_kernel::startup(&app_data); // age purge of the trash, audit prune, folder aliases
                memcore::session::install_session_end_hook(app_data.clone());
                crate::boot::mark("setup_memory_done");
                agent_specs::ensure_example(&app_data);
                let improve_dir = app_data.clone();
                std::thread::spawn(move || {
                    let clusters = improve::run_miner(&improve_dir);
                    if !clusters.is_empty() {
                        tracing::info!("improve: boot miner found {} cluster(s)", clusters.len());
                    }
                });
            }
            let startup_flag = |key: &str| {
                app.path().app_data_dir().map(|d| memcore::flag(&d, key, true)).unwrap_or(true)
            };
            if startup_flag("webhookListener") {
                webhook::spawn_listener(app.handle().clone());
            } else {
                tracing::info!("webhook listener off (Features page)");
            }
            focus_throttle::spawn(app.handle());
            stt_stream::init(app.handle().clone());
            battery_guard::spawn(app.handle());
            #[cfg(debug_assertions)]
            debug_mic::start(); // test hook, debug builds only: inert unless NEXUS_FAKE_MIC_DIR is set
            if startup_flag("keepAwakePoller") {
                keep_awake::start_working_poller(); // screen stays awake while a ghost drill/request is running
            }
            agent_watch::start_idle_monitor(); // kills the Node sidecar after 10 min with no active watch
            google::sentinel::start_sentinel_poller(app.handle().clone());
            proactive_policy::start_ticker(app.handle().clone()); // releases deferred alerts at breakpoints
            memcore::resume::start_recorder(app.handle().clone()); // 30 s foreground-window resume points
            memcore::briefing::start_boot_briefing(app.handle().clone()); // once-a-day spoken "where you left off"
            agent_attention::start(app.handle().clone()); // "Codex needs your input, sir" + what happened while you were away
            agent_autohook::start(app.handle().clone()); // finds installed coding agents and connects them (setting agentAutoHook)
            agent_monitor::start(app.handle().clone()); // Agent Island: running agents, permission cards, screen on while they work
            memcore::routines::start_suggester(app.handle().clone()); // offers a routine when it notices a repeated sequence
            memcore::curator::start_curator(app.handle().clone()); // daily idle upkeep: retire unused routines, keep used profile facts
            memcore::review::start_reviewer(app.handle().clone()); // optional, default off: suggests profile facts for approval
            notify_hub::restore_ledger(&app.handle().clone());
            memcore::scheduler::start(app.handle().clone()); // timetable slot reminders
            memcore::mailwatch::start(app.handle().clone()); // Gmail history.list watcher (idle until Google is connected)
            memcore::github_watch::start(app.handle().clone()); // GitHub Actions watcher (idle until GitHub token present)
            memcore::deploy_watch::start(app.handle().clone()); // Deploy watcher (idle until deploy tokens present)
            voice_reminders::start(app.handle().clone()); // spoken reminders and timers: restores the saved ones, fires what is due
            directions::start(app.handle().clone()); // "remind me to leave for X at 5 pm": checks saved trip reminders once a minute
            memcore::leavewatch::start(app.handle().clone()); // leave-by reminders (needs calendar + Routes key + saved home)
            memcore::leases::start(app.handle().clone()); // temporary action leases (auto-unblock)
            memcore::wa::start(app.handle().clone()); // WhatsApp priority watcher (read-only; off unless memcoreWhatsapp)

            // ─── Pre-warm TTS + STT + NLU at startup (Phase 1) ──────────
            // Eliminates ~31.7s of cold-start latency on the first voice command.
            //
            // RAM cost: +600 MB idle (TTS ~350 MB + STT ~150 MB + NLU ~100 MB)
            // Latency saved: ~31.7s on first command (TTS 5.7s + STT 8s + NLU 18s)
            //
            // Priority order: TTS first (needed for "On it sir" ack),
            // then STT (needed for transcription), then NLU (needed for
            // ambiguous commands — deterministic parser handles most).
            //
            // TTS pre-warm: pre-synthesize ack phrases using edge-tts (cloud).
            // This generates the 5 cached phrases ("On it sir", etc.) so
            // speak_cached() plays in <5ms. No local engine to load —
            // edge-tts is cloud (0 MB RAM). Falls back to the local Kokoro voice if offline.
            let prewarm_cache2 = prewarm_cache.clone();
            let prewarm_app = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                crate::focus_mode::wait_until_clear("tts_prewarm").await;
                tracing::info!("tts: startup cache pre-generation starting...");
                // the equipped persona's cloud voice (was hardcoded Ava: acks and replies disagreed after a restart)
                let voice = commands::read_edge_tts_voice(&prewarm_app);
                tts::pregenerate_cache(&prewarm_cache2, &voice).await;
                tracing::info!("tts: startup cache pre-generation complete — ack phrases ready");
            });

            // Start TTS network monitor — re-probes every 30s while down
            // (cloud-restored watchdog, P4), every 60s while up, and
            // unloads Kokoro after 10 minutes of stable network.
            tts_network::start_network_monitor(app.handle().clone());

            // Offline voice (Feature 83): make sure the equipped persona's Kokoro voice is installed.
            // First run downloads the shared model once (background, cloud keeps speaking meanwhile);
            // afterwards it is a 0.5 MB voice file. Delayed so it never competes with boot, and only
            // attempted while online (the network watchdog re-runs it when the cloud returns).
            {
                let h = app.handle().clone();
                if let Some(p) = voice_catalog::find_by_key(&commands::read_selected_voice(&h)) {
                    tts_kokoro::set_preferred_voice(p.kokoro_voice);
                }
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(20)).await;
                    crate::focus_mode::wait_until_clear("offline_voice_sync").await;
                    if tts_network::check_network_now().await {
                        if let Some(engine) = tts::kokoro_engine_handle() {
                            tts_swap::sync_selected_voice(&h, engine);
                        }
                    }
                });
            }

            // macOS: let Vision build its text model in the background. The first recognition after install (and after
            // each macOS update) takes about 23 s; warmed, the first "what's on my screen" read takes ~90 ms (measured).
            // Later starts find the model cached and this costs ~50 ms. Delayed so it never competes with boot.
            #[cfg(target_os = "macos")]
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(30)).await;
                crate::focus_mode::wait_until_clear("ocr_warm_up").await;
                if let Ok(took) = tokio::task::spawn_blocking(crate::ocr::warm_up).await {
                    tracing::info!("ocr: Vision warm-up done in {} ms", took.as_millis());
                }
            });

            // STT pre-warm removed in Phase 2.
            // Primary STT is now Groq cloud (0 MB RAM, ~247ms latency).
            // Local faster-whisper starts lazily only as a fallback when
            // Groq is unavailable (no key, network error, rate limit).
            // This saves ~150 MB idle RAM.

            // NLU pre-warm removed in Phase 2.
            // The deterministic Rust parser handles 90-95% of commands
            // in <5ms with only 2 MB RAM. The BERT-Mini Python sidecar
            // starts lazily only when an ambiguous command is encountered.
            // This saves ~100 MB idle RAM.

            crate::boot::mark("setup_before_hotkey");
            // Global hotkey → wake event (not available on Linux).
            #[cfg(not(target_os = "linux"))]
            hotkey::init(app.handle())?;

            // Wake-word engine — runs on a DEDICATED OS THREAD, not tokio.
            // tract-onnx model optimization is CPU-heavy blocking work that
            // can take 30-120s on a cold boot. Running it on tokio's async
            // runtime (which is single-threaded in NEXUS) would block ALL
            // other async tasks (meeting detection, network bridge, sidecar
            // health check) for the entire duration.
            //
            // The hotkey still works immediately (registered above) — the
            // user can press Ctrl+Space while the wake engine loads.
            let handle = app.handle().clone();
            std::thread::Builder::new()
                .name("wake-engine".into())
                .spawn(move || {
                    if let Err(e) = wakeword::run(handle) {
                        tracing::error!("wake-word engine stopped: {e}");
                    }
                })
                .ok();

            // Network bridge (HTTP) sends transcripts to the Cloudflare Worker.
            // No sidecar, no server, no WebSocket — fully serverless.
            // The Worker URL is baked into the installer via NEXUS_SERVER_URL.

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = network::run(handle).await {
                    tracing::error!("network bridge stopped: {e}");
                }
            });

            // Telegram remote (owner-only, ₹0 phone control). Starts only
            // when a bot token is in the vault AND telegramChatId is set —
            // otherwise logs once and stays off.
            crate::telegram::spawn_bridge(app.handle().clone());

            // 9Router provider health probe — checks free-tier model menus
            // (Groq/Gemini/Cerebras IDs die silently; Sept 2026 llama 404).
            // Non-blocking, logs warnings only. Zero inference cost.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                crate::router::probe_provider_health(&handle).await;
            });

            // Start STT idle monitor — kills the Python STT sidecar after 5 min
            // of inactivity to reclaim ~340 MB RAM.
            crate::lazy_stt::start_idle_monitor();

            // Pre-warm local STT ~20s after boot (background, non-blocking) so
            // the first voice command answers with zero cold-start delay.
            // No-op for Groq cloud users (saves RAM).
            if let Ok(dir) = app.path().app_data_dir() {
                if memcore::flag(&dir, "sttPrewarm", true) {
                    crate::lazy_stt::spawn_prewarm(dir);
                }
            }

            // NLU sidecar is on-demand fallback only (never pre-warmed at boot
            // to enforce strict <150MB RAM limit in online mode).

            // Vault idle monitor: watches credential expiry while the user
            // is away (90s cadence, edge-triggered). Alerts land in the log
            // + `vault:changed` event; the Connections tab refreshes itself.
            crate::auth_vault::spawn_monitor(app.handle().clone());

            // Listen for deep-link events (macOS emits these; Windows/Linux use single-instance).
            let handle = app.handle().clone();
            let _ = app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    let url_str = url.as_str();
                    if let Some(event_id) = crate::notify_activation::parse_activation(url_str) {
                        let app_clone = handle.clone();
                        tauri::async_runtime::spawn(crate::notify_hub::activate(app_clone, event_id));
                    } else if url_str.starts_with(&format!("{}://oauth/", crate::app_dirs::DEEP_LINK_SCHEME)) {
                        let _ = handle.emit("deep-link://oauth-callback", url_str);
                    } else if url_str == format!("{}://settings", crate::app_dirs::DEEP_LINK_SCHEME) {
                        // Deep link to open settings sidebar
                        let app_clone = handle.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = crate::commands::show_settings_sidebar(app_clone).await;
                        });
                    }
                }
            });

            // Check if this is first launch (no config file yet).
            // Auto-generate a unique user ID and device ID (UUID v4) and use
            // the server URL baked into the installer. The user never has to
            // manually enter these — they're system-generated.
            //
            // The server URL is determined at build time:
            //   - Default: ws://127.0.0.1:41098/ws (local dev / same-machine sidecar)
            //   - Installer override: set NEXUS_SERVER_URL env var before building
            //     the installer to bake in the user's remote server URL.
            let store_path = app.path().app_data_dir().ok();
            let mut should_open_setup = std::env::args().any(|arg| arg == "--setup" || arg == "-s");
            if let Some(dir) = store_path {
                let config_path = dir.join("nexus-config.json");
                if !config_path.exists() {
                    should_open_setup = true;
                    let user_id = format!("user_{}", network::uuid_v4());
                    let device_id = format!("device_{}", network::uuid_v4());
                    let server_url = option_env!("NEXUS_SERVER_URL")
                        .unwrap_or("https://nexus-worker.chitkullakshya.workers.dev");
                    // Feature 88: client UUIDs are PROVISIONAL hints. The
                    // canonical profile_id is issued by the Worker claim
                    // handshake (setup Accounts step) — never here.
                    let default_config = serde_json::json!({
                        "serverUrl": server_url,
                        "userId": user_id,
                        "deviceId": device_id,
                        "identity": "provisional",
                    });
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&config_path, default_config.to_string());
                    tracing::info!(
                        "auto-created config at {:?} — user={}, device={}, server={}",
                        config_path, user_id, device_id, server_url
                    );
                }
            }

            // Auto-open the network session from saved config so that
            // diagnostics, architect, and transcript commands have the
            // user_id available before the frontend calls open_session.
            // This fixes "Not configured" diagnostics and GitHub token
            // lookup failures when the user hasn't spoken yet.
            if let Some(dir) = app.path().app_data_dir().ok() {
                let config_path = dir.join("nexus-config.json");
                if let Ok(content) = std::fs::read_to_string(&config_path) {
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                        let default_url = option_env!("NEXUS_SERVER_URL")
                            .unwrap_or("https://nexus-worker.chitkullakshya.workers.dev");
                        let url = json["serverUrl"].as_str().unwrap_or(default_url);
                        let url = if url.is_empty() { default_url } else { url };
                        let uid = json["userId"].as_str().unwrap_or("");
                        let did = json["deviceId"].as_str().unwrap_or("");
                        if !uid.is_empty() {
                            network::open_session_from_config(url, uid, did);
                        }
                    }
                }
            }

            // NLU model update check — family devices pull admin-trained
            // BERT-Mini updates from the Worker (R2 + KV manifest).
            // Runs in background; session was just auto-opened above.
            // No-op if the Worker has no manifest or R2 is unconfigured.
            let update_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // Small delay: let the app finish first-paint before a
                // potential ~35 MB model download saturates the connection.
                tokio::time::sleep(tokio::time::Duration::from_secs(15)).await;
                crate::focus_mode::wait_until_clear("nlu_update_check").await;
                nlu_update::spawn_update_check(update_handle);
            });

            // TEMPORARY dev-persist (remove before release): if the user
            // enabled "keep calibrator open", auto-open the calibration
            // HUD + wakeup preview shortly after boot so live cross-checks
            // survive rebuilds/restarts. Session Cancel still closes it.
            if calibration::dev_persist_enabled(app.handle()) {
                let persist_handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
                    if let Err(e) = calibration::show_calibration_hud(persist_handle).await {
                        tracing::warn!("calibration: dev-persist auto-open failed: {e}");
                    }
                });
            }

            if should_open_setup {
                // The orb starts hidden by default (frontend `visible`
                // state defaults to false) — nothing to hide here now that
                // it's a stage-hosted div instead of its own window; it
                // simply never shows itself during setup since nothing
                // tells it to wake.
                let _ = crate::commands::open_setup_window(app.handle().clone());
            } else {
                // ─── --background flag: silent tray-only startup ────────
                //
                // When launched by the scheduled task (auto-start), the app
                // passes --background. The orb stays hidden (default
                // frontend state) and the app runs silently in the system
                // tray. The user activates it via wake word, hotkey, or
                // tray click.
                let is_background = std::env::args().any(|arg| arg == "--background");
                if is_background {
                    tracing::info!("startup: --background mode — orb hidden, tray only");
                }
            }

            // Run connection diagnostics on startup.
            // This checks STT, TTS, Cloudflare Worker, GitHub, and Google
            // and logs a formatted status table to stdout.
            // Compute the data dir BEFORE the spawn — capturing the generic
            // AppHandle in a plain thread closure drags non-Send wry
            // internals across the boundary; an owned PathBuf is Send.
            let diag_data_dir = app.path().app_data_dir().ok();
            std::thread::spawn(move || {
                // Wait 5s for the network session to be established.
                std::thread::sleep(std::time::Duration::from_secs(5));
                let (worker_url, user_id) = match network::get_session_info() {
                    Some((url, uid, _)) => (url, uid),
                    None => {
                        // Try reading from config file
                        let config_path = crate::app_dirs::nexus_data_dir()
                            .map(|d| d.join("nexus-config.json"));
                        match config_path.and_then(|p| std::fs::read_to_string(p).ok()) {
                            Some(content) => {
                                let server_url = extract_json_string(&content, "serverUrl")
                                    .unwrap_or_default();
                                let uid = extract_json_string(&content, "userId")
                                    .unwrap_or_default();
                                (server_url, uid)
                            }
                            None => (String::new(), String::new()),
                        }
                    }
                };
                diagnostics::log_diagnostics(&worker_url, &user_id, diag_data_dir.as_deref());
            });

            crate::boot::mark("setup_end");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            desktop_choices::ghost_pending_choice,
            desktop_choices::ghost_cancel_choice,
            desktop_choices::ghost_choose_control,
            window_manager::set_orb_interactive,
            window_manager::get_pending_orb_rect,
            window_manager::get_pending_orb_position,
            window_manager::get_pending_loading_rect,
            network::open_session,
            network::send_transcript,
            network::cancel_session,
            network::close_session,
            orchestrator::orchestrator_process,
            orchestrator::orchestrator_cancel,
            orchestrator::orchestrator_done,
            orchestrator::orchestrator_status,
            orchestrator::orchestrator_github_execute,
            orchestrator::orchestrator_github_clear_token,
            orchestrator::orchestrator_mcp_confirm,
            coderabbit::coderabbit_status,
            coderabbit::coderabbit_install,
            coderabbit::coderabbit_login,
            coderabbit::coderabbit_logout,
            coderabbit::coderabbit_review_pr,
            coderabbit_review::coderabbit_report,
            coderabbit_review::coderabbit_usage,
            coderabbit_review::coderabbit_job,
            coderabbit_review::coderabbit_review_start,
            ai_review::ai_review_start,
            background_tasks::background_tasks_list,
            reminder::reminder_list,
            ai_review::ai_review_job,
            coderabbit_review::coderabbit_set_context,
            notify_hub::notify_close_event,
            notify_hub::notify_event_ready,
            notify_hub::notify_open_external,
            notify_hub::notify_list_events,
            notify_hub::notify_alert_open,
            notify_hub::notify_alerts_clear,
            notify_toast::get_pending_toast,
            notify_toast::notify_toast_close,
            notify_toast::notify_toast_fit,
            notify_toast::notify_toast_click,
            mcp_client::mcp_connect_state,
            stage::stage_show,
            stage::stage_hide,
            stage::stage_heartbeat,
            stage::stage_take_pending_transcript,
            stage::stage_set_hitboxes,
            stage::stage_hide_kill,
            ghost::ghost_enter,
            ghost::ghost_exit,
            ghost::ghost_abort,
            ghost::get_pending_ghost_session,
            stt_model::stt_model_status,
            stt_model::stt_model_prefetch,
            ghost::ghost_drill_running,
            calibration::show_calibration_hud,
            calibration::preview_companion_hud,
            calibration::calibration_set_target,
            calibration::calibration_report_position,
            calibration::calibration_report_size,
            calibration::calibration_nudge,
            calibration::calibration_apply_drafts,
            calibration::calibration_default_target,
            calibration::calibration_save,
            calibration::calibration_cancel,
            calibration::calibration_dev_persist,
            auth_vault::vault_status,
            auth_vault::vault_set_token,
            auth_vault::vault_clear_token,
            commands::open_setup_window,
            commands::close_setup_window,
            commands::save_server_config,
            commands::get_server_config,
            worker_auth::worker_request,
            device_activity::device_activity_status,
            device_activity::device_activity_set_enabled,
            device_activity::device_activity_clear,
            device_activity::device_activity_set_sites_enabled,
            device_activity::device_activity_browser_token,
            device_activity::device_activity_open_extension_folder,
            commands::claim_profile,
            commands::get_identity_status,
            commands::refresh_identity_status,
            commands::disconnect_device,
            commands::meeting_active,
            commands::is_nexus_paused,
            commands::meeting_status,
            commands::set_meeting_detection,
            commands::open_settings_window,
            commands::close_settings_window,
            hand::hand_frame,
            hand::hand_error,
            hand::hand_info,
            hand::hand_stats,
            hand::hand_config,
            hand::hand_start,
            hand::hand_stop,
            hand::hand_status,
            orchestrator::dictation_active,
            commands::set_orb_capsule_style,
            commands::test_wake_orb,
            commands::preview_wake_sound,
            commands::get_settings,
            commands::voice_lock_enabled,
            commands::save_settings,
            commands::settings_patch,
            commands::run_system_audit,
            commands::notify_test,
            commands::export_settings,
            commands::import_settings,
            commands::memory_recall,
            commands::memory_forget,
            commands::memcore_status,
            commands::memcore_list,
            commands::memcore_corrections,
            commands::memcore_routines,
            commands::memcore_routine_save,
            commands::memcore_routine_delete,
            commands::memcore_pending,
            commands::memcore_pending_approve,
            commands::memcore_pending_reject,
            commands::memcore_correction_forget,
            commands::memcore_egress_log,
            commands::memcore_clear_activity,
            commands::offer_pending,
            commands::memcore_timetable,
            commands::memcore_timetable_delete,
            commands::memcore_mail_list,
            commands::memcore_mail_mute,
            commands::memcore_people,
            commands::open_maps_window,
            commands::memcore_person_flag,
            commands::whatsapp_selftest,
            commands::diary_summary,
            commands::webhook_token,
            commands::webhook_rotate_token,
            commands::improvement_report,
            commands::vision_quota_status,
            commands::vision_key_status,
            commands::vision_test_key,
            commands::list_tts_voices,
            commands::set_autostart,
            commands::is_autostart_enabled,
            commands::check_mic_permission,
            commands::open_mic_settings,
            commands::clear_transcript,
            commands::refresh_app_registry,
            commands::show_sidebar,
            commands::show_sidebar_with_content,
            commands::show_sidebar_with_analysis,
            commands::show_sidebar_with_confirmation,
            commands::hide_sidebar,
            commands::get_pending_sidebar_content,
            commands::show_sidebar_view,
            commands::set_sidebar_dock,
            commands::set_sidebar_depth,
            commands::get_pending_sidebar_view,
            commands::get_pending_spatial,
            reverse_engineer::get_pending_stack,
            foreground_review::get_last_foreground_review,
            foreground_review::delete_foreground_review,
            orchestrator::recreate_review_in_folder,
            commands::get_pending_annotation,
            commands::show_pr_list_sidebar,
            commands::hide_pr_list_sidebar,
            commands::get_pending_pr_list,
            commands::debug_trace,
            commands::show_settings_sidebar,
            commands::hide_settings_sidebar,
            commands::pause_wakeword,
            commands::resume_wakeword,
            commands::mic_self_test,
            commands::start_stt_capture,
            directed::directed_gate,
            usage_counter::get_usage_stats,
            api_keys::api_keys_list,
            api_keys::api_key_set,
            api_keys::api_key_delete,
            api_keys::api_keys_count,
            github_profile::github_profile,
            github_profile::github_profile_clear,
            github_data::github_get_dashboard_data,
            proactive_policy::proactive_snooze,
            commands::stop_stt_capture,
            commands::stt_capture_had_speech,
            commands::follow_up_window_secs,
            commands::google_get_accounts,
            commands::google_connect_account,
            commands::google_connect_extended,
            commands::google_set_primary_account,
            commands::google_disconnect_account,
            commands::memory_seed_setup_identity,
            commands::google_save_custom_credentials,
            commands::google_credentials_status,
            stt::transcribe_audio,
            stt::stt_filter_stats,
            stt_diagnostics::stt_diagnostics_list,
            stt_diagnostics::stt_diagnostics_delete,
            tts::speak_text,
            commands::follow_up_window_secs,
            tts::speak_cached,
            speech_sync::speech_stage_register,
            speech_sync::speech_stage_ack,
            tts::stop_tts,
            tts::restore_tts_volume,
            shortcuts::exec::shortcut_do,
            tts::preview_voice,
            tts::set_voice_preference,
            tts::list_voice_personas,
            tts::get_voice_status,
            tts::get_voice_sync_state,
            action_kernel::ipc::actions_get_policy,
            action_kernel::ipc::actions_set_policy,
            action_kernel::ipc::actions_audit,
            action_kernel::ipc::actions_trash_list,
            action_kernel::ipc::actions_restore,
            action_kernel::ipc::actions_undo,
            tts::get_voice_transport,
            stt_learning::log_failed_transcript,
            stt_learning::log_successful_transcript,
            stt_learning::get_learned_corrections,
            stt_learning::record_correction_hit,
            missed_intent_logger::get_missed_intents,
            command_executor::execute_command,
            intent_parser::parse_transcript,
            architect::get_active_repo_url,
            architect::open_architect_window,
            architect::open_architect_with_auto_detect,
            architect::get_pending_architect_repo,
            architect::analyze_repo_phase1,
            architect::analyze_repo_deep,
            architect::analyze_repo_fast,
            architect::enrich_phase1,
            architect::cancel_architect_analysis,
            architect::close_architect_map,
            maps_panel::close_maps_panel,
            maps_panel::get_pending_maps,
            maps_panel::panel_resize,
            place_card::get_pending_place,
            place_card::close_place_card,
            place_card::place_card_open,
            place_card::routing_server_test,
            architect::query_impact,
            // Agent-completion watcher (Claude Code, Gemini CLI, Codex, Aider, Hermes, opencode)
            agent_watch::agent_watch_unavailable_reason,
            agent_watch::agent_watch_stop,
            agent_monitor::agent_approval_decide,
            agent_island::agent_island_mode,
            agent_island::agent_island_set_obstacle,
            agent_island::agent_island_snapshot,
            agent_island::agent_island_preview,
            agent_watch::agent_watch_list_watches,
            // Live mode commands
            live::live_type_text,
            live::live_press_key,
            live::live_press_hotkey,
            live::live_whatsapp_open,
            live::live_whatsapp_search,
            live::live_whatsapp_send,
            live::live_whatsapp_type_message,
            live::live_browser_new_tab,
            live::live_browser_navigate,
            live::live_browser_search,
            live::live_open_site,
            live::live_focus_app,
            live::live_cancel,
            live::live_get_state,
            // Ghost desktop drill commands
            live::live_ghost_whatsapp,
            live::live_ghost_click,
            live::live_ghost_calibrate,
            // Phase D: OWW voice profile commands (speaker verification)
            commands::get_voice_profile_status,
            commands::local_speech_status,
            commands::install_local_speech,
            commands::check_enrollment_mic_route,
            commands::validate_enrollment_clip,
            commands::record_enrollment_clip_native,
            commands::enroll_voice,
            commands::delete_voice_profile,
            // Selective hitbox registry (live_glass) & Adaptive Luminance commands.
            // NOTE: the DWM Acrylic path was removed per ADR-05 (docs/architecture/06).
            live_glass::register_glass_hitboxes,
        ])
        .build(tauri::generate_context!())
        .expect("error while building NEXUS application")
        .run(|_app_handle, event| match event {
            tauri::RunEvent::ExitRequested { api, .. } => api.prevent_exit(),
            // A real exit must never leave the system volume at the TTS level, nor the
            // screen/system forced awake.
            tauri::RunEvent::Exit => {
                volume::force_restore_volume();
                keep_awake::force_clear();
                focus_throttle::restore_now();
                focus_mode::force_release("app_exit");
            }
            _ => {}
        });
}

/// Simple JSON string value extractor (avoids pulling serde_json for one field).
fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let idx = json.find(&pattern)?;
    let after = &json[idx + pattern.len()..];
    let colon = after.find(':')?;
    let after_colon = &after[colon + 1..];
    let quote_start = after_colon.find('"')?;
    let after_quote = &after_colon[quote_start + 1..];
    let quote_end = after_quote.find('"')?;
    Some(after_quote[..quote_end].to_string())
}
