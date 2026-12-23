//! Options de la ligne de commande d'AtlasPCMonitor.exe.
//!
//! Command-line options of AtlasPCMonitor.exe.

use std::io::Write;
use std::path::PathBuf;

use crate::fiche::FicheInfo;
use crate::val::{get, truthy};
use crate::{collect, export, fiche, findings, i18n, privacy, settings, VERSION};

pub enum Outcome {
    /// ouvrir l'interface, avec un rapport éventuel — open the interface, with an optional report
    Interface(Option<PathBuf>),
    Exit(i32),
}

/// Lecture des arguments : options à valeur (`--nom valeur` ou `--nom=valeur`), drapeaux et mots.
/// Reading the arguments: options with a value (`--name value` or `--name=value`), flags and words.
#[derive(Default)]
pub struct Parsed {
    pub values: Vec<(&'static str, String)>,
    pub flags: Vec<&'static str>,
    pub words: Vec<String>,
}

/// (nom retenu, écritures acceptées) — (name kept, accepted spellings)
pub type Names = &'static [(&'static str, &'static [&'static str])];

impl Parsed {
    pub fn read(argv: &[String], with_value: Names, flags: Names) -> Result<Self, String> {
        let find = |names: Names, given: &str| names.iter().find(|(_, spellings)| spellings.contains(&given)).map(|(name, _)| *name);
        let mut parsed = Self::default();
        let mut rest = argv.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with('-') || arg == "-" {
                parsed.words.push(arg.clone());
                continue;
            }
            let (name, inline) = match arg.split_once('=') {
                Some((name, value)) if arg.starts_with("--") => (name, Some(value.to_string())),
                _ => (arg.as_str(), None),
            };
            if let Some(key) = find(with_value, name) {
                let value = inline.or_else(|| rest.next().cloned()).ok_or_else(|| tr!("option {0} : valeur attendue", name))?;
                parsed.values.push((key, value));
            } else if let Some(key) = find(flags, name).filter(|_| inline.is_none()) {
                parsed.flags.push(key);
            } else {
                return Err(tr!("argument inconnu : {0}", arg));
            }
        }
        if let Some(code) = parsed.value("lang").filter(|c| !matches!(*c, "fr" | "en")) {
            return Err(tr!("langue inconnue : {0} (en, fr)", code));
        }
        Ok(parsed)
    }
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values.iter().rev().find(|(n, _)| *n == name).map(|(_, v)| v.as_str())
    }
    pub fn text(&self, name: &str) -> String {
        self.value(name).unwrap_or_default().to_string()
    }
    pub fn has(&self, name: &str) -> bool {
        self.flags.contains(&name)
    }
}

/// Valeur de --lang, lue avant tout pour que l'aide soit déjà traduite. — Value of --lang, read first so that the help is translated.
pub fn choose_language(argv: &[String]) {
    let asked = argv
        .iter()
        .enumerate()
        .find_map(|(i, arg)| arg.strip_prefix("--lang=").map(String::from).or_else(|| (arg == "--lang").then(|| argv.get(i + 1).cloned()).flatten()));
    i18n::set_language(&asked.unwrap_or_else(settings::preferred_language));
}

const VALUES: Names = &[
    ("output", &["-o", "--output"]),
    ("technicien", &["--technicien"]),
    ("client", &["--client"]),
    ("reference", &["--reference"]),
    ("lang", &["--lang"]),
];
const FLAGS: Names = &[
    ("json", &["--json"]),
    ("text", &["--text"]),
    ("html", &["--html"]),
    ("pdf", &["--pdf"]),
    ("fiche", &["--fiche"]),
    ("anonyme", &["--anonyme"]),
    ("debug", &["--debug"]),
    ("version", &["--version"]),
    ("help", &["-h", "--help"]),
];

