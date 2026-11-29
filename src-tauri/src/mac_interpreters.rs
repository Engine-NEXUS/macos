//! Finding a real Python on a Mac (docs/features/155 card M12).
//!
//! Why this is not just "run `python3 --version`": `/usr/bin/python3` on a Mac without the Xcode command-line tools is
//! an Apple stub. Running it does not print a version, it pops up a "install developer tools" dialog. NEXUS starts the
//! speech server in the background, so that dialog would appear out of nowhere. The stub is therefore only tried when
//! `xcode-select -p` says the tools are installed.
//!
//! A GUI app started from Finder or the Dock gets a minimal `PATH` (no Homebrew), so well-known install locations are
//! tried as well as `PATH`.

use std::path::{Path, PathBuf};

/// Apple's launcher stubs. Present on every Mac, a real interpreter only if the developer tools are installed.
pub(crate) fn is_apple_python_stub(path: &Path) -> bool {
    matches!(path.to_str(), Some("/usr/bin/python3") | Some("/usr/bin/python"))
}

/// First `name` found on `path_var` that exists and is not Apple's stub. Pure apart from reading the file system.
pub(crate) fn path_lookup(name: &str, path_var: &str) -> Option<PathBuf> {
    for dir in path_var.split(':').filter(|d| !d.is_empty()) {
        let candidate = Path::new(dir).join(name);
        if candidate.is_file() && !is_apple_python_stub(&candidate) {
            return Some(candidate);
        }
    }
    None
}

/// Well-known install locations, best first: Homebrew (Apple silicon, then Intel), pyenv, python.org framework builds.
pub(crate) fn well_known_candidates(home: Option<&str>) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec![
        PathBuf::from("/opt/homebrew/bin/python3"),
        PathBuf::from("/usr/local/bin/python3"),
    ];
    if let Some(h) = home.filter(|h| !h.is_empty()) {
        v.push(Path::new(h).join(".pyenv/shims/python3"));
    }
    for ver in ["3.13", "3.12", "3.11", "3.10"] {
        v.push(PathBuf::from(format!("/Library/Frameworks/Python.framework/Versions/{ver}/bin/python3")));
    }
    v
}

/// NEXUS's own speech environment under Application Support (created by `install_speech_env`). A Mac app opened from
/// Finder has no project `.venv` and a system Python without the speech packages, so this is what an end user runs.
pub(crate) fn app_env_python(home: Option<&str>) -> Option<PathBuf> {
    home.filter(|h| !h.is_empty())
        .map(|h| Path::new(h).join("Library/Application Support/com.nexus.assistant/python-env/bin/python3"))
}

/// Written after the packages installed cleanly, so a half-finished install never counts as ready.
pub(crate) const APP_ENV_MARKER: &str = "nexus-speech-ready";

/// The project venv, looked for in the folders above the executable (`src-tauri/target/debug/nexus` sits four levels
/// under the repo root). `nexus setup` installs the speech-server packages there, because Homebrew and uv Pythons refuse
/// a global `pip install` (PEP 668) and the first Python on `PATH` usually has none of them.
pub(crate) fn venv_candidates(exe: &Path) -> Vec<PathBuf> {
    exe.ancestors().skip(1).take(5).map(|d| d.join(".venv/bin/python3")).collect()
}

