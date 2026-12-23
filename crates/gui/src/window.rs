//! Fenêtre principale d'Atlas PC Monitor (GPUI), au look BAUSTECH PC.
//!
//! Main window of Atlas PC Monitor (GPUI), with the BAUSTECH PC look.

use std::path::{Path, PathBuf};
use std::time::Duration;

use atlas_core::fiche::{self, FicheInfo};
use atlas_core::findings::{analyze, count, Finding, Level, FIX, WATCH};
use atlas_core::formatting::{fmt_number, fmt_stamp};
use atlas_core::i18n::{self, translate};
use atlas_core::pages::{self, FINDINGS, OVERVIEW};
use atlas_core::update::{self, Release};
use atlas_core::val::{get, num, text_or_empty, truthy};
use atlas_core::{changelog, collect, export, model, privacy, settings, tr, VERSION};
use gpui::prelude::*;
use gpui::*;
use gpui_base::{Scrollbar, ScrollbarMode};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::Root;
use serde_json::{json, Value};

use crate::dialogs::{self, CompareDialog, FicheDialog, SettingsDialog, WhatsNewDialog};
use crate::screens::{self, View};
use crate::theme::{self, color, p};
use crate::widgets::*;

actions!(atlas, [Refresh, Find, OpenReport, CopyRows]);

/// Largeur à partir de laquelle l'en-tête affiche le nom complet et les libellés des boutons.
/// Width from which the header shows the full name and the button labels.
const WIDE: f32 = 1010.;

/// Menu contextuel : (libellé, texte à copier, message). — Context menu: (label, text to copy, message).
type MenuItem = (String, String, String);

pub struct Menu {
    window: WindowId,
    at: Point<Pixels>,
    items: Vec<MenuItem>,
}

