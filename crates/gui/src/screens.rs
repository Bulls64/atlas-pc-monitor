//! Les écrans : vue d'ensemble, constats, pages de détail, recherche, accueil de la visionneuse.
//!
//! The screens: overview, findings, detail pages, search, viewer home screen.

use std::ops::Range;

use atlas_core::findings::{self as F, Finding, Level};
use atlas_core::formatting::{self as fmt, EMPTY};
use atlas_core::i18n::translate;
use atlas_core::pages::{self, Section};
use atlas_core::val::{get, num, rows, text_or_empty, truthy};
use atlas_core::{export, model, tr};
use gpui::prelude::*;
use gpui::*;
use serde_json::Value;

use crate::board::{board_map, dimm, route_trace};
use crate::theme::{self, color, p, Role, MONO};
use crate::widgets::*;
use crate::window::MainWindow;

/// Ce qu'il faut pour dessiner un écran. — What is needed to draw a screen.
pub struct View<'a> {
    pub win: &'a MainWindow,
    pub main: Entity<MainWindow>,
    pub data: &'a Value,
    /// largeur disponible pour le contenu — width available for the content
    pub width: f32,
}

impl View<'_> {
    fn act(&self, action: impl Fn(&mut MainWindow, &mut Window, &mut Context<MainWindow>) + 'static) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
        let main = self.main.clone();
        move |_, window, cx| main.update(cx, |main, cx| action(main, window, cx))
    }
    fn table(&self, id: impl Into<SharedString>, headers: Option<Vec<String>>, rows: Vec<Vec<String>>) -> Div {
        table(&self.main, &self.win.selection, id, headers, rows)
    }
}

pub fn heading(eyebrow: String, title: String, sub: String) -> Div {
    column(6.)
        .child(tracked(eyebrow.to_uppercase(), theme::eyebrow()))
        .child(skip(4., 6.))
        .child(selectable("titre", title, theme::h1()))
        .when(!sub.is_empty(), |d| d.child(text(sub, theme::sub())))
}

/// Texte dont une partie, entre <span …> et </span>, change de couleur.
/// Text of which a part, between <span …> and </span>, changes color.
fn spanned(source: &str, role: Role, tint: u32) -> Div {
    let (mut plain, mut range) = (source.to_string(), 0..0);
    if let Some(start) = source.find("<span") {
        let open = start + source[start..].find('>').unwrap_or(0) + 1;
        let close = source.find("</span>").unwrap_or(source.len());
        plain = [&source[..start], &source[open..close], source.get(close + 7..).unwrap_or("")].concat();
        range = start..start + (close - open);
    }
    highlighted(plain, role, range, tint)
}

fn highlighted(plain: String, role: Role, range: Range<usize>, tint: u32) -> Div {
    let style = HighlightStyle { color: Some(color(tint)), ..Default::default() };
    styled(role).child(StyledText::new(plain).with_highlights([(range, style)]))
}

fn advice_line(advice: &str) -> Div {
    highlighted(format!("→ {advice}"), theme::dim(), 0.."→".len(), p().link)
}

fn stamp(data: &Value) -> String {
    fmt::fmt_stamp(get(data, "captured_at")).replacen(' ', &tr!(" à "), 1)
}

fn legend(level: Level, value: String, off: bool) -> Div {
    row(4.).flex_none().child(led(Some(level), 9., off)).child(text(value.to_uppercase(), theme::mono()).whitespace_nowrap())
}

fn cards(items: Vec<Div>) -> Vec<AnyElement> {
    items.into_iter().map(|d| d.w_full().into_any_element()).collect()
}

