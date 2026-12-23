//! Version terminal d'Atlas PC Monitor : le même diagnostic, affiché dans la console, sans interface graphique.
//!
//! Terminal version of Atlas PC Monitor: the same diagnosis, shown in the console, with no graphical interface.

use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

use atlas_core::args::{choose_language, collection_failed, Names, Parsed};
use atlas_core::fiche::{self, FicheInfo};
use atlas_core::findings::{self as F, Level};
use atlas_core::formatting as f;
use atlas_core::i18n::{catalog, translate};
use atlas_core::pages::{self, fold, DETAIL_PAGES};
use atlas_core::val::{get, text_or_empty, truthy};
use atlas_core::{collect, export, model, privacy, tr, VERSION};
use serde_json::Value;

const PROG: &str = "atlas-cli";

fn level_code(level: Level) -> &'static str {
    ["1;31", "1;33", "36", "32"][level as usize]
}

/// Erreur d'utilisation, déjà traduite : code de sortie 2. — Usage error, already translated: exit code 2.
type Outcome = Result<i32, String>;

// ---------------------------------------------------------------------- affichage / display

struct Terminal {
    color: bool,
    width: usize,
    out: String,
}

fn size_of(value: &str) -> usize {
    value.chars().count()
}

/// Coupe un paragraphe aux espaces ; un mot trop long est coupé net. — Wraps a paragraph at spaces; a word too long is cut.
fn wrap(paragraph: &str, width: usize) -> Vec<String> {
    let (mut lines, mut line) = (vec![], String::new());
    for word in paragraph.split_whitespace() {
        let mut word = word.to_string();
        if !line.is_empty() && size_of(&line) + 1 + size_of(&word) > width && size_of(&word) <= width {
            lines.push(std::mem::take(&mut line));
        }
        while size_of(&word) > width {
            let room = if line.is_empty() { width } else { width.saturating_sub(size_of(&line) + 1) };
            let head: String = word.chars().take(room).collect();
            word = word.chars().skip(room).collect();
            line = [line.as_str(), &head].iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(" ");
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    lines.push(line);
    lines
}

impl Terminal {
    fn new(no_color: bool) -> Self {
        let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
        let color = !no_color && ((std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()) || set("FORCE_COLOR"));
        let columns = std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).or_else(console_width).unwrap_or(100);
        Self { color: color && enable_ansi(), width: columns.clamp(60, 120), out: String::new() }
    }

    fn paint(&self, value: &str, code: &str) -> String {
        if self.color && !value.is_empty() && !code.is_empty() {
            format!("\x1b[{code}m{value}\x1b[0m")
        } else {
            value.into()
        }
    }

    fn line(&mut self, value: &str) {
        self.out.push_str(value);
        self.out.push('\n');
    }

    fn painted(&mut self, value: &str, code: &str) {
        let line = self.paint(value, code);
        self.line(&line);
    }

    /// Paragraphe coupé à la largeur ; `suffix` (texte, largeur visible) suit la dernière ligne.
    /// Paragraph wrapped to the width; `suffix` (text, visible width) follows the last line.
    fn wrapped(&mut self, value: &str, indent: usize, first: &str, code: &str, suffix: (String, usize)) {
        let width = self.width.saturating_sub(indent).max(30);
        let mut lines: Vec<String> = value.lines().flat_map(|p| wrap(p, width)).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        if suffix.1 > 0 && size_of(lines.last().unwrap()) + suffix.1 > width {
            lines.push(String::new());
        }
        let last = lines.len() - 1;
        for (i, part) in lines.iter().enumerate() {
            let head = if i == 0 { first.to_string() } else { " ".repeat(indent) };
            let line = format!("{head}{}{}", self.paint(part, code), if i == last { &suffix.0 } else { "" });
            self.line(line.trim_end());
        }
    }

    fn heading(&mut self, value: &str) {
        self.line("");
        self.painted(&value.to_uppercase(), "1;33");
    }

    /// Libellés alignés, valeurs coupées sous elles-mêmes, niveau facultatif. — Aligned labels, values wrapped under themselves, optional level.
    fn rows(&mut self, rows: &[(String, String, Option<Level>)], indent: usize) {
        let label_width = rows.iter().map(|r| size_of(&r.0)).max().unwrap_or(0).min(34).min(self.width / 3);
        for (label, value, level) in rows {
            let mut head = format!("{}{}  ", " ".repeat(indent), self.paint(&format!("{label:<label_width$}"), "2"));
            if size_of(label) > label_width {
                let alone = format!("{}{}", " ".repeat(indent), self.paint(label, "2"));
                self.line(&alone);
                head = " ".repeat(indent + label_width + 2);
            }
            let suffix = level.map(|l| (format!("  {}", self.badge(l)), 4 + size_of(&l.label()))).unwrap_or_default();
            self.wrapped(value, indent + label_width + 2, &head, "", suffix);
        }
    }

    fn badge(&self, level: Level) -> String {
        self.paint(&format!("● {}", level.label()), level_code(level))
    }
}

fn enable_ansi() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Console::*;
        let (handle, mut mode) = (GetStdHandle(STD_OUTPUT_HANDLE), 0);
        SetConsoleOutputCP(65001);
        return GetConsoleMode(handle, &mut mode) != 0 && SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0;
    }
    #[cfg(not(windows))]
    true
}