pub struct MainWindow {
    pub config: Value,
    pub findings: Vec<Finding>,
    pub selection: Selection,
    pub fiche_info: FicheInfo,
    pub release: Option<Release>,
    /// fenêtres secondaires ouvertes — open secondary windows
    pub fiche_window: Option<AnyWindowHandle>,
    settings_window: Option<AnyWindowHandle>,
    news_window: Option<AnyWindowHandle>,
    data: Value,
    /// copie masquée, en mode partage — masked copy, in sharing mode
    masked: Option<Value>,
    sharing: bool,
    page: &'static str,
    query: String,
    /// nom du rapport affiché ; vide = inventaire de ce poste — name of the report shown; empty = this computer's inventory
    source: String,
    scanning: bool,
    flash: Option<String>,
    pub menu: Option<Menu>,
    search: Entity<InputState>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    side_scroll: ScrollHandle,
    side_bar: bool,
    flash_task: Task<()>,
    search_task: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl MainWindow {
    pub fn new(report: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut config = settings::load_config();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(tr!("Rechercher…   Ctrl+F")));
        let typed = cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_task = cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_millis(200)).await;
                    let _ = this.update(cx, |this, cx| this.run_search(cx));
                });
            }
        });
        let resized = cx.observe_window_bounds(window, |_, _, cx| cx.notify());
        let show_news = changelog::should_show(&mut config);
        settings::save_config(&config);
        let focus = cx.focus_handle();
        focus.focus(window, cx); // pas le champ de recherche au démarrage — not the search field at startup
        let mut this = Self {
            sharing: truthy(get(&config, "sharing")),
            fiche_info: FicheInfo { technician: text_or_empty(get(&config, "technician")), ..Default::default() },
            findings: vec![],
            selection: Selection::default(),
            release: None,
            fiche_window: None,
            settings_window: None,
            news_window: None,
            data: Value::Null,
            masked: None,
            page: OVERVIEW,
            query: String::new(),
            source: String::new(),
            scanning: false,
            flash: None,
            menu: None,
            search,
            focus,
            scroll: ScrollHandle::new(),
            side_scroll: ScrollHandle::new(),
            side_bar: false,
            flash_task: Task::ready(()),
            search_task: Task::ready(()),
            _subscriptions: vec![typed, resized],
            config,
        };
        match report {
            Some(path) => this.open_report(&path, window, cx),
            None => this.refresh(cx),
        }
        if truthy(get(&this.config, "check_updates")) {
            // Recherche au démarrage (option) : silencieuse en cas d'échec. — Check at startup (option): silent on failure.
            cx.spawn(async move |this, cx| {
                if let Ok(release) = cx.background_executor().spawn(async { update::check() }).await {
                    let _ = this.update(cx, |this, cx| {
                        if release.is_newer() {
                            this.flash(tr!("Mise à jour disponible : version {0}", release.version), cx);
                        }
                        this.release = Some(release);
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        if show_news {
            this.open_whats_new(cx);
        }
        this
    }

    // ------------------------------------------------------------------ données / data

    /// Inventaire tel qu'il est affiché et partagé : masqué en mode partage.
    /// Inventory as it is displayed and shared: masked in sharing mode.
    pub fn shown(&self) -> &Value {
        self.masked.as_ref().filter(|_| self.sharing).unwrap_or(&self.data)
    }

    fn show(&mut self, data: Value, cx: &mut Context<Self>) {
        self.findings = analyze(&data);
        self.masked = Some(privacy::anonymize(&data));
        self.data = data;
        self.page = OVERVIEW;
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.scanning || !collect::is_windows() {
            return;
        }
        self.scanning = true;
        cx.spawn(async move |this, cx| {
            let data = cx.background_executor().spawn(async { collect::scan() }).await;
            let _ = this.update(cx, |this, cx| {
                this.source.clear();
                this.scanning = false;
                this.show(data, cx);
            });
        })
        .detach();
        cx.notify();
    }

    /// Affiche un rapport JSON fait sur un autre poste (ou plus tôt sur celui-ci).
    /// Shows a JSON report made on another computer (or earlier on this one).
    pub fn open_report(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if self.scanning {
            return;
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match export::load(path) {
            Ok(data) => {
                self.source = name;
                self.show(data, cx);
            }
            Err(error) => dialogs::message(tr!("Rapport illisible"), format!("{name} : {error}"), true, window, cx),
        }
    }

    pub fn pick_report(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.scanning {
            return;
        }
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(window)
            .set_title(tr!("Ouvrir un rapport JSON d'Atlas PC Monitor"))
            .add_filter(tr!("Rapport JSON"), &["json"])
            .pick_file();
        cx.spawn_in(window, async move |this, cx| {
            if let Some(file) = dialog.await {
                let _ = this.update_in(cx, |this, window, cx| this.open_report(file.path(), window, cx));
            }
        })
        .detach();
    }

    // ------------------------------------------------------------------ navigation

    pub fn open_page(&mut self, page: &'static str, cx: &mut Context<Self>) {
        self.page = page;
        self.menu = None;
        self.selection = Selection::default();
        self.scroll.set_offset(point(px(0.), px(0.)));
        if !self.query.is_empty() {
            self.query.clear();
            self.clear_search(cx);
        }
        cx.notify();
    }

    fn clear_search(&mut self, cx: &mut Context<Self>) {
        let search = self.search.clone();
        cx.defer(move |cx| {
            if let Some(window) = cx.windows().first().copied() {
                let _ = window.update(cx, |_, window, cx| search.update(cx, |s, cx| s.set_value("", window, cx)));
            }
        });
    }

    fn run_search(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).value().trim().to_string();
        if query != self.query {
            self.query = query;
            self.scroll.set_offset(point(px(0.), px(0.)));
            cx.notify();
        }
    }

    // ------------------------------------------------------------------ messages et copie / messages and copy

    pub fn flash(&mut self, message: String, cx: &mut Context<Self>) {
        self.flash = Some(message);
        self.flash_task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(2500)).await;
            let _ = this.update(cx, |this, cx| {
                this.flash = None;
                cx.notify();
            });
        });
        cx.notify();
    }

    pub fn copy(&mut self, value: String, message: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(value));
        self.flash(message, cx);
    }

    pub fn copy_rows(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((lines, n)) = self.selection.copied_text() else { return false };
        self.copy(lines, tr!("{0} ligne(s) copiée(s)", n), cx);
        true
    }

    pub fn open_menu(&mut self, window: WindowId, at: Point<Pixels>, items: Vec<MenuItem>, cx: &mut Context<Self>) {
        self.menu = Some(Menu { window, at, items });
        cx.notify();
    }

    fn copy_report(&mut self, cx: &mut Context<Self>) {
        self.copy(export::to_text(self.shown()), tr!("Rapport copié"), cx);
    }

    // ------------------------------------------------------------------ export et comparaison / export and comparison

    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut dialog =
            rfd::AsyncFileDialog::new().set_parent(window).set_title(tr!("Exporter le rapport")).set_file_name(chrono_name("atlas-pc-monitor-"));
        for (extension, name) in export::FORMATS {
            dialog = dialog.add_filter(translate(name), &[extension]);
        }
        let (dialog, data) = (dialog.save_file(), self.shown().clone());
        cx.spawn_in(window, async move |this, cx| {
            let Some(file) = dialog.await else { return };
            let result = cx.background_executor().spawn(async move { export::save(&data, file.path()) }).await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok(target) => this.flash(tr!("Rapport enregistré : {0}", target.file_name().unwrap_or_default().to_string_lossy()), cx),
                Err(error) => dialogs::message(tr!("Export impossible"), error.to_string(), true, window, cx),
            });
        })
        .detach();
    }

    fn compare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(window)
            .set_title(tr!("Choisir un rapport JSON d'Atlas PC Monitor"))
            .add_filter(tr!("Rapport JSON"), &["json"])
            .pick_file();
        cx.spawn_in(window, async move |this, cx| {
            if let Some(file) = dialog.await {
                let _ = this.update_in(cx, |this, window, cx| this.compare_with(file.path(), window, cx));
            }
        })
        .detach();
    }

    pub fn compare_with(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let mut previous = match export::load(path) {
            Ok(data) => data,
            Err(error) => return dialogs::message(tr!("Rapport illisible"), error, true, window, cx),
        };
        let computer = |data: &Value| text_or_empty(get(get(data, "system"), "computer"));
        let other = computer(&previous);
        // Un rapport anonymisé ne dit plus de quel poste il vient. — An anonymized report no longer says which computer it comes from.
        let anonymous = truthy(get(&previous, "anonymized"));
        let elsewhere = !anonymous && other != computer(&self.data);
        let mut current = self.data.clone();
        if self.sharing || anonymous {
            // comparer à masquage égal — compare with the same masking
            previous = privacy::anonymize(&previous);
            current = privacy::anonymize(&current);
        }
        let changes = pages::diff_reports(&previous, &current);
        let when = fmt_stamp(get(&previous, "captured_at"));
        if changes.is_empty() {
            return dialogs::message(tr!("Comparaison"), tr!("Aucune différence matérielle avec le rapport du {0}.", when), false, window, cx);
        }
        let mut title = tr!("{0} différence(s) entre le rapport du {1} et l'inventaire actuel", changes.len(), when);
        if !other.is_empty() && elsewhere {
            title += &tr!(" — attention, ce rapport vient d'un autre poste");
            if !self.sharing {
                title += &format!(" ({other})");
            }
        }
        let main = cx.entity();
        dialogs::open(tr!("Atlas PC Monitor — Comparaison de rapports"), size(px(1000.), px(600.)), cx, move |_, cx| {
            cx.new(|cx| CompareDialog::new(main, title, changes, cx))
        });
    }

    // ------------------------------------------------------------------ thème, langue, partage / theme, language, sharing

    fn remember(&mut self, key: &str, value: impl Into<Value>) {
        self.config[key] = value.into();
        settings::save_config(&self.config);
    }

    pub fn set_auto_check(&mut self, on: bool, cx: &mut Context<Self>) {
        self.remember("check_updates", on);
        cx.notify();
    }

    pub fn remember_technician(&mut self) {
        let name = self.fiche_info.technician.trim().to_string();
        if name != text_or_empty(get(&self.config, "technician")) {
            self.remember("technician", name);
        }
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let name = if p().dark { "light" } else { "dark" };
        theme::set(name, cx);
        self.remember("theme", name);
        cx.refresh_windows();
    }

    /// Bascule français ↔ anglais, constats compris (ils sont rédigés à l'analyse).
    /// Switches French ↔ English, findings included (they are written at analysis time).
    pub fn toggle_language(&mut self, cx: &mut Context<Self>) {
        let code = i18n::set_language(if i18n::is_english() { "fr" } else { "en" });
        gpui_component::set_locale(code);
        self.remember("language", code);
        self.findings = if truthy(&self.data) { analyze(&self.data) } else { vec![] };
        self.masked = truthy(&self.data).then(|| privacy::anonymize(&self.data));
        if let Some(window) = self.fiche_window.take() {
            // ses champs sont gardés : elle se rouvre dans la nouvelle langue — its fields are kept: it reopens in the new language
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            });
        }
        let search = self.search.clone();
        cx.defer(move |cx| {
            if let Some(window) = cx.windows().first().copied() {
                let _ = window.update(cx, |_, window, cx| {
                    window.set_window_title(&tr!("Atlas PC Monitor — Informations système"));
                    search.update(cx, |s, cx| s.set_placeholder(tr!("Rechercher…   Ctrl+F"), window, cx));
                });
            }
        });
        self.flash(if code == "fr" { tr!("Interface en français") } else { tr!("Interface en anglais") }, cx);
        cx.refresh_windows();
    }

    fn toggle_sharing(&mut self, cx: &mut Context<Self>) {
        self.sharing = !self.sharing;
        self.remember("sharing", self.sharing);
        self.flash(if self.sharing { tr!("Identifiants masqués") } else { tr!("Identifiants affichés") }, cx);
    }

    // ------------------------------------------------------------------ fiche d'intervention / intervention sheet

    pub fn open_fiche(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if !truthy(&self.data) || dialogs::raise(self.fiche_window, cx) {
            return;
        }
        if self.fiche_info.reference.is_empty() {
            self.fiche_info.reference = fiche::default_reference(&self.data);
        }
        let (main, info) = (cx.entity(), self.fiche_info.clone());
        let title = tr!("Atlas PC Monitor — Fiche d'intervention");
        dialogs::open_then(
            title,
            size(px(660.), px(760.)),
            cx,
            move |window, cx| cx.new(|cx| FicheDialog::new(main, info, window, cx)),
            |this, w| this.fiche_window = Some(w),
        );
    }

    fn fiche_name(&self) -> String {
        let reference = if self.fiche_info.reference.is_empty() { "fiche" } else { &self.fiche_info.reference };
        let safe: String = reference.chars().map(|c| if c.is_alphanumeric() || "-_".contains(c) { c } else { '_' }).collect();
        format!("fiche-{safe}.html")
    }

    fn fiche_html(&self) -> String {
        fiche::to_html(self.shown(), &self.fiche_info, &self.findings)
    }

    /// Écrit la fiche dans le dossier temporaire et l'ouvre dans le navigateur (Ctrl+P : imprimer ou PDF).
    /// Writes the sheet to the temporary folder and opens it in the browser (Ctrl+P: print or PDF).
    pub fn print_fiche(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_technician();
        let folder = std::env::temp_dir().join("AtlasPCMonitor");
        let target = folder.join(self.fiche_name());
        if let Err(error) = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(&target, self.fiche_html())) {
            return dialogs::message(tr!("Fiche impossible"), error.to_string(), true, window, cx);
        }
        if open::that_detached(&target).is_err() {
            let text = tr!("Ouvrez ce fichier dans un navigateur pour l'imprimer :\n{0}", target.display());
            dialogs::message(tr!("Fiche d'intervention"), text, false, window, cx);
        }
        self.flash(tr!("Fiche ouverte dans le navigateur"), cx);
    }

    pub fn save_fiche(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_technician();
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(window)
            .set_title(tr!("Enregistrer la fiche d'intervention"))
            .set_file_name(self.fiche_name())
            .add_filter(tr!("Page HTML"), &["html"])
            .save_file();
        let html = self.fiche_html();
        cx.spawn_in(window, async move |this, cx| {
            let Some(file) = dialog.await else { return };
            let mut target = file.path().to_path_buf();
            if !matches!(export::extension(&target).as_str(), "html" | "htm") {
                target.as_mut_os_string().push(".html");
            }
            let _ = this.update_in(cx, |this, window, cx| match std::fs::write(&target, html) {
                Ok(()) => this.flash(tr!("Fiche enregistrée"), cx),
                Err(error) => dialogs::message(tr!("Enregistrement impossible"), error.to_string(), true, window, cx),
            });
        })
        .detach();
    }

    // ------------------------------------------------------------------ paramètres, nouveautés, élévation / settings, news, elevation

    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        if dialogs::raise(self.settings_window, cx) {
            return;
        }
        let main = cx.entity();
        let title = tr!("Atlas PC Monitor — Paramètres");
        dialogs::open_then(
            title,
            size(px(620.), px(820.)),
            cx,
            move |_, cx| cx.new(|cx| SettingsDialog::new(main, cx)),
            |this, w| this.settings_window = Some(w),
        );
    }

    pub fn open_whats_new(&mut self, cx: &mut Context<Self>) {
        if dialogs::raise(self.news_window, cx) {
            return;
        }
        let title = tr!("Atlas PC Monitor — Nouveautés");
        dialogs::open_then(title, size(px(620.), px(520.)), cx, move |_, cx| cx.new(WhatsNewDialog::new), |this, w| this.news_window = Some(w));
    }

    fn relaunch_as_admin(&mut self, cx: &mut Context<Self>) {
        if settings::relaunch_as_admin() {
            cx.quit();
        } else {
            self.flash(tr!("Élévation annulée"), cx);
        }
    }

    // ------------------------------------------------------------------ rendu / rendering

    fn status(&self) -> (String, Option<Level>) {
        if let Some(message) = &self.flash {
            return (message.clone(), Some(Level::Ok));
        }
        if self.scanning {
            (tr!("Analyse en cours…"), Some(WATCH))
        } else if !self.source.is_empty() {
            (tr!("Rapport ouvert : {0}", self.source), Some(Level::Info))
        } else if truthy(get(&self.data, "note")) && !truthy(get(&self.data, "os")) {
            (tr!("Inventaire partiel"), Some(WATCH))
        } else if truthy(&self.data) {
            let seconds = num(get(&self.data, "scan_seconds")).filter(|s| *s != 0.).map(|s| format!(" · {} s", fmt_number(s, 2))).unwrap_or_default();
            (tr!("Analyse terminée") + &seconds, Some(Level::Ok))
        } else if collect::is_windows() {
            (tr!("Analyse en attente"), None)
        } else {
            (tr!("Aucun rapport ouvert"), None)
        }
    }

    fn header(&self, width: f32, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = p();
        let wide = width >= WIDE;
        let sub = if !wide {
            "MONITOR".to_string()
        } else {
            tr!("INVENTAIRE · DIAGNOSTIC{0}", if width >= WIDE + 140. { format!(" · v{VERSION}") } else { String::new() })
        };
        let brand = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(4.))
            .pl(px(4.))
            .child(tracked(if wide { "ATLAS PC MONITOR" } else { "ATLAS PC" }, theme::brand()))
            .child(tracked(sub, theme::brand_sub()));
        let (message, level) = self.status();
        let status_role = theme::status().color(if matches!(level, Some(Level::Ok | Level::Info)) { p.solder } else { p.warn_text });
        let focused = self.search.focus_handle(cx).is_focused(window);
        let search = row(6.)
            .w(px(207.))
            .h(px(40.))
            .px(px(10.))
            .rounded(px(8.))
            .bg(color(p.panel2))
            .border_1()
            .border_color(color(if focused { p.link } else { p.border2 }))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.search.update(cx, |s, cx| s.set_value("", window, cx));
                    this.run_search(cx);
                }
            }))
            .child(icon("search", p.dim, 16.))
            .child(div().flex_1().min_w_0().child(Input::new(&self.search).appearance(false).px_0().text_size(px(14.))))
            .when(!self.search.read(cx).value().is_empty(), |d| {
                d.child(
                    div()
                        .id("effacer")
                        .flex_none()
                        .rounded_full()
                        .size(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(color(p.silk))
                        .cursor_pointer()
                        .child(icon("cross", p.panel2, 10.))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.search.update(cx, |s, cx| s.set_value("", window, cx));
                            this.run_search(cx);
                        })),
                )
            });
        let sharing_label = if self.sharing { tr!("Partage activé") } else { tr!("Mode partage") };
        let waiting = self.release.as_ref().filter(|r| r.is_newer());
        let settings = match waiting {
            Some(release) => button("parametres", Kind::Language, format!("v{}", release.version))
                .tip(tr!("Paramètres · mise à jour {0} disponible", release.version)),
            None => button("parametres", Kind::Icon, "").tip(tr!("Paramètres")),
        };
        let live = self.source.is_empty();
        row(10.)
            .w_full()
            .flex_none()
            .pt(px(20.))
            .pb(px(14.))
            .px(px(32.))
            .child(logo(40.))
            .child(brand)
            .child(spacer())
            .when(width >= WIDE + 220., |d| d.child(row(10.).min_w_0().child(led(level, 8., false)).child(tracked(message, status_role)).pr(px(8.))))
            .child(search)
            .child(
                button("partage", Kind::Toggle(self.sharing), if wide { sharing_label } else { String::new() })
                    .icon("share", Some(if self.sharing { p.primary_text } else { p.bright }), 16.)
                    .tip(tr!("Masque nom du poste, numéros de série, MAC et IP à l'écran, dans les copies, les exports et la fiche"))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_sharing(cx))),
            )
            .child(
                button("theme", Kind::Icon, "")
                    .icon(if p.dark { "sun" } else { "moon" }, None, 18.)
                    .tip(if p.dark { tr!("Passer en thème clair") } else { tr!("Passer en thème sombre") })
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
            )
            .child(
                button("langue", Kind::Language, i18n::language().to_uppercase())
                    .icon("globe", None, 16.)
                    .tip(tr!("Langue : français. Passer en anglais (English)"))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_language(cx))),
            )
            .child(settings.icon("settings", None, 18.).on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))))
            // hors Windows, pas de collecte possible — outside Windows, no collection is possible
            .when(collect::is_windows(), |d| {
                d.child(
                    button("actualiser", Kind::Primary, if live { tr!("Actualiser") } else { tr!("Analyser ce poste") })
                        .icon("refresh", None, 16.)
                        .disabled(self.scanning)
                        .tip(if live { tr!("Relancer l'analyse (F5)") } else { tr!("Revenir à l'inventaire de ce poste (F5)") })
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                )
            })
    }

    fn nav_button(&self, name: &'static str, mark: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let p = p();
        let active = name == self.page && self.query.is_empty();
        let alerts = count(&self.findings, FIX) + count(&self.findings, WATCH);
        row(10.)
            .id(name)
            .w_full()
            .h(px(40.))
            .flex_none()
            .px(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(color(if active { p.border } else { 0 }))
            .when(active, |d| d.bg(color(p.panel)))
            .hover(move |s| s.bg(color(p.panel)))
            .cursor_pointer()
            .tab_index(0)
            .focus_visible(move |s| s.border_color(color(p.link)))
            .child(div().w(px(32.)).flex_none().child(tracked(mark, theme::designator().color(if active { p.bright } else { p.copper }))))
            .child(text(translate(name), if active { theme::nav_active() } else { theme::nav() }).flex_1().whitespace_nowrap())
            .when(name == FINDINGS && alerts > 0, |d| {
                d.child(row(0.).h(px(18.)).px(px(8.)).rounded(px(9.)).bg(color(p.badge)).child(text(alerts.to_string(), theme::badge())))
            })
            .when(active && name != FINDINGS, |d| d.child(led(Some(Level::Ok), 8., false)))
            .on_click(cx.listener(move |this, _, _, cx| this.open_page(name, cx)))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let empty = !truthy(&self.data);
        let action =
            |id: &'static str, label: String, picture: &'static str| button(id, Kind::Plain, label).icon(picture, Some(p().copper), 16.).fill();
        // place pour l'ascenseur quand la fenêtre est basse — room for the scroll bar when the window is short
        let bar = if self.side_bar { 20. } else { 10. };
        let mut side = column(3.).pr(px(bar)).pb(px(16.)).child(tracked(tr!("MATÉRIEL"), theme::eyebrow_dim())).child(skip(6., 3.));
        for (name, mark) in model::DESIGNATORS {
            side = side.child(self.nav_button(name, mark, cx));
        }
        // un rapport ouvert ne se relance pas en administrateur — an opened report is not restarted as administrator
        let elevate = collect::is_windows() && self.source.is_empty() && get(&self.data, "admin") == &json!(false);
        side.child(skip(10., 3.))
            .child(separator())
            .child(skip(10., 3.))
            .child(
                button("fiche", Kind::Primary, tr!("Fiche d'intervention"))
                    .icon("print", None, 16.)
                    .fill()
                    .disabled(empty)
                    .on_click(cx.listener(|this, _, window, cx| this.open_fiche(window, cx))),
            )
            .child(skip(4., 3.))
            .child(
                action("exporter", tr!("Exporter le rapport"), "export").disabled(empty).on_click(cx.listener(|this, _, w, cx| this.export(w, cx))),
            )
            .child(action("copier", tr!("Copier le rapport"), "copy").disabled(empty).on_click(cx.listener(|this, _, _, cx| this.copy_report(cx))))
            .child(
                action("comparer", tr!("Comparer à un rapport"), "compare")
                    .disabled(empty)
                    .on_click(cx.listener(|this, _, w, cx| this.compare(w, cx))),
            )
            .child(
                action("ouvrir", tr!("Ouvrir un rapport"), "open")
                    .tip(tr!("Afficher un rapport JSON d'Atlas PC Monitor (Ctrl+O)"))
                    .on_click(cx.listener(|this, _, w, cx| this.pick_report(w, cx))),
            )
            .when(elevate, |d| {
                d.child(
                    action("admin", tr!("Relancer en administrateur"), "admin").on_click(cx.listener(|this, _, _, cx| this.relaunch_as_admin(cx))),
                )
            })
    }

    fn content(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let main = cx.entity();
        if !truthy(&self.data) {
            return if self.scanning || collect::is_windows() {
                screens::heading("Atlas PC Monitor".into(), tr!("Analyse en cours…"), tr!("L'inventaire du poste est en cours de lecture."))
            } else {
                screens::welcome(&main)
            };
        }
        let view = View { win: self, main, data: self.shown(), width };
        if !self.query.is_empty() {
            screens::search_page(&view, &self.query)
        } else {
            match self.page {
                OVERVIEW => screens::overview(&view),
                FINDINGS => screens::findings_page(&view),
                name => screens::detail_page(&view, name),
            }
        }
    }
}