/// Accueil hors Windows : la visionneuse de rapports. — Home screen outside Windows: the report viewer.
pub fn welcome(main: &Entity<MainWindow>) -> Div {
    let main = main.clone();
    let steps = [
        tr!("Sur le PC Windows : bouton « Exporter le rapport » au format JSON, ou AtlasPCMonitor.exe --json -o rapport.json."),
        tr!("Ici : bouton ci-dessous, Ctrl+O, ou glisser le fichier .json sur la fenêtre."),
        tr!("Constats, fiche d'intervention, mode partage et comparaison fonctionnent comme sous Windows."),
    ];
    column(18.)
        .child(heading(
            tr!("Visionneuse"),
            tr!("Ouvrir un rapport Atlas PC Monitor"),
            tr!("L'inventaire matériel se fait sous Windows. Ici, Atlas PC Monitor affiche, compare et imprime les rapports JSON faits sur des PC Windows."),
        ))
        .child(
            card(None, [22., 20., 22., 20.], 10.)
                .children(steps.into_iter().enumerate().map(|(i, step)| text(format!("{}.  {step}", i + 1), theme::dim())))
                .child(skip(6., 10.))
                .child(
                    row(0.).child(
                        button("accueil-ouvrir", Kind::Primary, tr!("Ouvrir un rapport"))
                            .icon("open", None, 16.)
                            .on_click(move |_, window, cx| main.update(cx, |main, cx| main.pick_report(window, cx))),
                    ),
                ),
        )
}

// ====================================================================== vue d'ensemble / overview

pub fn overview(v: &View) -> Div {
    let data = v.data;
    let (host, machine, system) = (get(data, "system"), get(data, "machine"), get(data, "os"));
    let family = if truthy(get(machine, "SystemFamily")) { get(machine, "SystemFamily") } else { get(machine, "Model") };
    let who = fmt::joined(&[fmt::clean(get(machine, "Manufacturer")), fmt::clean(family)], " ");
    let mut windows = fmt::joined(&[fmt::clean(get(system, "Caption")), fmt::clean(get(system, "DisplayVersion"))], " ");
    if windows.is_empty() {
        windows = text_or_empty(get(host, "platform"));
    }
    let sub = fmt::dots(&[who, windows, fmt::clean(get(system, "OSArchitecture"))]);
    let mut page = column(24.)
        .child(heading(tr!("Vue d'ensemble · inventaire du {0}", stamp(data)), text_or_empty(get(host, "computer")), sub))
        .child(grid(cards(vec![findings_card(v), memory_card(data)]), if v.width >= 700. { 2 } else { 1 }, 20.));
    if truthy(system) {
        let titles = column(6.).child(tracked(tr!("PLAN DE LA CARTE"), theme::eyebrow())).child(text(tr!("Composants détectés"), theme::h2()));
        let legends = row(16.).child(legend(Level::Ok, tr!("OK"), false)).child(legend(Level::Watch, tr!("À surveiller"), false)).child(legend(
            Level::Fix,
            tr!("À corriger"),
            false,
        ));
        let map = card(None, [12., 12., 12., 12.], 0.).bg(color(p().board2)).rounded(px(12.));
        page = page.child(
            column(14.)
                .child(grid(
                    vec![titles.into_any_element(), legends.w_full().justify_end().into_any_element()],
                    if v.width >= 620. { 2 } else { 1 },
                    8.,
                ))
                .child(map.child(board_map(&v.main, model::board_chips(data, &v.win.findings), model::board_labels(data), v.width - 26.)))
                .child(text(tr!("Chaque piste prend la couleur de l'état de son composant. Cliquer une puce ouvre sa page."), theme::small())),
        );
    }
    if let Some(errors) = get(data, "errors").as_object().filter(|e| !e.is_empty()) {
        let mut names: Vec<String> = errors.keys().map(|key| translate(pages::source_label(key))).collect();
        names.sort();
        names.dedup();
        let hint = if truthy(get(data, "admin")) { String::new() } else { tr!(" Certaines exigent une session administrateur.") };
        page = page.child(text(tr!("Sources indisponibles : {0}.{1} Le détail figure sur chaque page.", names.join(", "), hint), theme::note()));
    }
    page.children(export::note(data).map(|n| text(n, theme::note())))
}