fn console_width() -> Option<usize> {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Console::*;
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        let known = GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info) != 0;
        return known.then(|| (info.srWindow.Right - info.srWindow.Left + 1) as usize);
    }
    #[cfg(not(windows))]
    {
        let size = std::process::Command::new("stty").arg("size").stdin(std::fs::File::open("/dev/tty").ok()?).output().ok()?;
        String::from_utf8_lossy(&size.stdout).split_whitespace().nth(1)?.parse().ok()
    }
}

// ---------------------------------------------------------------------- pages

fn slug(name: &str) -> String {
    fold(name).replace([' ', '_'], "-")
}

fn page_list() -> Vec<String> {
    DETAIL_PAGES.iter().map(|page| slug(&translate(page))).collect()
}

/// Nom d'une page en français ou en anglais, ou son début. — Name of a page in French or in English, or its start.
fn find_page(name: &str) -> Result<&'static str, String> {
    let wanted = slug(name);
    let slugs: Vec<(String, &'static str)> =
        DETAIL_PAGES.iter().flat_map(|page| [(slug(page), *page), (slug(catalog().get(*page).map(String::as_str).unwrap_or(page)), *page)]).collect();
    if let Some((_, page)) = slugs.iter().find(|(s, _)| *s == wanted) {
        return Ok(page);
    }
    let mut matches: Vec<&'static str> = slugs.iter().filter(|(s, _)| s.starts_with(&wanted)).map(|(_, p)| *p).collect();
    matches.dedup();
    match matches[..] {
        [page] => Ok(page),
        _ => Err(tr!("Page inconnue : {0}. Pages : {1}", name, page_list().join(", "))),
    }
}

// ---------------------------------------------------------------------- commandes / commands

fn show_header(t: &mut Terminal, data: &Value) {
    let computer = f::clean(get(get(data, "system"), "computer"));
    let (title, sub) = model::page_heading(data, "Système");
    t.painted(&format!("ATLAS PC MONITOR {VERSION}"), "1;33");
    t.painted(if computer == f::EMPTY { &title } else { &computer }, "1");
    if title != computer {
        t.line(&f::dots(&[title, sub]));
    }
    let stamp = if truthy(get(data, "captured_at")) { tr!("Analyse du {0}", f::fmt_stamp(get(data, "captured_at"))) } else { String::new() };
    let masked = if truthy(get(data, "anonymized")) { tr!("identifiants masqués (mode partage)") } else { String::new() };
    let meta = f::dots(&[stamp, masked]);
    if !meta.is_empty() {
        t.painted(&meta, "2");
    }
    if let Some(note) = export::note(data) {
        t.line("");
        t.wrapped(&note, 2, "  ", "33", Default::default());
    }
}