/// Menu contextuel ouvert dans cette fenêtre, s'il y en a un. — Context menu open in this window, if any.
pub fn menu_overlay(menu: &Option<Menu>, main: &Entity<MainWindow>, window: &Window) -> Option<AnyElement> {
    let menu = menu.as_ref().filter(|m| m.window == window.window_handle().window_id())?;
    let p = p();
    let close = |main: &Entity<MainWindow>, cx: &mut App| {
        main.update(cx, |main, cx| {
            main.menu = None;
            cx.notify();
        })
    };
    let items = menu.items.iter().enumerate().map(|(i, (label, value, message))| {
        let (main, value, message) = (main.clone(), value.clone(), message.clone());
        div()
            .id(("menu", i))
            .px(px(18.))
            .py(px(6.))
            .rounded(px(4.))
            .hover(move |s| s.bg(color(p.badge)))
            .child(text(label.clone(), theme::body()).whitespace_nowrap())
            .on_click(move |_, _, cx| {
                close(&main, cx);
                main.update(cx, |main, cx| main.copy(value.clone(), message.clone(), cx));
            })
    });
    let outside = main.clone();
    let list = div()
        .occlude()
        .flex()
        .flex_col()
        .p(px(4.))
        .bg(color(p.panel2))
        .border_1()
        .border_color(color(p.border2))
        .on_mouse_down_out(move |_, _, cx| close(&outside, cx))
        .children(items);
    Some(deferred(anchored().position(menu.at).snap_to_window().child(list)).with_priority(2).into_any_element())
}