fn help() -> String {
    let lines = [
        (
            "rapport.json",
            tr!("rapport JSON d'Atlas PC Monitor à ouvrir ou à convertir au lieu d'analyser ce poste (seul usage possible hors Windows)"),
        ),
        ("--json", tr!("imprime l'inventaire en JSON, sans interface")),
        ("--text", tr!("imprime le rapport texte, sans interface")),
        ("--html", tr!("imprime le rapport HTML, sans interface")),
        ("--pdf", tr!("enregistre le rapport en PDF, sans interface (avec -o)")),
        ("--fiche", tr!("fiche d'intervention HTML imprimable, sans interface")),
        ("--anonyme", tr!("masque nom du poste, numéros de série, MAC et IP")),
        ("--technicien", tr!("nom du technicien sur la fiche")),
        ("--client", tr!("nom du client sur la fiche")),
        ("--reference", tr!("référence de l'intervention sur la fiche")),
        ("-o, --output", tr!("écrit le rapport dans ce fichier (.json, .pdf, .html ou .txt)")),
        ("--debug", tr!("journal détaillé dans le dossier temporaire (atlas-debug.log)")),
        ("--lang en|fr", tr!("langue de l'interface et des rapports (par défaut : préférence enregistrée, sinon celle du système)")),
    ];
    let options: String = lines.iter().map(|(name, about)| format!("  {name:<14} {about}\n")).collect();
    format!("{}\n\n{options}", tr!("Atlas PC Monitor — inventaire matériel Windows."))
}

/// Une application Windows n'a pas de console : on reprend celle du terminal qui l'a lancée, s'il y en a une.
/// A Windows application has no console: take over the one of the terminal that started it, if any.
fn attach_console() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(u32::MAX);
        windows_sys::Win32::System::Console::SetConsoleOutputCP(65001);
    }
}

pub fn run(argv: &[String]) -> Outcome {
    choose_language(argv);
    if !argv.is_empty() {
        attach_console();
    }
    let args = match Parsed::read(argv, VALUES, FLAGS) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("{error}\n\n{}", help());
            return Outcome::Exit(2);
        }
    };
    if args.has("help") {
        print!("{}", help());
        return Outcome::Exit(0);
    }
    if args.has("version") {
        println!("Atlas PC Monitor {VERSION}");
        return Outcome::Exit(0);
    }
    if args.has("debug") {
        if let Some(path) = settings::start_debug_log() {
            eprintln!("{}", tr!("Journal de débogage : {0}", path.display()));
        }
    }
    let output = args.value("output").map(PathBuf::from);
    if args.has("pdf") && output.is_none() {
        eprintln!("{}", tr!("--pdf demande un fichier de sortie : -o rapport.pdf"));
        return Outcome::Exit(2);
    }
    let forced = ["json", "text", "html", "pdf", "fiche"].into_iter().find(|name| args.has(name));
    let report = args.words.first().map(PathBuf::from);
    if forced.is_none() && output.is_none() {
        return Outcome::Interface(report);
    }
    let mut data = match &report {
        Some(path) => match export::load(path) {
            Ok(data) => data,
            Err(error) => {
                eprintln!("{}", tr!("Rapport illisible : {0} ({1})", path.display(), error));
                return Outcome::Exit(2);
            }
        },
        None => collect::scan(),
    };
    if args.has("anonyme") {
        data = privacy::anonymize(&data);
    }
    let kind = match forced {
        Some("text") => "txt",
        Some(other) => other,
        None => "",
    };
    let content = |kind: &str| match kind {
        "fiche" => {
            let info = FicheInfo {
                technician: args.text("technicien"),
                client: args.text("client"),
                reference: args.text("reference"),
                ..Default::default()
            };
            fiche::to_html(&data, &info, &findings::analyze(&data))
        }
        other => export::render(&data, other),
    };
    match output {
        Some(path) => {
            let mut target = if forced.is_some() { path } else { export::resolve_path(&path) };
            let kind = if kind.is_empty() { export::extension(&target) } else { kind.to_string() };
            let written = if kind == "pdf" {
                target.set_extension("pdf");
                crate::pdf::write(&data, &target)
            } else {
                std::fs::write(&target, content(&kind))
            };
            if let Err(error) = written {
                eprintln!("{}", tr!("Impossible d'écrire {0} : {1}", target.display(), error));
                return Outcome::Exit(2);
            }
            let saved =
                if kind == "fiche" { tr!("Fiche enregistrée : {0}", target.display()) } else { tr!("Rapport enregistré : {0}", target.display()) };
            eprintln!("{saved}");
        }
        None => {
            let _ = writeln!(std::io::stdout(), "{}", content(kind).trim_end_matches('\n'));
        }
    }
    Outcome::Exit(if collection_failed(&data) { 1 } else { 0 })
}

/// Sous Windows, un inventaire sans section « os » est un échec de collecte. — On Windows, an inventory without "os" is a failure.
pub fn collection_failed(data: &serde_json::Value) -> bool {
    truthy(get(data, "note")) && data.get("os").is_none() && collect::is_windows()
}