fn summary(t: &mut Terminal, data: &Value) {
    show_header(t, data);
    let found = F::analyze(data);
    t.heading(&tr!("Constats — {0}", F::summary_text(&found)));
    let urgent: Vec<_> = found.iter().filter(|i| i.is_alert()).collect();
    let width = urgent.iter().map(|i| size_of(&i.label())).max().unwrap_or(0) + 2;
    for item in &urgent {
        let first = format!("  {}{}", t.badge(item.level), " ".repeat(width - size_of(&item.label())));
        t.wrapped(&item.title, 4 + width, &first, "", Default::default());
    }
    if urgent.is_empty() && !found.is_empty() {
        let fine = format!("  {}", t.paint(&tr!("Rien à corriger ni à surveiller."), "32"));
        t.line(&fine);
    }
    let count = |level, text: String| if F::count(&found, level) > 0 { text } else { String::new() };
    let rest = f::dots(&[count(F::INFO, tr!("{0} à noter", F::count(&found, F::INFO))), count(F::OK, tr!("{0} OK", F::count(&found, F::OK)))]);
    if !rest.is_empty() {
        t.painted(&tr!("  Et aussi : {0}. Détail et conseils : {1} constats", rest, PROG), "2");
    }
    t.heading(&tr!("Composants"));
    let chips = model::board_chips(data, &found);
    let mut rows = vec![];
    for chip in ["cpu", "ram", "disks", "gpu", "net", "battery", "bios"].iter().filter_map(|key| chips.iter().find(|c| c.key == *key)) {
        let value = f::dots(&[vec![chip.title.clone()], chip.lines.clone()].concat());
        let name = if chip.key == "bios" { "BIOS".into() } else { translate(chip.page) };
        rows.push((name, if value.is_empty() { f::EMPTY.into() } else { value }, chip.level.filter(|l| matches!(l, F::FIX | F::WATCH))));
    }
    t.rows(&rows, 2);
    t.line("");
    t.painted(&tr!("Détail : {0} page <nom> · pages : {1}", PROG, page_list().join(", ")), "2");
}

fn all_findings(t: &mut Terminal, data: &Value, fail_on: Option<&str>) -> i32 {
    show_header(t, data);
    let found = F::analyze(data);
    t.heading(&tr!("Constats — {0}", F::summary_text(&found)));
    for item in &found {
        t.line("");
        let line = format!("  {}  {}{}", t.badge(item.level), t.paint(&item.title, "1"), t.paint(&format!("  · {}", translate(item.topic)), "2"));
        t.line(&line);
        if !item.detail.is_empty() {
            t.wrapped(&item.detail, 4, "    ", "", Default::default());
        }
        if !item.advice.is_empty() {
            let first = format!("    {}", t.paint("→ ", "36"));
            t.wrapped(&item.advice, 6, &first, "", Default::default());
        }
    }
    let limit = match fail_on {
        Some("fix") => F::FIX,
        Some(_) => F::WATCH,
        None => return 0,
    };
    if found.iter().any(|i| i.level <= limit) {
        3
    } else {
        0
    }
}

fn show_page(t: &mut Terminal, data: &Value, page: &str) {
    let (title, sub) = model::page_heading(data, page);
    t.line("");
    let line = t.paint(&format!("━━ {} ", translate(page).to_uppercase()), "1;33") + &t.paint(&title, "1");
    t.line(&line);
    if !sub.is_empty() {
        t.painted(&format!("   {sub}"), "2");
    }
    for section in pages::build_page(data, page) {
        t.line("");
        let line = format!("  {}", t.paint(&section.title, "1;36"));
        t.line(&line);
        let empty = section.rows.is_empty();
        t.rows(&section.rows.into_iter().map(|r| (r.label, r.value, None)).collect::<Vec<_>>(), 4);
        if empty || !section.note.is_empty() {
            let note = if section.note.is_empty() { tr!("Aucune information détectée.") } else { section.note };
            t.wrapped(&note, 4, "    ", "2", Default::default());
        }
        if !section.tip.is_empty() {
            let first = format!("    {}", t.paint("→ ", "36"));
            t.wrapped(&section.tip, 6, &first, "2", Default::default());
        }
    }
}