/// Zone défilante avec sa barre fine. — Scrolling area with its thin bar.
pub fn scrolling(id: &'static str, handle: &ScrollHandle, content: impl IntoElement) -> Div {
    div()
        .relative()
        .size_full()
        .min_h_0()
        .child(div().id(id).size_full().overflow_y_scroll().track_scroll(handle).child(content))
        .child(div().absolute().top_0().right_0().bottom_0().w(px(10.)).child(Scrollbar::vertical(handle).mode(ScrollbarMode::Always)))
}

/// Comme scrolling(), l'ascenseur étant dans la marge de la fenêtre. — Like scrolling(), with the bar in the window's margin.
pub fn scrolling_beside(id: &'static str, handle: &ScrollHandle, content: impl IntoElement) -> Div {
    div().h_full().mr(px(-17.)).child(scrolling(id, handle, div().pr(px(17.)).child(content)))
}

/// Nom de fichier horodaté. — Timestamped file name.
fn chrono_name(prefix: &str) -> String {
    prefix.to_string() + fiche::default_reference(&Value::Null).trim_start_matches("INT-")
}

impl Focusable for MainWindow {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // la hauteur du menu n'est connue qu'une fois dessinée — the menu's height is only known once drawn
        let this = cx.weak_entity();
        window.on_next_frame(move |_, cx| {
            let _ = this.update(cx, |this, cx| {
                let bar = this.side_scroll.max_offset().y > px(0.);
                if bar != this.side_bar {
                    this.side_bar = bar;
                    cx.notify();
                }
            });
        });
        let width = f32::from(window.viewport_size().width);
        // marge gauche, barre latérale, espace, ascenseur, puis marges du contenu
        // left margin, sidebar, gap, scroll bar, then content margins
        let room = width - 24. - 262. - 16. - 10. - 16. - 32.;
        let content = div().w(px(room + 58.)).pt(px(8.)).pb(px(40.)).pl(px(16.)).pr(px(42.)).child(self.content(room, cx));
        div()
            .id("atlas")
            .key_context("Atlas")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Refresh, _, cx| this.refresh(cx)))
            .on_action(cx.listener(|this, _: &OpenReport, window, cx| this.pick_report(window, cx)))
            .on_action(cx.listener(|this, _: &Find, window, cx| {
                this.search.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.select_all(window, cx); // une recherche en cours : on retape directement — typing goes straight in
                });
            }))
            .on_action(cx.listener(|this, _: &CopyRows, _, cx| {
                if !this.copy_rows(cx) {
                    cx.propagate();
                }
            }))
            .on_drop(cx.listener(|this, dropped: &ExternalPaths, window, cx| {
                if let [path] = dropped.paths() {
                    if export::extension(path) == "json" {
                        this.open_report(&path.clone(), window, cx);
                    }
                }
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(color(p().board))
            .child(dot_grid())
            .child(self.header(width, window, cx))
            .child(div().w_full().flex_none().px(px(32.)).child(bus_line()))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .pl(px(24.))
                    .pt(px(16.))
                    .gap(px(16.))
                    .child(div().w(px(262.)).h_full().flex_none().child(scrolling("cote", &self.side_scroll, self.sidebar(cx))))
                    .child(div().flex_1().h_full().min_w_0().child(scrolling("contenu", &self.scroll, content))),
            )
            .children(menu_overlay(&self.menu, &cx.entity(), window))
    }
}

