//! Mise à jour depuis les releases GitHub, à la demande de l'utilisateur : dernière release publiée, fichier de
//! cette installation, vérification SHA-256 (SHA256SUMS.txt), remplacement. Aucune donnée de l'inventaire n'est envoyée.
//!
//! Update from the GitHub releases, at the user's request: latest published release, this installation's file,
//! SHA-256 check (SHA256SUMS.txt), replacement. No inventory data is sent.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::val::{get, text_or_empty};
use crate::VERSION;

pub const REPOSITORY_URL: &str = "https://github.com/Bulls64/atlas-pc-monitor";
pub const RELEASES_PAGE: &str = "https://github.com/Bulls64/atlas-pc-monitor/releases";
const LATEST_URL: &str = "https://api.github.com/repos/Bulls64/atlas-pc-monitor/releases/latest";
/// Noms inchangés depuis la 1.0.0 : les versions Python (jusqu'à la 1.3.0) se mettent à jour avec les mêmes fichiers.
/// Names unchanged since 1.0.0: the Python versions (up to 1.3.0) update themselves with the same files.
const EXE_NAME: &str = "AtlasPCMonitor.exe";
const SUMS_NAME: &str = "SHA256SUMS.txt";
const TOKEN_VARIABLE: &str = "ATLAS_GITHUB_TOKEN";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Exe,
    AppImage,
    Package,
    Source,
}

impl Mode {
    pub fn label(self) -> String {
        match self {
            Mode::Exe => tr!("fichier unique Windows"),
            Mode::AppImage => tr!("AppImage Linux"),
            Mode::Package => tr!("paquet Linux"),
            Mode::Source => tr!("sources Rust"),
        }
    }
    pub fn can_install(self) -> bool {
        matches!(self, Mode::Exe | Mode::AppImage)
    }
    pub fn manual_reason(self) -> String {
        if self == Mode::Package {
            tr!("Installée par un paquet (.deb ou .rpm), l'application ne se remplace pas elle-même : téléchargez le nouveau paquet depuis la release et installez-le avec le gestionnaire de paquets.")
        } else {
            tr!("Lancée depuis les sources, l'application ne se remplace pas elle-même : récupérez la nouvelle version (git pull) ou téléchargez-la.")
        }
    }
}

#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub page: String,
    pub notes: String,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn is_newer(&self) -> bool {
        parse_version(&self.version) > parse_version(VERSION)
    }
}

/// « v1.2.3 » → [1, 2, 3] ; ce qui suit un tiret est ignoré. — "v1.2.3" → [1, 2, 3]; anything after a dash is ignored.
pub fn parse_version(raw: &str) -> [u64; 3] {
    let head = raw.trim().split('-').next().unwrap_or_default();
    let mut numbers = head.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok());
    [numbers.next().unwrap_or(0), numbers.next().unwrap_or(0), numbers.next().unwrap_or(0)]
}

fn agent() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let provider = if cfg!(windows) { TlsProvider::NativeTls } else { TlsProvider::Rustls };
    // Certificats du système (comme un proxy d'entreprise). — System certificates (such as a company proxy's).
    let tls = TlsConfig::builder().provider(provider).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(15)))
        .tls_config(tls)
        .build()
        .into()
}

fn open(url: &str, accept: &str) -> Result<ureq::Body, String> {
    let mut request = agent()
        .get(url)
        .header("Accept", accept)
        .header("User-Agent", format!("AtlasPCMonitor/{VERSION}"))
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = std::env::var(TOKEN_VARIABLE).ok().filter(|t| !t.trim().is_empty()) {
        // ureq n'envoie pas cet en-tête à un autre hôte après une redirection. — ureq does not send it to another host when redirected.
        request = request.header("Authorization", format!("Bearer {}", token.trim()));
    }
    match request.call() {
        Ok(response) => Ok(response.into_body()),
        Err(ureq::Error::StatusCode(404)) => Err(tr!("Aucune version publiée trouvée sur GitHub (dépôt privé ou sans release).")),
        Err(ureq::Error::StatusCode(403 | 429)) => Err(tr!("GitHub limite le nombre de requêtes : réessayez dans quelques minutes.")),
        Err(ureq::Error::StatusCode(code)) => Err(tr!("GitHub a répondu par une erreur {0}.", code)),
        Err(error) => {
            crate::settings::debug(&format!("GitHub : {error}"));
            Err(tr!("GitHub est injoignable : vérifiez la connexion à Internet."))
        }
    }
}