fn search(t: &mut Terminal, data: &Value, query: &str) -> i32 {
    let hits = pages::search(data, query);
    t.line(&tr!("{0} résultat(s) pour « {1} »", hits.len(), query));
    let code = if hits.is_empty() { 1 } else { 0 };
    let mut groups: Vec<(String, Vec<_>)> = vec![];
    for (page, section, row) in hits {
        let place = format!("{} › {section}", translate(page));
        let row = (row.label, row.value, None);
        match groups.iter_mut().find(|(p, _)| *p == place) {
            Some((_, rows)) => rows.push(row),
            None => groups.push((place, vec![row])),
        }
    }
    for (place, rows) in groups {
        t.line("");
        let line = format!("  {}", t.paint(&place, "1;36"));
        t.line(&line);
        t.rows(&rows, 4);
    }
    code
}

fn compare(t: &mut Terminal, data: &Value, path: &str) -> Outcome {
    let before = load(path)?;
    let changes = pages::diff_reports(&before, data);
    let when = if truthy(get(&before, "captured_at")) { f::fmt_stamp(get(&before, "captured_at")) } else { path.into() };
    t.line(&tr!("Comparaison avec le rapport du {0} : {1} changement(s)", when, changes.len()));
    let mut last = String::new();
    for [place, label, old, new] in changes {
        if place != last {
            t.line("");
            let line = format!("  {}", t.paint(&place, "1;36"));
            t.line(&line);
            last = place;
        }
        let line = format!("    {}", t.paint(&label, "1"));
        t.line(&line);
        for (value, sign, code) in [(old, "− ", "31"), (new, "+ ", "32")] {
            let first = format!("      {}", t.paint(sign, code));
            t.wrapped(&value, 8, &first, code, Default::default());
        }
    }
    Ok(0)
}

fn load(path: &str) -> Result<Value, String> {
    export::load(Path::new(path)).map_err(|error| tr!("Rapport illisible : {0} ({1})", path, error))
}

// ---------------------------------------------------------------------- arguments

const VALUES: Names = &[
    ("rapport", &["-r", "--rapport"]),
    ("lang", &["--lang"]),
    ("fail-on", &["--fail-on"]),
    ("technicien", &["--technicien"]),
    ("client", &["--client"]),
    ("reference", &["--reference"]),
];
const FLAGS: Names = &[
    ("anonyme", &["--anonyme", "--partage"]),
    ("no-color", &["--no-color", "--sans-couleur"]),
    ("version", &["--version"]),
    ("help", &["-h", "--help"]),
];

fn help() -> String {
    let commands = [
        ("summary, resume", tr!("résumé : poste, constats, composants (par défaut)")),
        ("findings, constats", tr!("tous les constats, avec leurs conseils")),
        ("show, page, voir", tr!("pages de détail : memoire, stockage… ou all")),
        ("pages", tr!("liste des pages de détail")),
        ("search, chercher", tr!("recherche dans toutes les pages")),
        ("compare, comparer", tr!("ce qui a changé depuis un rapport JSON antérieur")),
        ("export, exporter", tr!("enregistre le rapport (.pdf, .html, .json ou .txt)")),
        ("sheet, fiche", tr!("fiche d'intervention HTML imprimable")),
        ("json", tr!("inventaire complet en JSON sur la sortie standard")),
        ("", String::new()),
        ("-r, --rapport", tr!("rapport JSON à afficher au lieu d'analyser ce poste (seul usage possible hors Windows)")),
        ("--partage", tr!("masque nom du poste, numéros de série, MAC et IP")),
        ("--lang en|fr", tr!("langue de l'affichage")),
        ("--sans-couleur", tr!("sans couleurs (aussi avec la variable NO_COLOR)")),
        ("--fail-on", tr!("code de sortie 3 s'il y a un constat à corriger (fix) ou à surveiller (watch)")),
    ];
    let lines: String = commands.iter().map(|(name, about)| format!("  {name:<20} {about}").trim_end().to_string() + "\n").collect();
    format!("{}\n\n{lines}", tr!("Atlas PC Monitor en terminal : inventaire et diagnostic du poste."))
}