/// Ouvre la fenêtre principale. — Opens the main window.
pub fn open_main(report: Option<PathBuf>, cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("f5", Refresh, Some("Atlas")),
        KeyBinding::new("ctrl-f", Find, Some("Atlas")),
        KeyBinding::new("ctrl-o", OpenReport, Some("Atlas")),
        KeyBinding::new("ctrl-c", CopyRows, Some("Atlas")),
        KeyBinding::new("ctrl-c", CopyRows, Some("AtlasDialog")),
        KeyBinding::new("escape", dialogs::Close, Some("AtlasDialog")),
    ]);
    let screen = cx.primary_display().map(|d| d.bounds().size).unwrap_or(size(px(1366.), px(768.)));
    let at_most = |wanted: f32, screen: Pixels, margin: f32| px(wanted).min(screen - px(margin));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(at_most(1320., screen.width, 60.), at_most(900., screen.height, 60.)),
            cx,
        ))),
        window_min_size: Some(size(at_most(980., screen.width, 40.), at_most(620., screen.height, 40.))),
        titlebar: Some(TitlebarOptions { title: Some(tr!("Atlas PC Monitor — Informations système").into()), ..Default::default() }),
        app_id: Some("Bulls64.AtlasPCMonitor".into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, |window, cx| {
        let main = cx.new(|cx| MainWindow::new(report, window, cx));
        // Fermer la fenêtre principale ferme l'application. — Closing the main window closes the application.
        window.on_window_should_close(cx, |_, cx| {
            cx.quit();
            true
        });
        cx.new(|cx| Root::new(main, window, cx))
    });
    cx.spawn(async move |cx| {
        if let Err(error) = opened.await {
            settings::warn(&format!("Fenêtre : {error:#}"));
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}