fn findings_card(v: &View) -> Div {
    let found = &v.win.findings;
    let count = |level| F::count(found, level);
    let big = if found.is_empty() { tr!("Diagnostic indisponible") } else { F::summary_text(found) };
    let tint = if count(F::FIX) > 0 {
        p().led
    } else if count(F::WATCH) > 0 {
        p().bright
    } else {
        p().solder
    };
    let urgent: Vec<&str> = found.iter().filter(|i| i.is_alert()).take(3).map(|i| i.title.as_str()).collect();
    card(Some(p().bright), [22., 20., 22., 20.], 12.)
        .child(tracked(tr!("BANC DE TEST · CONSTATS"), theme::eyebrow()))
        .child(text(big, theme::big().color(tint)))
        .child(
            row(14.)
                .flex_wrap()
                .child(legend(F::FIX, tr!("{0} à corriger", count(F::FIX)), count(F::FIX) == 0))
                .child(legend(F::WATCH, tr!("{0} à surveiller", count(F::WATCH)), count(F::WATCH) == 0))
                .child(legend(F::INFO, tr!("{0} à noter", count(F::INFO)), false))
                .child(legend(F::OK, tr!("{0} OK", count(F::OK)), count(F::OK) == 0)),
        )
        .when(!urgent.is_empty(), |d| d.child(text(urgent.join(" · "), theme::dim())))
        .child(
            row(0.)
                .w_full()
                .justify_end()
                .child(link_button("voir-constats", tr!("Voir les constats")).on_click(v.act(|win, _, cx| win.open_page(pages::FINDINGS, cx)))),
        )
}

fn memory_card(data: &Value) -> Div {
    let memory = get(data, "memory");
    let percent = get(memory, "percent");
    let amount = |key: &str| fmt::fmt_binary(get(memory, key));
    let line = tr!("<span style=\"color:{0}\">{1}</span> utilisés sur {2} · {3} disponibles", "", amount("used"), amount("total"), amount("free"));
    card(Some(p().bright), [22., 20., 22., 20.], 12.)
        .child(tracked(tr!("MÉMOIRE UTILISÉE"), theme::eyebrow()))
        .child(text(fmt::fmt_percent(percent), theme::bigger()))
        .child(trace_meter(num(percent).unwrap_or(0.)))
        .when(truthy(memory), |d| d.child(spanned(&line, theme::dim(), p().silk)))
}

// ====================================================================== constats / findings

