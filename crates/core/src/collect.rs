//! Collecte de l'inventaire : un seul appel PowerShell/CIM (assets/inventory.ps1), normalisé.
//!
//! Inventory collection: a single PowerShell/CIM call (assets/inventory.ps1), normalized.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Map, Value};

use crate::val::{get, num, rows, text, text_or_empty, truthy};

const TIMEOUT_SECONDS: u64 = 60;
const MARKER: &str = "ATLAS:";
const SCRIPT: &str = include_str!("../assets/inventory.ps1");

const SINGLE_SECTIONS: [&str; 7] = ["machine", "bios", "secureboot", "os", "board", "memoryarray", "tpm"];
const LIST_SECTIONS: [&str; 14] =
    ["cpu", "ram", "gpu", "disks", "volumes", "bitlocker", "adapters", "network", "temperatures", "battery", "monitors", "audio", "license", "pnp"];
/// Sources que Windows ne livre en général qu'à un processus élevé.
/// Sources that Windows usually only provides to an elevated process.
pub const ADMIN_SECTIONS: [&str; 4] = ["secureboot", "tpm", "bitlocker", "temperatures"];

const VIRTUAL_MACHINES: [&str; 8] = ["virtual machine", "vmware", "virtualbox", "qemu", "kvm", "parallels", "xen", "bochs"];

/// ATLAS_FORCE_WINDOWS=1 fait croire à un poste Windows (captures et tests hors Windows).
/// ATLAS_FORCE_WINDOWS=1 pretends to be a Windows computer (screenshots and tests outside Windows).
pub fn is_windows() -> bool {
    cfg!(windows) || std::env::var_os("ATLAS_FORCE_WINDOWS").is_some()
}

/// Machine virtuelle : sa « mémoire » n'est pas faite de vraies barrettes.
/// Virtual machine: its "memory" is not made of real modules.
pub fn is_virtual(data: &Value) -> bool {
    let machine = get(data, "machine");
    let name = format!("{} {}", text_or_empty(get(machine, "Manufacturer")), text_or_empty(get(machine, "Model"))).to_lowercase();
    VIRTUAL_MACHINES.iter().any(|word| name.contains(word))
}

/// Chemin absolu de Windows PowerShell, sans dépendre du PATH. — Absolute path of Windows PowerShell, without relying on PATH.
pub fn powershell_path() -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    // « Sysnative » donne le PowerShell 64 bits à un processus 32 bits. — "Sysnative" gives a 32-bit process the 64-bit PowerShell.
    ["Sysnative", "System32"]
        .iter()
        .map(|folder| format!(r"{root}\{folder}\WindowsPowerShell\v1.0\powershell.exe"))
        .find(|path| std::path::Path::new(path).is_file())
        .unwrap_or_else(|| "powershell.exe".into())
}

pub enum RunError {
    Timeout,
    Start(String),
}
pub type RunResult = Result<(i32, String, String), RunError>;

pub fn hide_window(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Exécute le script : (code retour, sortie standard, sortie d'erreur). — Runs the script: (exit code, stdout, stderr).
pub fn run_powershell() -> RunResult {
    let utf16: Vec<u8> = SCRIPT.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut command = Command::new(powershell_path());
    command
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &STANDARD.encode(utf16)])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_window(&mut command);
    let mut child = command.spawn().map_err(|e| RunError::Start(e.to_string()))?;
    fn drain(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut buffer = vec![];
            let _ = pipe.read_to_end(&mut buffer);
            buffer
        })
    }
    let out = drain(child.stdout.take().unwrap());
    let err = drain(child.stderr.take().unwrap());
    let deadline = Instant::now() + Duration::from_secs(TIMEOUT_SECONDS);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(30)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(RunError::Timeout);
            }
            Err(e) => return Err(RunError::Start(e.to_string())),
        }
    };
    let decode = |bytes: std::thread::JoinHandle<Vec<u8>>| String::from_utf8_lossy(&bytes.join().unwrap_or_default()).into_owned();
    Ok((status.code().unwrap_or(-1), decode(out), decode(err)))
}

/// Normalise une valeur CIM (objet seul, tableau, ou enveloppe {value, Count}) en liste.
/// Normalizes a CIM value (single object, array, or {value, Count} wrapper) into a list.
fn as_rows(value: &Value) -> Vec<Value> {
    let value = if value.get("value").is_some() && value.get("Count").is_some() { get(value, "value") } else { value };
    match value {
        Value::Array(items) => items.iter().filter(|i| i.is_object()).cloned().collect(),
        Value::Object(o) if !o.is_empty() => vec![value.clone()],
        _ => vec![],
    }
}

/// Extrait l'inventaire de la sortie PowerShell (ligne « ATLAS:<base64> », ou JSON brut).
/// Extracts the inventory from the PowerShell output ("ATLAS:<base64>" line, or raw JSON).
pub fn parse_inventory(stdout: &str) -> Result<Value, String> {
    let mut source = stdout.to_string();
    if let Some(encoded) = stdout.lines().find_map(|l| l.trim().trim_start_matches('\u{feff}').strip_prefix(MARKER)) {
        let bytes = STANDARD.decode(encoded.trim()).map_err(|e| e.to_string())?;
        source = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    }
    let start = source.find('{').ok_or_else(|| tr!("aucun inventaire dans la sortie de PowerShell"))?;
    let payload: Value = serde_json::from_str(source[start..].trim_end()).map_err(|e| e.to_string())?;
    if payload.is_object() {
        Ok(payload)
    } else {
        Err(tr!("la sortie de PowerShell n'est pas un objet JSON"))
    }
}

