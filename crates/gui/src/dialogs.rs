//! Fenêtres secondaires : fiche d'intervention, comparaison, paramètres, nouveautés et messages.
//!
//! Secondary windows: intervention sheet, comparison, settings, what's new and messages.

use atlas_core::fiche::FicheInfo;
use atlas_core::i18n::{self, translate};
use atlas_core::update::{self, Release};
use atlas_core::val::{get, truthy};
use atlas_core::{changelog, tr, VERSION};
use gpui::prelude::*;
use gpui::*;
use gpui_component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_component::text::TextView;
use gpui_component::Root;

use crate::theme::{self, color, p};
use crate::widgets::*;
use crate::window::{menu_overlay, scrolling, scrolling_beside, CopyRows, MainWindow};

actions!(atlas_dialog, [Close]);

type Build<V> = Box<dyn FnOnce(&mut Window, &mut App) -> Entity<V>>;

fn open_window<V: Render + Focusable>(
    title: String,
    extent: Size<Pixels>,
    kind: WindowKind,
    cx: &mut App,
    build: Build<V>,
) -> Task<Option<AnyWindowHandle>> {
    let resizable = kind != WindowKind::Dialog;
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, extent, cx))),
        titlebar: Some(TitlebarOptions { title: Some(title.into()), ..Default::default() }),
        kind,
        is_resizable: resizable,
        is_minimizable: false,
        app_id: Some("Bulls64.AtlasPCMonitor".into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, |window, cx| {
        let view = build(window, cx);
        if window.focused(cx).is_none() {
            view.focus_handle(cx).focus(window, cx); // Échap et Ctrl+C répondent tout de suite — Esc and Ctrl+C answer right away
        }
        cx.new(|cx| Root::new(view, window, cx))
    });
    cx.spawn(async move |_| opened.await.map(Into::into).ok())
}

/// Ouvre une fenêtre secondaire, au-dessus de la fenêtre principale. — Opens a secondary window, above the main window.
pub fn open<V: Render + Focusable>(
    title: String,
    extent: Size<Pixels>,
    cx: &mut Context<MainWindow>,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) {
    open_then(title, extent, cx, build, |_, _| {});
}

/// Comme open(), puis confie la fenêtre à `keep`. — Like open(), then hands the window to `keep`.
pub fn open_then<V: Render + Focusable>(
    title: String,
    extent: Size<Pixels>,
    cx: &mut Context<MainWindow>,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    keep: impl FnOnce(&mut MainWindow, AnyWindowHandle) + 'static,
) {
    let main = cx.entity();
    // Différé : la nouvelle fenêtre lit la principale, qui est en cours de modification.
    // Deferred: the new window reads the main one, which is being modified.
    cx.defer(move |cx| {
        let opened = open_window(title, extent, WindowKind::Floating, cx, Box::new(build));
        cx.spawn(async move |cx| {
            if let Some(window) = opened.await {
                main.update(cx, |main, _| keep(main, window));
            }
        })
        .detach();
    });
}

/// Ramène la fenêtre au premier plan si elle est encore ouverte. — Brings the window to the front if it is still open.
pub fn raise(window: Option<AnyWindowHandle>, cx: &mut App) -> bool {
    let Some(window) = window.filter(|w| cx.windows().contains(w)) else { return false };
    cx.defer(move |cx| {
        let _ = window.update(cx, |_, window, _| window.activate_window());
    });
    true
}

/// Cadre commun : fond, marges, Échap pour fermer, Ctrl+C sur un tableau. — Common frame: background, margins, Esc to close, Ctrl+C on a table.
fn frame(focus: &FocusHandle, gap: f32) -> Stateful<Div> {
    div()
        .id("dialogue")
        .key_context("AtlasDialog")
        .track_focus(focus)
        .on_action(|_: &Close, window, _| window.remove_window())
        .size_full()
        .flex()
        .flex_col()
        .gap(px(gap))
        .px(px(24.))
        .py(px(22.))
        .bg(color(p().board))
}