pub fn findings_page(v: &View) -> Div {
    let (data, found) = (v.data, &v.win.findings);
    let count = |level| F::count(found, level);
    let title = if count(F::FIX) > 0 {
        tr!("{0} point(s) à corriger", count(F::FIX))
    } else if count(F::WATCH) > 0 {
        tr!("{0} point(s) à surveiller", count(F::WATCH))
    } else if found.is_empty() {
        tr!("Constats indisponibles")
    } else {
        tr!("Rien à corriger")
    };
    let mut sub = tr!("Diagnostic automatique de l'inventaire.");
    if found.is_empty() {
        sub = tr!("L'inventaire Windows n'a pas pu être lu.");
    } else if F::lacks_admin(data) {
        sub += &tr!(" L'inventaire a été lu sans droits administrateur : quelques sources manquent.");
    }
    let counters = F::LEVELS
        .into_iter()
        .map(|level| {
            let n = count(level);
            let tint = if n > 0 { theme::text_color(Some(level)) } else { p().dim };
            card(Some(theme::level_color(Some(level))), [20., 16., 20., 18.], 10.)
                .child(
                    row(4.)
                        .child(led(Some(level), 10., n == 0 && level != F::INFO))
                        .child(tracked(level.label().to_uppercase(), theme::eyebrow_dim())),
                )
                .child(text(n.to_string(), theme::counter().color(tint)))
        })
        .collect();

    let two = v.width >= 900.;
    let left_width = if two { v.width - 24. - ASIDE } else { v.width };
    let group = |level: Level, title: String| div().pt(px(6.)).child(tracked(title, theme::level().color(theme::text_color(Some(level)))));
    let mut left = column(12.);
    for level in [F::FIX, F::WATCH, F::INFO] {
        if count(level) == 0 {
            continue;
        }
        left = left.child(group(level, format!("{} ({})", level.label().to_uppercase(), count(level))));
        for (i, item) in found.iter().enumerate().filter(|(_, item)| item.level == level) {
            left = left.child(finding_card(v, item, i));
        }
    }
    if count(F::OK) > 0 {
        let chips = found
            .iter()
            .enumerate()
            .filter(|(_, item)| item.level == F::OK)
            .map(|(i, item)| {
                card(None, [14., 12., 16., 12.], 0.)
                    .w_full()
                    .id(("ok", i))
                    .tooltip(tip(item.detail.clone()))
                    .child(
                        row(8.)
                            .h_full()
                            .child(led(Some(F::OK), 10., false))
                            .child(text(item.title.clone(), theme::body()).flex_1().min_w_0())
                            .child(text(model::designator(item.page), theme::mono())),
                    )
                    .into_any_element()
            })
            .collect();
        left = left.child(group(F::OK, tr!("OK ({0})", count(F::OK)))).child(grid(chips, if left_width >= 640. { 3 } else { 1 }, 10.));
    }
    let aside = fiche_aside(v);
    let body = if two {
        div().flex().items_start().gap(px(24.)).w_full().child(left.flex_1()).child(aside.w(px(ASIDE)).flex_none())
    } else {
        column(24.).child(left).child(aside.w(px(320.)))
    };
    column(22.)
        .child(heading(tr!("Constats · banc de test du {0}", stamp(data)), title, sub))
        .child(grid(cards(counters), if v.width >= 680. { 4 } else { 2 }, 16.))
        .child(body)
}

const ASIDE: f32 = 320.;

fn finding_card(v: &View, item: &Finding, index: usize) -> impl IntoElement {
    let tint = theme::text_color(Some(item.level));
    let mut top = row(0.)
        .w_full()
        .child(tracked(item.label().to_uppercase(), theme::level().color(tint)))
        .child(tracked(format!(" · {}", translate(item.topic).to_uppercase()), Role { weight: 400, ..theme::level().color(p().dim) }))
        .child(spacer());
    if !item.page.is_empty() {
        let page = item.page;
        top = top.child(link_button(("page", index), translate(page)).on_click(v.act(move |win, _, cx| win.open_page(page, cx))));
    }
    let id = |part: &'static str| (part, index);
    let body = column(6.)
        .flex_1()
        .child(top)
        .child(selectable(id("titre"), item.title.clone(), theme::h3()))
        .when(!item.detail.is_empty(), |d| d.child(selectable(id("detail"), item.detail.clone(), theme::body())))
        .when(!item.advice.is_empty(), |d| d.child(advice_line(&item.advice)));
    let advice = if item.advice.is_empty() { String::new() } else { format!("→ {}", item.advice) };
    let parts = [format!("[{}] {}", item.label(), item.title), item.detail.clone(), advice];
    let copy = parts.iter().filter(|p| !p.is_empty()).cloned().collect::<Vec<_>>().join("\n");
    let main = v.main.clone();
    card(None, [20., 18., 20., 18.], 0.)
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            let window_id = window.window_handle().window_id();
            main.update(cx, |main, cx| {
                main.open_menu(window_id, event.position, vec![(tr!("Copier ce constat"), copy.clone(), tr!("Constat copié"))], cx)
            });
        })
        .child(div().flex().items_start().gap(px(18.)).child(ring_led(item.level)).child(body))
}