fn normalize(payload: &Value) -> Map<String, Value> {
    let mut data = Map::new();
    data.insert("admin".into(), truthy(get(payload, "admin")).into());
    for key in SINGLE_SECTIONS {
        data.insert(key.into(), as_rows(get(payload, key)).into_iter().next().unwrap_or_else(|| json!({})));
    }
    for key in LIST_SECTIONS {
        let mut items = as_rows(get(payload, key));
        if key == "temperatures" {
            // Une zone ACPI absente renvoie des valeurs absurdes : on ne garde que le plausible.
            // A missing ACPI zone returns absurd values: only plausible ones are kept.
            items.retain(|t| num(get(t, "Celsius")).is_some_and(|c| c > 0.0 && c <= 120.0));
        }
        data.insert(key.into(), items.into());
    }
    let errors: Map<String, Value> = get(payload, "errors").as_object().into_iter().flatten().map(|(k, v)| (k.clone(), text(v).into())).collect();
    data.insert("errors".into(), errors.into());
    data
}

fn compute_memory(data: &Value) -> Value {
    let system = get(data, "os");
    let kb = |key: &str| num(get(system, key)).unwrap_or(0.0) * 1024.0;
    let (mut usable, free) = (kb("TotalVisibleMemorySize"), kb("FreePhysicalMemory"));
    let installed: f64 = rows(data, "ram").iter().map(|s| num(get(s, "Capacity")).unwrap_or(0.0)).sum();
    if usable == 0.0 {
        usable = num(get(get(data, "machine"), "TotalPhysicalMemory")).unwrap_or(0.0);
    }
    if usable == 0.0 {
        return json!({});
    }
    let used = (usable - free).max(0.0);
    json!({
        "installed": if installed != 0.0 { installed } else { usable } as i64,
        "total": usable as i64,
        "free": free as i64,
        "used": used as i64,
        "percent": crate::findings::round(used * 100.0 / usable),
    })
}

fn platform() -> (String, String) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
        let mut info: OSVERSIONINFOW = unsafe { std::mem::zeroed() };
        info.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        unsafe { windows_sys::Wdk::System::SystemServices::RtlGetVersion(&mut info) };
        let release = if info.dwBuildNumber >= 22000 { 11 } else { info.dwMajorVersion };
        let name = format!("Windows-{release}-{}.{}.{}-SP0", info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber);
        return (name, std::env::var("PROCESSOR_ARCHITECTURE").unwrap_or_else(|_| "AMD64".into()));
    }
    #[cfg(not(windows))]
    {
        let release = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
        let arch = std::env::consts::ARCH;
        (format!("Linux-{}-{arch}", release.trim()), arch.into())
    }
}

/// Ce que l'on sait sans PowerShell. — What is known without PowerShell.
pub fn base_report(note: &str) -> Value {
    let (platform, architecture) = platform();
    let mut data = json!({
        "atlas_version": crate::VERSION,
        "captured_at": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        "system": {
            "computer": gethostname::gethostname().to_string_lossy(),
            "platform": platform,
            "architecture": architecture,
        },
    });
    if !note.is_empty() {
        data["note"] = note.into();
    }
    data
}

pub fn scan() -> Value {
    // Inventaire enregistré, pour les captures et les essais. — Saved inventory, for screenshots and trials.
    if let Some(data) = std::env::var_os("ATLAS_FAKE_SCAN").and_then(|path| crate::export::load(path.as_ref()).ok()) {
        return data;
    }
    scan_with(run_powershell)
}

/// Inventaire complet ; un échec est décrit dans data["note"]. — Full inventory; a failure is described in data["note"].
pub fn scan_with(runner: impl FnOnce() -> RunResult) -> Value {
    let mut data = base_report("");
    if !is_windows() {
        data["note"] = tr!("Informations matérielles détaillées disponibles sous Windows.").into();
        return data;
    }
    let started = Instant::now();
    let (code, stdout, stderr) = match runner() {
        Ok(result) => result,
        Err(RunError::Timeout) => {
            data["note"] = tr!("La collecte a dépassé {0} s et a été interrompue. Réessayez avec « Actualiser ».", TIMEOUT_SECONDS).into();
            return data;
        }
        Err(RunError::Start(error)) => {
            data["note"] = tr!("Impossible de lancer PowerShell : {0}", error).into();
            return data;
        }
    };
    crate::settings::debug(&format!("PowerShell code={code} stdout={} stderr={:?}", stdout.len(), stderr.chars().take(2000).collect::<String>()));
    let payload = match parse_inventory(&stdout) {
        Ok(payload) => payload,
        Err(error) => {
            let detail = stderr.trim().lines().last().map(String::from).unwrap_or(error);
            data["note"] = tr!("La collecte PowerShell a échoué (code {0}) : {1}", code, detail).into();
            return data;
        }
    };
    crate::settings::debug(&format!("Inventaire brut : {payload}"));
    data.as_object_mut().unwrap().extend(normalize(&payload));
    data["memory"] = compute_memory(&data);
    data["scan_seconds"] = ((started.elapsed().as_secs_f64() * 100.0).round() / 100.0).into();
    if let Some(timings) = get(&payload, "timings").as_object() {
        let kept: Map<String, Value> = timings.iter().filter_map(|(k, v)| num(v).map(|n| (k.clone(), (n as i64).into()))).collect();
        data["timings"] = kept.into();
        data["powershell_ms"] = (num(get(&payload, "total_ms")).unwrap_or(0.0) as i64).into();
    }
    data
}