/// Dernière release publiée ; l'erreur est déjà traduite. — Latest published release; the error is already translated.
pub fn check() -> Result<Release, String> {
    let body = open(LATEST_URL, "application/vnd.github+json")?.read_to_string().map_err(|_| tr!("Réponse de GitHub illisible."))?;
    parse_release(&body).ok_or_else(|| tr!("Réponse de GitHub illisible."))
}

pub fn parse_release(body: &str) -> Option<Release> {
    let data: Value = serde_json::from_str(body).ok()?;
    let tag = data.get("tag_name")?.as_str()?;
    let assets = crate::val::rows(&data, "assets")
        .iter()
        .filter_map(|item| {
            Some(Asset {
                name: get(item, "name").as_str()?.to_string(),
                url: get(item, "url").as_str()?.to_string(),
                size: get(item, "size").as_u64().unwrap_or(0),
            })
        })
        .collect();
    let page = text_or_empty(get(&data, "html_url"));
    Some(Release {
        version: parse_version(tag).map(|n| n.to_string()).join("."),
        page: if page.is_empty() { RELEASES_PAGE.into() } else { page },
        notes: text_or_empty(get(&data, "body")),
        assets,
    })
}

/// Section « ### English » ou « ### Français » des notes, sinon tout. — "### English" or "### Français" section, otherwise everything.
pub fn notes_for(body: &str, language: &str) -> String {
    let wanted = if language == "en" { "english" } else { "français" };
    let (mut inside, mut seen, mut lines) = (false, false, vec![]);
    for line in body.lines() {
        if let Some(title) = line.strip_prefix("### ") {
            inside = title.trim().to_lowercase() == wanted;
            seen |= inside;
        } else if inside {
            lines.push(line);
        }
    }
    if seen {
        lines.join("\n").trim().to_string()
    } else {
        body.trim().to_string()
    }
}

/// Comment l'application tourne. — How the application runs.
pub fn install_mode() -> Mode {
    if cfg!(target_os = "linux") && std::env::var_os("APPIMAGE").is_some() {
        return Mode::AppImage;
    }
    let exe = std::env::current_exe().unwrap_or_default();
    if exe.components().any(|c| c.as_os_str() == "target") {
        return Mode::Source; // cargo run / cargo build
    }
    if cfg!(windows) {
        Mode::Exe
    } else if exe.starts_with("/opt") || exe.starts_with("/usr") {
        Mode::Package
    } else {
        Mode::Source
    }
}

/// « AtlasPCMonitor-1.4.0-x86_64.AppImage » : le nom des fichiers publiés. — The name of the published files.
fn is_versioned_appimage(name: &str) -> bool {
    let version = name.strip_prefix("AtlasPCMonitor-").and_then(|rest| rest.strip_suffix("-x86_64.AppImage"));
    version.is_some_and(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_'))
}

fn asset_for(release: &Release, mode: Mode) -> Result<Asset, String> {
    let wanted = |name: &str| match mode {
        Mode::Exe => name == EXE_NAME,
        Mode::AppImage => is_versioned_appimage(name),
        _ => false,
    };
    release.assets.iter().find(|a| wanted(&a.name)).cloned().ok_or_else(|| tr!("Cette release ne contient pas de fichier pour cette installation."))
}

fn old_path(current: &Path) -> PathBuf {
    let mut name = current.as_os_str().to_os_string();
    name.push(".old");
    name.into()
}

/// Supprime l'ancien exe laissé par une mise à jour. — Removes the old exe left by an update.
pub fn cleanup() {
    if install_mode() == Mode::Exe {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::remove_file(old_path(&exe));
        }
    }
}