fn close_button(kind: Kind) -> Div {
    row(0.).justify_end().flex_none().child(button("fermer", kind, tr!("Fermer")).on_click(|_, window, _| window.remove_window()))
}

/// Champ de saisie au style du thème. — Input field with the theme's style.
fn field_box(focused: bool) -> Div {
    div().w_full().rounded(px(8.)).bg(color(p().panel2)).border_1().border_color(color(if focused { p().link } else { p().border2 }))
}

// ====================================================================== message

struct Message {
    text: String,
    error: bool,
    focus: FocusHandle,
}

impl Render for Message {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mark = if self.error { atlas_core::findings::FIX } else { atlas_core::findings::OK };
        frame(&self.focus, 14.)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap(px(14.))
                    .child(ring_led(mark))
                    .child(selectable("message", self.text.clone(), theme::body()).flex_1().min_w_0().pt(px(8.))),
            )
            .child(row(0.).justify_end().child(button("ok", Kind::Primary, "OK").on_click(|_, window, _| window.remove_window())))
    }
}

pub fn message(title: String, text: String, error: bool, _window: &mut Window, cx: &mut App) {
    let lines = text.lines().map(|l| 1 + l.chars().count() / 58).sum::<usize>();
    let extent = size(px(500.), px(130. + 17. * lines as f32));
    cx.defer(move |cx| {
        open_window(
            title,
            extent,
            WindowKind::Dialog,
            cx,
            Box::new(move |window, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    focus.focus(window, cx);
                    Message { text, error, focus }
                })
            }),
        )
        .detach();
    });
}

// ====================================================================== fiche d'intervention / intervention sheet