fn fiche_aside(v: &View) -> Div {
    let thresholds = [
        tr!("SEUILS · crates/core/src/findings.rs"),
        tr!("usure SSD ≥ {0} %", F::DISK_WEAR_FIX),
        tr!("volume libre < {0} %", F::VOLUME_FREE_WATCH),
        tr!("usure batterie ≥ {0} %", F::BATTERY_WEAR_WATCH),
        tr!("pilote graphique > 1 an"),
        tr!("sans redémarrage ≥ {0} j", F::UPTIME_WATCH_DAYS),
    ];
    card(Some(p().bright), [22., 20., 22., 20.], 12.)
        .child(tracked(tr!("FICHE D'INTERVENTION"), theme::eyebrow()))
        .child(text(tr!("Les points à surveiller et à corriger, avec leurs conseils, partent sur la fiche A4."), theme::body()))
        .child(
            button("aside-fiche", Kind::Primary, tr!("Préparer la fiche"))
                .icon("print", None, 16.)
                .fill()
                .on_click(v.act(|win, w, cx| win.open_fiche(w, cx))),
        )
        .child(separator())
        .child(text(thresholds.join("\n"), theme::mono()))
}

// ====================================================================== pages de détail / detail pages

pub fn detail_page(v: &View, name: &'static str) -> Div {
    let data = v.data;
    let (title, sub) = model::page_heading(data, name);
    let mut page = column(22.).child(heading(format!("{} · {}", model::designator(name), translate(name)), title, sub));
    let mut sections = pages::build_page(data, name);
    if name == "Mémoire" && !rows(data, "ram").is_empty() {
        page = memory_extras(v, page);
        // déjà dessinés au-dessus — already drawn above
        let apart = [tr!("Synthèse"), tr!("Évolution possible")];
        sections.retain(|s| !apart.contains(&s.title) && !s.title.starts_with(&tr!("Barrette")));
    }
    page.children(sections.into_iter().enumerate().map(|(i, s)| section_card(v, format!("{name}-{i}"), s)))
        .children(export::note(data).map(|n| text(n, theme::note())))
}

fn section_card(v: &View, id: String, section: Section) -> Div {
    let inset = |child: Div| div().px(px(14.)).pb(px(4.)).child(child);
    let missing = section.rows.is_empty();
    let (note, role) =
        if section.note.is_empty() { (tr!("Aucune information détectée."), theme::dim()) } else { (section.note.clone(), theme::note()) };
    card(None, [8., 18., 8., 12.], 8.)
        .child(inset(div().child(tracked(section.title.to_uppercase(), theme::eyebrow()))))
        .when(!missing, |d| d.child(v.table(id, None, section.rows.into_iter().map(|r| vec![r.label, r.value]).collect())))
        .when(missing || !section.note.is_empty(), |d| d.child(inset(text(note, role))))
        .when(!section.tip.is_empty(), |d| d.child(inset(text(section.tip, theme::small())).pt(px(4.))))
}