/// SHA256SUMS.txt (« empreinte  nom ») → {nom: empreinte}. — SHA256SUMS.txt ("hash  name") → {name: hash}.
pub fn expected_hashes(raw: &str) -> HashMap<String, String> {
    raw.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let valid = parts.len() == 2 && parts[0].len() == 64 && parts[0].chars().all(|c| c.is_ascii_hexdigit());
            valid.then(|| (parts[1].trim_start_matches('*').to_string(), parts[0].to_lowercase()))
        })
        .collect()
}

fn fetch(asset: &Asset, target: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let body = open(&asset.url, "application/octet-stream")?;
    let total = body.content_length().unwrap_or(asset.size);
    let mut reader = body.into_with_config().limit(1 << 30).reader();
    let fail = |e: std::io::Error| tr!("Mise à jour impossible : {0}", e);
    let mut out = std::fs::File::create(target).map_err(fail)?;
    let (mut digest, mut done, mut buffer) = (Sha256::new(), 0u64, vec![0u8; 256 * 1024]);
    loop {
        let n = reader.read(&mut buffer).map_err(fail)?;
        if n == 0 {
            break;
        }
        out.write_all(&buffer[..n]).map_err(fail)?;
        digest.update(&buffer[..n]);
        done += n as u64;
        progress(done, total);
    }
    Ok(digest.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Télécharge, vérifie et installe ; renvoie le programme à relancer. — Downloads, checks and installs; returns the program to restart.
pub fn install(release: &Release, mut progress: impl FnMut(u64, u64)) -> Result<PathBuf, String> {
    let mode = install_mode();
    if !mode.can_install() {
        return Err(mode.manual_reason());
    }
    let asset = asset_for(release, mode)?;
    let missing = || tr!("Empreintes absentes de la release : mise à jour refusée.");
    let sums = release.assets.iter().find(|a| a.name == SUMS_NAME).ok_or_else(missing)?;
    let current = match mode {
        Mode::AppImage => PathBuf::from(std::env::var_os("APPIMAGE").unwrap_or_default()),
        _ => std::env::current_exe().map_err(|e| e.to_string())?,
    };
    let folder = current.parent().unwrap_or(Path::new(".")).to_path_buf();
    // Téléchargé à côté de l'application : même disque, et le droit d'écrire est vérifié d'emblée.
    // Downloaded next to the application: same drive, and the right to write is checked right away.
    let staging = folder.join(format!(".atlas-update-{}", std::process::id()));
    std::fs::create_dir_all(&staging).map_err(|_| {
        tr!("Pas le droit d'écrire dans le dossier de l'application ({0}) : relancez en administrateur, ou téléchargez la nouvelle version à la main.", folder.display())
    })?;
    let result = (|| {
        let sums_path = staging.join(SUMS_NAME);
        fetch(sums, &sums_path, &mut |_, _| {})?;
        let expected = expected_hashes(&std::fs::read_to_string(&sums_path).unwrap_or_default()).remove(&asset.name).ok_or_else(missing)?;
        let file = staging.join("download");
        if fetch(&asset, &file, &mut progress)? != expected {
            return Err(tr!("Le fichier téléchargé ne correspond pas à son empreinte : mise à jour annulée."));
        }
        replace(&file, &current, &asset.name).map_err(|e| tr!("Mise à jour impossible : {0}", e))
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// Windows : l'exe en cours devient .old, le nouveau prend sa place. Linux : la nouvelle AppImage remplace l'ancienne,
/// sous son propre nom si l'ancienne portait un numéro de version. Renvoie le fichier à lancer.
/// Windows: the running exe becomes .old, the new one takes its place. Linux: the new AppImage replaces the old one,
/// under its own name if the old one carried a version number. Returns the file to start.
pub fn replace(new_file: &Path, current: &Path, new_name: &str) -> std::io::Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new_file, std::fs::Permissions::from_mode(0o755))?;
        let versioned = current.file_name().is_some_and(|name| is_versioned_appimage(&name.to_string_lossy()));
        let target = if versioned { current.with_file_name(new_name) } else { current.to_path_buf() };
        std::fs::rename(new_file, &target)?;
        if target != current {
            let _ = std::fs::remove_file(current);
        }
        Ok(target)
    }
    #[cfg(not(unix))]
    {
        let _ = new_name; // l'exe garde son nom — the exe keeps its name
        let old = old_path(current);
        let _ = std::fs::remove_file(&old);
        std::fs::rename(current, &old)?;
        std::fs::rename(new_file, current).inspect_err(|_| {
            let _ = std::fs::rename(&old, current);
        })?;
        Ok(current.to_path_buf())
    }
}

/// Lance le programme détaché de l'application. — Starts the program detached from the application.
pub fn launch(program: &Path) {
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0008 | 0x0000_0200); // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP
    }
    let _ = command.spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(names: &[&str]) -> Release {
        let assets: Vec<Value> = names.iter().map(|n| serde_json::json!({"name": n, "url": format!("https://x/{n}"), "size": 3})).collect();
        parse_release(&serde_json::json!({"tag_name": "v1.10.2", "html_url": "https://x", "body": "### English\n\nHello\n\n### Français\n\nBonjour", "assets": assets}).to_string()).unwrap()
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(parse_version("v1.10.2"), [1, 10, 2]);
        assert_eq!(parse_version("2.0-beta3"), [2, 0, 0]);
        assert!(parse_version("1.10.0") > parse_version("1.9.9"));
        assert!(parse_release("{}").is_none() && parse_release("<html>").is_none());
    }

    #[test]
    fn each_installation_gets_its_own_file() {
        let full = release(&[
            "AtlasPCMonitor-CLI.exe",
            "AtlasPCMonitor-windows.zip",
            "AtlasPCMonitor.exe",
            "AtlasPCMonitor-1.10.2-x86_64.AppImage",
            "SHA256SUMS.txt",
        ]);
        assert_eq!(asset_for(&full, Mode::Exe).unwrap().name, "AtlasPCMonitor.exe");
        assert_eq!(asset_for(&full, Mode::AppImage).unwrap().name, "AtlasPCMonitor-1.10.2-x86_64.AppImage");
        assert!(asset_for(&full, Mode::Package).is_err());
        assert!(asset_for(&release(&["AtlasPCMonitor-CLI.exe"]), Mode::Exe).is_err());
        assert!(!Mode::Package.can_install() && !Mode::Source.can_install());
    }

    #[test]
    fn notes_follow_the_language() {
        let notes = release(&[]).notes;
        assert_eq!(notes_for(&notes, "en"), "Hello");
        assert_eq!(notes_for(&notes, "fr"), "Bonjour");
        assert_eq!(notes_for("libre", "fr"), "libre");
    }

    #[test]
    fn fingerprints_ignore_invalid_lines() {
        let hash = "A".repeat(64);
        let read = expected_hashes(&format!("{hash}  a.exe\n{hash} *b.zip\nabc  c.exe\n\n"));
        assert_eq!(read.len(), 2);
        assert_eq!(read["b.zip"], "a".repeat(64));
    }

    #[test]
    fn replacement_keeps_a_working_file() {
        let folder = std::env::temp_dir().join(format!("atlas-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let write = |name: &str, text: &str| {
            let path = folder.join(name);
            std::fs::write(&path, text).unwrap();
            path
        };
        let current = write("mon-atlas", "ancien");
        assert_eq!(replace(&write("download", "nouveau"), &current, "AtlasPCMonitor-1.10.2-x86_64.AppImage").unwrap(), current);
        assert_eq!(std::fs::read_to_string(&current).unwrap(), "nouveau");
        if cfg!(windows) {
            assert_eq!(std::fs::read_to_string(old_path(&current)).unwrap(), "ancien");
        } else {
            let versioned = write("AtlasPCMonitor-1.3.0-x86_64.AppImage", "ancien");
            let target = replace(&write("download", "nouveau"), &versioned, "AtlasPCMonitor-1.10.2-x86_64.AppImage").unwrap();
            assert_eq!(target.file_name().unwrap(), "AtlasPCMonitor-1.10.2-x86_64.AppImage");
            assert!(target.exists() && !versioned.exists());
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