/// Saisie de la fiche ; laissés vides, les champs s'impriment comme des lignes à remplir à la main.
/// Sheet entry; fields left empty print as lines to fill in by hand.
pub struct FicheDialog {
    main: Entity<MainWindow>,
    entries: Vec<(&'static str, Entity<InputState>)>,
    texts: Vec<(&'static str, Entity<TextareaState>)>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl FicheDialog {
    pub fn new(main: Entity<MainWindow>, info: FicheInfo, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subscriptions = vec![];
        let entries: Vec<_> = [("Technicien", info.technician), ("Client", info.client), ("Contact", info.contact), ("Référence", info.reference)]
            .into_iter()
            .map(|(name, value)| (name, cx.new(|cx| InputState::new(window, cx).default_value(value))))
            .collect();
        let texts: Vec<_> = [("Demande du client", info.request), ("Travaux réalisés", info.work), ("Recommandations", info.recommendations)]
            .into_iter()
            .map(|(name, value)| (name, cx.new(|cx| TextareaState::new(window, cx).default_value(value))))
            .collect();
        for (_, entry) in &entries {
            subscriptions.push(cx.subscribe(entry, |this, _, _: &InputEvent, cx| this.collect(cx)));
        }
        for (_, area) in &texts {
            subscriptions.push(cx.subscribe(area, |this, _, _: &InputEvent, cx| this.collect(cx)));
        }
        // La saisie est gardée pour la prochaine ouverture, le nom du technicien pour la suivante.
        // The entry is kept for the next opening, the technician's name for the ones after.
        subscriptions.push(cx.on_release(|this, cx| this.main.clone().update(cx, |main, _| main.remember_technician())));
        entries[1].1.update(cx, |client, cx| client.focus(window, cx));
        Self { main, entries, texts, focus: cx.focus_handle(), _subscriptions: subscriptions }
    }

    fn collect(&mut self, cx: &mut Context<Self>) {
        let entry = |i: usize| self.entries[i].1.read(cx).value().trim().to_string();
        let area = |i: usize| self.texts[i].1.read(cx).value().trim().to_string();
        let info = FicheInfo {
            technician: entry(0),
            client: entry(1),
            contact: entry(2),
            reference: entry(3),
            request: area(0),
            work: area(1),
            recommendations: area(2),
        };
        self.main.update(cx, |main, _| main.fiche_info = info);
        cx.notify();
    }

    /// Ajoute les conseils des constats à corriger et à surveiller, sans doublon.
    /// Adds the advice from the findings to fix and to watch, without duplicates.
    fn insert_advice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.texts[2].1.clone();
        let current = target.read(cx).value().to_string();
        let new: Vec<String> = (self.main.read(cx).findings.iter())
            .filter(|i| i.is_alert() && !i.advice.is_empty())
            .map(|i| tr!("- {0} : {1}", i.title, i.advice))
            .filter(|line| !current.contains(line.as_str()))
            .collect();
        if new.is_empty() {
            self.main.update(cx, |main, cx| main.flash(tr!("Aucun conseil à ajouter"), cx));
            return;
        }
        let kept = if current.trim().is_empty() { String::new() } else { format!("{}\n", current.trim_end()) };
        target.update(cx, |area, cx| area.set_value(kept + &new.join("\n"), window, cx));
        self.collect(cx);
    }
}

impl Render for FicheDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut form = frame(&self.focus, 10.)
            .child(tracked(tr!("FICHE D'INTERVENTION"), theme::eyebrow()))
            .child(text(tr!("Préparer la fiche"), theme::h2()))
            .child(text(tr!("Tous les champs sont facultatifs : laissés vides, ils s'impriment comme des lignes à remplir à la main."), theme::dim()))
            .child(skip(6., 10.));
        let mut fields = column(4.).flex_none();
        for (name, entry) in &self.entries {
            let focused = entry.focus_handle(cx).is_focused(window);
            fields = fields.child(
                row(14.).w_full().child(div().w(px(81.)).flex_none().child(tracked(translate(name).to_uppercase(), theme::field()))).child(
                    field_box(focused)
                        .h(px(40.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .child(Input::new(entry).appearance(false).px_0().text_size(px(14.))),
                ),
            );
        }
        form = form.child(fields);
        for (i, (name, area)) in self.texts.iter().enumerate() {
            let focused = area.focus_handle(cx).is_focused(window);
            let mut head = row(0.).w_full().flex_none().pt(px(6.)).child(tracked(translate(name).to_uppercase(), theme::field())).child(spacer());
            if i == 2 {
                let link = button("conseils", Kind::Link, tr!("Reprendre les conseils des constats"));
                head = head.child(link.on_click(cx.listener(|this, _, window, cx| this.insert_advice(window, cx))));
            }
            form = form.child(head).child(
                field_box(focused)
                    .flex_1()
                    .min_h(px(60.))
                    .px(px(8.))
                    .py(px(6.))
                    .child(Textarea::new(area).appearance(false).h(relative(1.)).p_0().text_size(px(14.))),
            );
        }
        let (save, print) = (self.main.clone(), self.main.clone());
        form.child(
            row(10.)
                .w_full()
                .flex_none()
                .pt(px(12.))
                .child(button("fermer", Kind::Plain, tr!("Fermer")).on_click(|_, window, _| window.remove_window()))
                .child(spacer())
                .child(
                    button("enregistrer", Kind::Plain, tr!("Enregistrer…"))
                        .on_click(move |_, window, cx| save.update(cx, |main, cx| main.save_fiche(window, cx))),
                )
                .child(
                    button("imprimer", Kind::Primary, tr!("Ouvrir pour imprimer"))
                        .icon("print", None, 16.)
                        .on_click(move |_, window, cx| print.update(cx, |main, cx| main.print_fiche(window, cx))),
                ),
        )
    }
}

// ====================================================================== comparaison / comparison

pub struct CompareDialog {
    main: Entity<MainWindow>,
    title: String,
    changes: Vec<Vec<String>>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    _observe: Subscription,
}

impl CompareDialog {
    pub fn new(main: Entity<MainWindow>, title: String, changes: Vec<[String; 4]>, cx: &mut Context<Self>) -> Self {
        let observe = cx.observe(&main, |_, _, cx| cx.notify());
        Self {
            title,
            changes: changes.into_iter().map(Vec::from).collect(),
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            _observe: observe,
            main,
        }
    }
}

impl Render for CompareDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let headers = vec![tr!("Emplacement"), tr!("Propriété"), tr!("Avant"), tr!("Maintenant")];
        let main = self.main.clone();
        let selection = main.read(cx).selection.clone();
        let list = card(None, [8., 12., 8., 12.], 0.).child(table(&self.main, &selection, "comparaison", Some(headers), self.changes.clone()));
        frame(&self.focus, 12.)
            .on_action(move |_: &CopyRows, _, cx| {
                main.update(cx, |main, cx| main.copy_rows(cx));
            })
            .child(tracked(tr!("COMPARAISON"), theme::eyebrow()))
            .child(text(self.title.clone(), theme::h3()))
            .child(div().flex_1().min_h_0().child(scrolling_beside("changements", &self.scroll, list)))
            .child(close_button(Kind::Plain))
            .children(menu_overlay(&self.main.read(cx).menu, &self.main, window))
    }
}