fn memory_extras(v: &View, page: Div) -> Div {
    let data = v.data;
    let memory = get(data, "memory");
    let amount = |key: &str| fmt::fmt_binary(get(memory, key));
    let max = num(get(get(data, "memoryarray"), "MaxCapacity"))
        .filter(|n| *n != 0.)
        .map(|kb| fmt::binary(Some(kb * 1024.)))
        .unwrap_or_else(|| EMPTY.into());
    let stats = [
        (tr!("Installée"), amount("installed"), tr!("{0} barrette(s)", rows(data, "ram").len())),
        (tr!("Utilisable"), amount("total"), tr!("vue par Windows")),
        (tr!("Utilisée"), amount("used"), tr!("{0} au moment de l'analyse", fmt::fmt_percent(get(memory, "percent")))),
        (tr!("Max. déclaré"), max, tr!("par la carte mère")),
    ];
    let stats = stats
        .into_iter()
        .map(|(title, value, sub)| {
            card(None, [18., 16., 18., 16.], 6.)
                .child(tracked(title.to_uppercase(), theme::eyebrow_dim()))
                .child(text(value, theme::stat()))
                .child(text(sub, theme::small()))
        })
        .collect();

    let tag = |odd: bool| {
        let role = theme::tag().color(if odd { p().warn_text } else { p().link });
        div().flex_none().px(px(10.)).py(px(3.)).child(tracked(if odd { tr!("DÉPAREILLÉE") } else { tr!("RÉFÉRENCE") }, role))
    };
    let sticks = model::stick_views(data).into_iter().enumerate().map(|(i, stick)| {
        column(10.)
            .child(row(10.).child(text(stick.slot, theme::mono_strong())).child(text(stick.bank, theme::mono())).child(tag(stick.odd)))
            .child(dimm(v.width - 50.))
            .child(selectable(("barrette", i), stick.spec, theme::mono()))
    });
    let slots = card(None, [24., 22., 24., 22.], 20.)
        .child(
            div()
                .flex()
                .items_end()
                .w_full()
                .child(
                    column(6.).flex_1().child(tracked(tr!("EMPLACEMENTS"), theme::eyebrow())).child(text(tr!("Barrettes installées"), theme::h2())),
                )
                .child(text(tr!("vue de face · échelle indicative"), theme::mono()).flex_none()),
        )
        .children(sticks);

    let mut pair = vec![];
    if let Some((advice, routes)) = model::upgrade_routes(data) {
        let mut frame = card(Some(p().bright), [22., 20., 22., 20.], 10.)
            .child(tracked(tr!("CONSEILLER D'ÉVOLUTION"), theme::eyebrow()))
            .child(text(tr!("Évolution possible"), theme::h3()));
        if advice.upgradable {
            // Le début du texte, puis la référence en police mono. — The start of the text, then the reference in the monospace font.
            let line = tr!("Barrettes à acheter : <span style=\"color:{0}; font-family:{1}\">{2}</span>", "", "", advice.spec);
            let lead = line.split("<span").next().unwrap_or_default().trim_end().to_string();
            frame = frame.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .gap_x(px(5.))
                    .child(text(lead, theme::dim()))
                    .child(text(advice.spec.clone(), Role { family: MONO, ..theme::dim().color(p().silk) })),
            );
            let widest = routes.iter().map(|(_, target, _)| target.chars().count()).max().unwrap_or(0) as f32 * 17.6;
            let routes = routes.into_iter().map(|(start, target, action)| {
                column(4.)
                    .child(
                        row(10.)
                            .w_full()
                            .child(text(start, theme::mono()).flex_none().w(px(46.)))
                            .child(route_trace())
                            .child(text(target, theme::big()).flex_none().w(px(widest)).whitespace_nowrap().text_right()),
                    )
                    .child(div().pl(px(56.)).child(text(action, theme::body())))
            });
            frame = frame.child(column(4.).pt(px(8.)).children(routes));
        }
        pair.push(frame.child(skip(6., 10.)).child(separator()).child(text(advice.notes.join(" "), theme::small())));
    }
    let (headers, table) = model::stick_table(data);
    pair.push(
        card(None, [8., 20., 8., 12.], 8.)
            .child(div().px(px(14.)).pb(px(4.)).child(tracked(tr!("DÉTAIL PAR BARRETTE"), theme::eyebrow())))
            .child(v.table("barrettes", Some(headers), table)),
    );
    page.child(grid(cards(stats), if v.width >= 680. { 4 } else { 2 }, 14.)).child(slots).child(grid(
        cards(pair),
        if v.width >= 820. { 2 } else { 1 },
        20.,
    ))
}

// ====================================================================== recherche / search

pub fn search_page(v: &View, query: &str) -> Div {
    let hits = pages::search(v.data, query);
    let sub = tr!("Recherche dans toutes les pages, sans tenir compte des accents. Échap pour revenir.");
    let page = column(18.).child(heading(tr!("Recherche"), tr!("{0} résultat(s) pour « {1} »", hits.len(), query), sub));
    if hits.is_empty() {
        return page;
    }
    let headers = vec![tr!("Emplacement"), tr!("Propriété"), tr!("Valeur")];
    let lines = hits.into_iter().map(|(page, section, row)| vec![format!("{} › {section}", translate(page)), row.label, row.value]).collect();
    page.child(card(None, [8., 12., 8., 12.], 0.).child(v.table("recherche", Some(headers), lines)))
}