#[cfg(target_os = "macos")]
fn runs(path: &Path) -> bool {
    std::process::Command::new(path)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// True when the developer tools are installed, i.e. `/usr/bin/python3` is a real interpreter and not the stub.
#[cfg(target_os = "macos")]
fn command_line_tools_installed() -> bool {
    std::process::Command::new("/usr/bin/xcode-select")
        .arg("-p")
        .stdin(std::process::Stdio::null())
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// A working interpreter as a path string, or `None` (callers then say plainly that Python is missing).
#[cfg(target_os = "macos")]
pub(crate) fn find_python() -> Option<String> {
    let path_var = std::env::var("PATH").unwrap_or_default();
    let home = std::env::var("HOME").ok();
    let mut tried: Vec<PathBuf> = app_env_python(home.as_deref()).into_iter().collect();
    tried.extend(std::env::current_exe().map(|e| venv_candidates(&e)).unwrap_or_default());
    for name in ["python3", "python"] {
        if let Some(p) = path_lookup(name, &path_var) {
            tried.push(p);
        }
    }
    tried.extend(well_known_candidates(std::env::var("HOME").ok().as_deref()));
    for p in tried {
        if p.is_file() && runs(&p) {
            tracing::info!("mac_interpreters: using Python at {}", p.display());
            return Some(p.to_string_lossy().to_string());
        }
    }
    if command_line_tools_installed() && runs(Path::new("/usr/bin/python3")) {
        return Some("/usr/bin/python3".to_string());
    }
    None
}

/// True when NEXUS's own speech environment finished installing.
#[cfg(target_os = "macos")]
pub(crate) fn speech_env_ready() -> bool {
    app_env_python(std::env::var("HOME").ok().as_deref())
        .and_then(|py| py.parent()?.parent().map(|env| env.join(APP_ENV_MARKER)))
        .is_some_and(|marker| marker.is_file())
}

/// Create NEXUS's speech environment (once) and install the bundled requirements into it. Blocking: minutes on a
/// first run (a few hundred MB). Errors are short sentences meant for the person, with the tail of pip's output.
#[cfg(target_os = "macos")]
pub(crate) fn install_speech_env(requirements: &Path) -> Result<(), String> {
    let home = std::env::var("HOME").map_err(|_| "Your home folder is not set.".to_string())?;
    let env_py = app_env_python(Some(&home)).ok_or_else(|| "Your home folder is not set.".to_string())?;
    let env_dir = env_py.parent().and_then(Path::parent).ok_or_else(|| "Bad environment path.".to_string())?.to_path_buf();
    let run = |cmd: &mut std::process::Command, what: &str| -> Result<(), String> {
        let out = cmd.stdin(std::process::Stdio::null()).output().map_err(|e| format!("Could not start {what}: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let err = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = err.lines().rev().take(3).collect();
        Err(format!("{what} failed: {}", tail.into_iter().rev().collect::<Vec<_>>().join(" ")))
    };
    if !env_py.is_file() {
        let base = find_python()
            .ok_or_else(|| "I need Python 3 to set up offline speech. Install it from python.org, then try again.".to_string())?;
        run(std::process::Command::new(&base).args(["-m", "venv"]).arg(&env_dir), "Creating the speech environment")?;
    }
    run(
        std::process::Command::new(&env_py)
            .args(["-m", "pip", "install", "--disable-pip-version-check", "-q", "-r"])
            .arg(requirements),
        "Installing the speech engine",
    )?;
    std::fs::write(env_dir.join(APP_ENV_MARKER), b"ok").map_err(|e| format!("Could not record the install: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_env_python_lives_in_application_support() {
        assert_eq!(
            app_env_python(Some("/Users/a")),
            Some(PathBuf::from("/Users/a/Library/Application Support/com.nexus.assistant/python-env/bin/python3"))
        );
        assert_eq!(app_env_python(Some("")), None);
        assert_eq!(app_env_python(None), None);
    }

    fn scratch_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nexus-mac-interp-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch dir");
        d
    }

    #[test]
    fn apple_stub_is_recognised_and_real_interpreters_are_not() {
        assert!(is_apple_python_stub(Path::new("/usr/bin/python3")));
        assert!(is_apple_python_stub(Path::new("/usr/bin/python")));
        assert!(!is_apple_python_stub(Path::new("/opt/homebrew/bin/python3")));
        assert!(!is_apple_python_stub(Path::new("/usr/local/bin/python3")));
        // Same file name elsewhere is not the stub.
        assert!(!is_apple_python_stub(Path::new("/usr/bin/python3.12")));
    }

    // `:`-separated PATHs and absolute /paths are Unix notions; the module only runs on a Mac.
    #[cfg(unix)]
    #[test]
    fn path_lookup_finds_the_first_existing_entry_in_order() {
        let a = scratch_dir("a");
        let b = scratch_dir("b");
        std::fs::write(b.join("python3"), b"").expect("write");
        let path = format!("{}:{}", a.display(), b.display());
        assert_eq!(path_lookup("python3", &path), Some(b.join("python3")));
        std::fs::write(a.join("python3"), b"").expect("write");
        assert_eq!(path_lookup("python3", &path), Some(a.join("python3")), "earlier PATH entry wins");
        assert_eq!(path_lookup("python3", ""), None);
        assert_eq!(path_lookup("python3", "::"), None, "empty entries are ignored, not treated as the cwd");
        assert_eq!(path_lookup("definitely-not-here", &path), None);
    }

    #[test]
    fn path_lookup_never_returns_the_apple_stub() {
        // Only meaningful where /usr/bin/python3 exists (macOS, most Linux); elsewhere it is trivially None.
        assert_eq!(path_lookup("python3", "/usr/bin"), None);
    }

    // `:`-separated PATHs and absolute /paths are Unix notions; the module only runs on a Mac.
    #[cfg(unix)]
    #[test]
    fn well_known_candidates_cover_homebrew_both_architectures_pyenv_and_python_org() {
        let v = well_known_candidates(Some("/Users/me"));
        assert_eq!(v[0], Path::new("/opt/homebrew/bin/python3"));
        assert_eq!(v[1], Path::new("/usr/local/bin/python3"));
        assert!(v.contains(&PathBuf::from("/Users/me/.pyenv/shims/python3")));
        assert!(v.iter().any(|p| p.to_string_lossy().contains("Python.framework/Versions/3.12/")));
        assert!(!v.iter().any(is_stub_ref), "the stub is never a well-known candidate");
        // No HOME: no pyenv entry, and nothing relative.
        let none = well_known_candidates(None);
        assert!(none.iter().all(|p| p.is_absolute()));
        assert!(!none.iter().any(|p| p.to_string_lossy().contains("pyenv")));
        let empty = well_known_candidates(Some(""));
        assert!(empty.iter().all(|p| p.is_absolute()));
    }

    #[test]
    fn venv_candidates_reach_the_repo_root_from_a_dev_binary() {
        let v = venv_candidates(Path::new("/r/macos/src-tauri/target/debug/nexus"));
        assert_eq!(v[0], Path::new("/r/macos/src-tauri/target/debug/.venv/bin/python3"));
        assert!(v.contains(&PathBuf::from("/r/macos/.venv/bin/python3")), "the repo root is four levels up");
        assert_eq!(v.len(), 5);
        assert!(venv_candidates(Path::new("nexus")).len() <= 1, "a bare name has no folders above it to search");
    }

    fn is_stub_ref(p: &PathBuf) -> bool {
        is_apple_python_stub(p)
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn find_python_returns_something_that_runs_on_the_ci_runner() {
        // GitHub's macOS image ships Homebrew Python, so a real interpreter must be found, and never the stub
        // without the developer tools (which would have shown a dialog).
        let p = find_python().expect("a Python on the macOS runner");
        assert!(runs(Path::new(&p)), "{p} must run");
    }
}
