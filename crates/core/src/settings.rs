//! Préférences de l'utilisateur (même fichier que les versions Python, jusqu'à la 1.3.0), journal et relance en administrateur.
//!
//! User preferences (same file as the Python versions, up to 1.3.0), log and restart as administrator.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{json, Value};

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("AtlasPC").join("config.json")
}

pub fn load_config() -> Value {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

pub fn save_config(config: &Value) {
    let path = config_path();
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(&path, serde_json::to_string_pretty(config).unwrap_or_default())
    };
    if let Err(error) = write() {
        warn(&format!("Préférences non enregistrées : {error}"));
    }
}

/// Langue enregistrée, sinon celle du système. — Saved language, otherwise the system's.
pub fn preferred_language() -> String {
    match load_config().get("language").and_then(Value::as_str) {
        Some(code @ ("fr" | "en")) => code.into(),
        _ => crate::i18n::system_language().into(),
    }
}

static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);

/// Ouvre le journal détaillé (--debug) ; renvoie son chemin. — Opens the detailed log (--debug); returns its path.
pub fn start_debug_log() -> Option<PathBuf> {
    let path = std::env::temp_dir().join("atlas-debug.log");
    *LOG.lock().unwrap() = Some(std::fs::File::create(&path).ok()?);
    Some(path)
}

pub fn debug(message: &str) {
    if let Some(file) = LOG.lock().unwrap().as_mut() {
        let _ = writeln!(file, "{} DEBUG {message}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}

pub fn warn(message: &str) {
    debug(message);
    eprintln!("WARNING {message}");
}

/// Relance l'application élevée (invite UAC). Vrai si la nouvelle instance a démarré.
/// Restarts the application elevated (UAC prompt). True if the new instance started.
pub fn relaunch_as_admin() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let wide = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
        let Ok(exe) = std::env::current_exe() else { return false };
        let args: Vec<String> = std::env::args().skip(1).map(|a| format!("\"{}\"", a.replace('"', "\\\""))).collect();
        let folder = std::env::current_dir().unwrap_or_default();
        let code = unsafe {
            windows_sys::Win32::UI::Shell::ShellExecuteW(
                std::ptr::null_mut(),
                wide("runas".as_ref()).as_ptr(),
                wide(exe.as_os_str()).as_ptr(),
                wide(args.join(" ").as_ref()).as_ptr(),
                wide(folder.as_os_str()).as_ptr(),
                1,
            )
        };
        return code as isize > 32;
    }
    #[cfg(not(windows))]
    false
}