// ====================================================================== paramètres / settings

/// Paramètres : langue, thème, mises à jour depuis les releases GitHub et « À propos ».
/// Settings: language, theme, updates from the GitHub releases and "About".
pub struct SettingsDialog {
    main: Entity<MainWindow>,
    error: String,
    /// recherche ou téléchargement en cours : son message — check or download in progress: its message
    busy: Option<String>,
    /// avancement du téléchargement, de 0 à 1 — download progress, from 0 to 1
    progress: Option<f32>,
    scroll: ScrollHandle,
    notes_scroll: ScrollHandle,
    focus: FocusHandle,
    _observe: Subscription,
}

impl SettingsDialog {
    pub fn new(main: Entity<MainWindow>, cx: &mut Context<Self>) -> Self {
        let observe = cx.observe(&main, |_, _, cx| cx.notify());
        Self {
            main,
            error: String::new(),
            busy: None,
            progress: None,
            scroll: ScrollHandle::new(),
            notes_scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            _observe: observe,
        }
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        self.busy = Some(tr!("Recherche en cours…"));
        self.error.clear();
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async { update::check() }).await;
            let _ = this.update(cx, |this, cx| {
                this.busy = None;
                match result {
                    Ok(release) => this.main.update(cx, |main, cx| {
                        main.release = Some(release);
                        cx.notify();
                    }),
                    Err(error) => this.error = error,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn install(&mut self, release: Release, cx: &mut Context<Self>) {
        self.busy = Some(tr!("Téléchargement de la version {0}…", release.version));
        self.error.clear();
        self.progress = Some(0.);
        let (sender, receiver) = std::sync::mpsc::channel();
        let download = cx.background_executor().spawn(async move {
            update::install(&release, |done, total| {
                let _ = sender.send(if total > 0 { done as f32 / total as f32 } else { 0. });
            })
        });
        // Avancement lu dix fois par seconde. — Progress read ten times a second.
        let watch = cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
            let Some(ratio) = receiver.try_iter().last() else { continue };
            let shown = this.update(cx, |this: &mut Self, cx| {
                this.progress = Some(ratio.min(1.));
                cx.notify();
            });
            if shown.is_err() {
                break;
            }
        });
        cx.spawn(async move |this, cx| {
            let result = download.await;
            drop(watch);
            let _ = this.update(cx, |this, cx| {
                this.progress = None;
                match result {
                    Ok(program) => {
                        this.busy = Some(tr!("Mise à jour installée : redémarrage…"));
                        update::launch(&program);
                        cx.quit();
                    }
                    Err(error) => {
                        this.busy = None;
                        this.error = error;
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn status(&self, release: Option<&Release>) -> String {
        let mode = update::install_mode();
        if let Some(message) = self.busy.as_ref().or(Some(&self.error).filter(|e| !e.is_empty())) {
            return message.clone();
        }
        match release {
            None => tr!("Aucune recherche faite pour l'instant."),
            Some(r) if !r.is_newer() => tr!("Atlas PC Monitor est à jour (dernière version : {0}).", r.version),
            Some(r) => {
                let next = if mode.can_install() {
                    tr!("L'application se fermera puis redémarrera dans la nouvelle version.")
                } else {
                    mode.manual_reason()
                };
                format!("{} {next}", tr!("Version {0} disponible.", r.version))
            }
        }
    }
}

/// Texte Markdown défilant (notes de version). — Scrolling Markdown text (release notes).
fn markdown(id: &'static str, source: String, scroll: &ScrollHandle) -> Div {
    let view = TextView::markdown(ElementId::Name(format!("{id}-{}-{}", i18n::language(), theme::name()).into()), source).selectable(true);
    field_box(false).min_h_0().child(scrolling(id, scroll, styled(theme::body()).line_height(px(20.)).px(px(10.)).py(px(8.)).child(view)))
}

impl Render for SettingsDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title(&tr!("Atlas PC Monitor — Paramètres"));
        let p = p();
        let (release, auto_check) = {
            let main = self.main.read(cx);
            (main.release.clone(), truthy(get(&main.config, "check_updates")))
        };
        let newer = release.clone().filter(Release::is_newer);
        let mode = update::install_mode();
        let main = self.main.clone();
        let choice = |id: &'static str, label: String, on: bool, act: fn(&mut MainWindow, &mut Context<MainWindow>)| {
            let main = main.clone();
            button(id, Kind::Choice(on), label).on_click(move |_, _, cx| {
                if !on {
                    main.update(cx, act);
                }
            })
        };
        let english = i18n::is_english();
        let label = |value: String| text(value, theme::body()).w(px(if english { 68. } else { 56. })).flex_none();
        let display = card(None, [22., 20., 22., 20.], 12.).child(tracked(tr!("AFFICHAGE"), theme::eyebrow())).child(
            column(10.)
                .child(
                    row(8.).child(label(tr!("Langue"))).child(choice("fr", "Français".into(), !english, MainWindow::toggle_language)).child(choice(
                        "en",
                        "English".into(),
                        english,
                        MainWindow::toggle_language,
                    )),
                )
                .child(row(8.).child(label(tr!("Thème"))).child(choice("sombre", tr!("Sombre"), p.dark, MainWindow::toggle_theme)).child(choice(
                    "clair",
                    tr!("Clair"),
                    !p.dark,
                    MainWindow::toggle_theme,
                ))),
        );

        let busy = self.busy.is_some();
        let mut updates = card(None, [22., 20., 22., 20.], 12.)
            .child(tracked(tr!("MISES À JOUR"), theme::eyebrow()))
            .child(text(tr!("Version installée : {0} ({1})", VERSION, mode.label()), theme::body()))
            .child(selectable("etat", self.status(release.as_ref()), if self.error.is_empty() { theme::dim() } else { theme::note() }));
        if let Some(r) = newer.as_ref().filter(|r| !busy && !r.notes.trim().is_empty()) {
            updates = updates.child(markdown("notes", update::notes_for(&r.notes, i18n::language()), &self.notes_scroll).h(px(170.)));
        }
        if let Some(ratio) = self.progress {
            updates = updates.child(
                div()
                    .w_full()
                    .h(px(10.))
                    .rounded(px(6.))
                    .bg(color(p.panel2))
                    .border_1()
                    .border_color(color(p.border2))
                    .child(div().h_full().w(relative(ratio.max(0.02))).rounded(px(5.)).bg(color(p.solder))),
            );
        }
        let page = release.as_ref().map(|r| r.page.clone()).unwrap_or_else(|| update::RELEASES_PAGE.into());
        let mut buttons = row(10.).child(
            button("rechercher", Kind::Plain, tr!("Rechercher une mise à jour"))
                .icon("refresh", None, 16.)
                .disabled(busy)
                .on_click(cx.listener(|this, _, _, cx| this.check(cx))),
        );
        if let Some(r) = newer {
            if mode.can_install() {
                buttons = buttons.child(
                    button("installer", Kind::Primary, tr!("Installer et redémarrer"))
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| this.install(r.clone(), cx))),
                );
            }
            buttons = buttons
                .child(button("release", Kind::Plain, tr!("Voir la release")).icon("arrow", None, 16.).on_click(move |_, _, cx| cx.open_url(&page)));
        }
        let (news, auto) = (self.main.clone(), self.main.clone());
        let tick = div()
            .size(px(20.))
            .flex_none()
            .rounded(px(4.))
            .border_1()
            .border_color(color(if auto_check { p.bright } else { p.border2 }))
            .bg(color(if auto_check { p.bright } else { p.panel2 }));
        updates = updates
            .child(buttons)
            .child(
                row(0.).child(
                    button("nouveautes", Kind::Link, tr!("Nouveautés de cette version"))
                        .on_click(move |_, _, cx| news.update(cx, |main, cx| main.open_whats_new(cx))),
                ),
            )
            .child(
                row(10.)
                    .id("auto")
                    .tab_index(0)
                    .focus_visible(move |s| s.text_color(color(p.link)))
                    .child(tick)
                    .child(text(tr!("Rechercher une mise à jour au démarrage"), theme::body()))
                    .on_click(move |_, _, cx| auto.update(cx, |main, cx| main.set_auto_check(!auto_check, cx))),
            )
            .child(text(tr!("La recherche interroge GitHub (api.github.com) : aucune donnée de l'inventaire n'est envoyée."), theme::small()));

        let about = card(None, [22., 20., 22., 20.], 12.)
            .child(tracked(tr!("À PROPOS"), theme::eyebrow()))
            .child(text("Atlas PC Monitor", theme::h3()))
            .child(selectable("version", tr!("Version {0}", VERSION), theme::body()))
            .child(text(tr!("Inventaire matériel et diagnostic pour PC Windows."), theme::dim()))
            .child(
                row(4.).child(text(tr!("Dépôt GitHub : {0}", "").trim_end().to_string(), theme::body())).child(
                    text(update::REPOSITORY_URL.trim_start_matches("https://"), theme::body().color(p.link))
                        .id("depot")
                        .cursor_pointer()
                        .tooltip(tip(update::REPOSITORY_URL))
                        .on_click(|_, _, cx| cx.open_url(update::REPOSITORY_URL)),
                ),
            )
            .child(text(tr!("Licence MIT · © 2026 Bulls64"), theme::small()));
        let body = column(12.)
            .child(tracked(tr!("PARAMÈTRES"), theme::eyebrow()))
            .child(text(tr!("Paramètres"), theme::h2()))
            .child(display)
            .child(updates)
            .child(about);
        frame(&self.focus, 12.)
            .child(div().flex_1().min_h_0().child(scrolling_beside("parametres", &self.scroll, body)))
            .child(close_button(Kind::Plain))
    }
}

// ====================================================================== nouveautés / what's new

/// « Nouveautés de la vX » : la section de la version dans le journal, dans la langue de l'interface.
/// "What's new in vX": the version's section of the changelog, in the interface language.
pub struct WhatsNewDialog {
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl WhatsNewDialog {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { scroll: ScrollHandle::new(), focus: cx.focus_handle() }
    }
}

impl Render for WhatsNewDialog {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut notes = changelog::notes(i18n::language());
        if notes.is_empty() {
            notes = tr!("Aucune note de version pour cette version.");
        }
        frame(&self.focus, 12.)
            .child(tracked(tr!("NOUVEAUTÉS"), theme::eyebrow()))
            .child(text(tr!("Nouveautés de la v{0}", VERSION), theme::h2()))
            .child(markdown("journal", notes, &self.scroll).flex_1())
            .child(close_button(Kind::Primary))
    }
}

macro_rules! focusable {
    ($($view:ty),+) => {
        $(impl Focusable for $view {
            fn focus_handle(&self, _cx: &App) -> FocusHandle {
                self.focus.clone()
            }
        })+
    };
}
focusable!(Message, FicheDialog, CompareDialog, SettingsDialog, WhatsNewDialog);