fn inventory(args: &Parsed) -> Result<Value, String> {
    let data = match args.value("rapport") {
        Some(path) => load(path)?,
        None if !collect::is_windows() => return Err(tr!("Hors Windows, ouvrez un rapport fait sous Windows : {0} -r poste.json", PROG)),
        None => {
            if std::io::stderr().is_terminal() {
                eprintln!("{}", tr!("Analyse du poste en cours…"));
            }
            collect::scan()
        }
    };
    Ok(if args.has("anonyme") { privacy::anonymize(&data) } else { data })
}

fn execute(t: &mut Terminal, argv: &[String]) -> Outcome {
    let args = Parsed::read(argv, VALUES, FLAGS).map_err(|error| format!("{error}\n\n{}", help()))?;
    if args.has("help") {
        t.line(help().trim_end());
        return Ok(0);
    }
    if args.has("version") {
        t.line(&format!("Atlas PC Monitor {VERSION}"));
        return Ok(0);
    }
    let fail_on = args.value("fail-on").filter(|_| true);
    if fail_on.is_some_and(|l| l != "fix" && l != "watch") {
        return Err(help());
    }
    let (command, words) = args.words.split_first().map(|(c, w)| (c.as_str(), w)).unwrap_or(("summary", &[]));
    let first = || words.first().cloned().ok_or_else(help);
    if command == "pages" {
        t.line(&tr!("Pages de détail ({0} page <nom>, ou « all » pour toutes) :", PROG));
        t.rows(&DETAIL_PAGES.iter().map(|page| (slug(&translate(page)), translate(page), None)).collect::<Vec<_>>(), 2);
        return Ok(0);
    }
    let known = [
        "summary", "resume", "findings", "constats", "show", "page", "voir", "search", "chercher", "compare", "comparer", "export", "exporter",
        "sheet", "fiche", "json",
    ];
    if !known.contains(&command) {
        return Err(format!("{}\n\n{}", tr!("argument inconnu : {0}", command), help()));
    }
    let data = inventory(&args)?;
    let code = match command {
        "findings" | "constats" => all_findings(t, &data, fail_on),
        "show" | "page" | "voir" => {
            let all = words.is_empty() || words.iter().any(|w| matches!(fold(w).as_str(), "all" | "tout" | "toutes"));
            let pages = if all { DETAIL_PAGES.to_vec() } else { words.iter().map(|w| find_page(w)).collect::<Result<_, _>>()? };
            show_header(t, &data);
            pages.iter().for_each(|page| show_page(t, &data, page));
            0
        }
        "search" | "chercher" => {
            first()?;
            search(t, &data, &words.join(" "))
        }
        "compare" | "comparer" => compare(t, &data, &first()?)?,
        "export" | "exporter" => {
            let file = first()?;
            let target = export::save(&data, Path::new(&file)).map_err(|error| tr!("Impossible d'écrire {0} : {1}", file, error))?;
            eprintln!("{}", tr!("Rapport enregistré : {0}", target.display()));
            0
        }
        "sheet" | "fiche" => {
            let target = PathBuf::from(first()?).with_extension("html");
            let info = FicheInfo {
                technician: args.text("technicien"),
                client: args.text("client"),
                reference: args.text("reference"),
                ..Default::default()
            };
            std::fs::write(&target, fiche::to_html(&data, &info, &F::analyze(&data)))
                .map_err(|error| tr!("Impossible d'écrire {0} : {1}", target.display(), error))?;
            eprintln!("{}", tr!("Fiche enregistrée : {0}", target.display()));
            0
        }
        "json" => {
            t.line(&export::to_json(&data));
            0
        }
        _ => {
            summary(t, &data);
            0
        }
    };
    let failed = args.value("rapport").is_none() && collection_failed(&data) && !text_or_empty(get(&data, "note")).is_empty();
    Ok(if failed { 1 } else { code })
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    choose_language(&argv);
    let no_color = argv.iter().any(|a| a == "--no-color" || a == "--sans-couleur");
    let mut terminal = Terminal::new(no_color);
    let code = execute(&mut terminal, &argv).unwrap_or_else(|error| {
        eprintln!("{}", error.trim_end());
        2
    });
    // Une sortie coupée (| head) n'est pas une erreur. — Output cut short (| head) is not an error.
    let _ = std::io::stdout().write_all(terminal.out.as_bytes());
    std::process::exit(code);
}
