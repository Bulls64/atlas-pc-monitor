//! Plan de la carte et barrettes mémoire : les composants du poste dessinés comme des puces sur un circuit imprimé.
//! Chaque piste prend la couleur de l'état de son composant ; cliquer une puce ouvre sa page.
//!
//! Board map and memory modules: the computer's components drawn as chips on a printed circuit board.
//! Each trace takes the color of its component's status; clicking a chip opens its page.

use atlas_core::i18n::translate;
use atlas_core::model::Chip;
use atlas_core::tr;
use gpui::prelude::*;
use gpui::*;

use crate::theme::{self, color, p};
use crate::widgets::{disc, glow, ring, text, tip, tracked, via};
use crate::window::MainWindow;

const BASE_W: f32 = 944.;
const BASE_H: f32 = 448.;
const MAX_SCALE: f32 = 1.25;

/// (puce, [x, y, largeur, hauteur], piste) — (chip, [x, y, width, height], trace)
type Place = (&'static str, [f32; 4], &'static [(f32, f32)]);
const PLACES: [Place; 7] = [
    ("ram", [40., 64., 232., 96.], &[(272., 112.), (320., 112.), (320., 172.), (360., 172.)]),
    ("disks", [40., 280., 232., 96.], &[(272., 328.), (320., 328.), (320., 268.), (360., 268.)]),
    ("gpu", [672., 64., 232., 96.], &[(672., 112.), (624., 112.), (624., 172.), (584., 172.)]),
    ("net", [672., 280., 232., 96.], &[(672., 328.), (624., 328.), (624., 268.), (584., 268.)]),
    ("battery", [372., 344., 200., 72.], &[(472., 344.), (472., 312.)]),
    ("bios", [392., 32., 160., 56.], &[(472., 88.), (472., 128.)]),
    ("cpu", [372., 140., 200., 160.], &[]),
];

fn chip_color(chip: &Chip) -> Hsla {
    color(if chip.level.is_none() { p().via_off } else { theme::level_color(chip.level) })
}

/// Trait à extrémités et angles arrondis. — Line with rounded ends and corners.
pub fn stroke(window: &mut Window, points: &[Point<Pixels>], width: f32, tint: Hsla) {
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(points[0]);
    points[1..].iter().for_each(|to| path.line_to(*to));
    if let Ok(path) = path.build() {
        window.paint_path(path, tint);
    }
    if tint.a >= 1. {
        for end in points {
            window.paint_quad(disc(*end, width / 2., tint));
        }
    }
}

pub fn board_map(main: &Entity<MainWindow>, chips: Vec<Chip>, labels: (String, String), width: f32) -> impl IntoElement {
    let scale = (width / BASE_W).min(MAX_SCALE);
    let shift = (width - BASE_W * scale) / 2.;
    let colors: Vec<(Hsla, bool)> =
        PLACES.iter().map(|(key, ..)| chips.iter().find(|c| c.key == *key).map(|c| (chip_color(c), c.level.is_some())).unwrap_or_default()).collect();
    let traces = canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let at = |x: f32, y: f32| point(b.left() + px(shift + x * scale), b.top() + px(y * scale));
            // traces, puis points de soudure aux coudes — traces, then solder points at the bends
            for ((_, _, trace), (tint, lit)) in PLACES.iter().zip(&colors) {
                if trace.is_empty() {
                    continue;
                }
                let points: Vec<Point<Pixels>> = trace.iter().map(|(x, y)| at(*x, *y)).collect();
                if *lit && p().dark {
                    stroke(window, &points, 9. * scale, tint.opacity(0.22));
                }
                stroke(window, &points, 3. * scale, *tint);
                for bend in &points[1..points.len() - 1] {
                    if *lit {
                        glow(window, *bend, 12. * scale, *tint, 0.45);
                    }
                    via(window, *bend, *tint, false, scale);
                }
            }
            // broches du processeur (masquées au centre par la puce) — processor pins (hidden in the middle by the chip)
            let copper = color(p().copper);
            let mut pin = |x: f32, y: f32, w: f32, h: f32| window.paint_quad(fill(Bounds::new(at(x, y), size(px(w * scale), px(h * scale))), copper));
            (0..14).for_each(|i| pin(360., 148. + 11. * i as f32, 224., 3.));
            (0..17).for_each(|i| pin(380. + 11. * i as f32, 128., 3., 184.));
        },
    )
    .absolute()
    .size_full();

    let label = theme::designator().size(10.5 * scale);
    let mut map = div().relative().w(px(width)).h(px((BASE_H * scale).round())).child(traces);
    for (key, rect, _) in PLACES {
        if let Some(chip) = chips.iter().find(|c| c.key == key) {
            map = map.child(chip_view(main, chip, rect, scale, shift));
        }
    }
    map.child(div().absolute().left(px(shift + 20. * scale)).top(px(12. * scale)).child(tracked(labels.0, label)))
        .child(div().absolute().right(px(shift + 20. * scale)).bottom(px(12. * scale)).child(tracked(labels.1, label.color(p().dim))))
}

fn chip_view(main: &Entity<MainWindow>, chip: &Chip, rect: [f32; 4], scale: f32, shift: f32) -> impl IntoElement {
    let p = p();
    let [x, y, w, h] = rect.map(|v| v * scale);
    let (is_cpu, missing) = (chip.key == "cpu", chip.level.is_none());
    let s = move |v: f32| px(v * scale - 1.); // positions depuis le bord extérieur — positions from the outer edge
    let border = if is_cpu && p.dark { 0xe9a43d80 } else { p.border2 };
    let silk = if missing { p.dim } else { p.silk };
    let hint = if chip.issue.is_empty() {
        tr!("Ouvrir la page {0}", translate(chip.page))
    } else {
        tr!("{0}\nOuvrir la page {1}", chip.issue, translate(chip.page))
    };
    let designator = tracked(chip.designator.clone(), theme::designator().size(10.5 * scale));
    let title_role = theme::h3().size(if is_cpu { 19. } else { 17. } * scale).color(silk);
    let line_role = theme::mono().size(11.5 * scale);
    let line = |top: f32| div().absolute().top(s(top)).left(s(16.)).right(s(16.));

    let mut frame = div()
        .id(chip.key)
        .absolute()
        .left(px(shift + x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .rounded(px(if is_cpu { 6. } else { 8. } * scale))
        .bg(color(if is_cpu { p.panel2 } else { p.panel }))
        .border_1()
        .border_color(color(border))
        .when(missing, |d| d.border_dashed())
        .cursor_pointer()
        .hover(move |s| s.border_color(color(p.bright)))
        .tab_index(0)
        .focus_visible(move |s| s.border_color(color(p.link)))
        .tooltip(tip(hint));
    if is_cpu {
        let centered = |top: f32| div().absolute().top(s(top)).left(s(14.)).right(s(14.)).flex().flex_col().items_center();
        frame = frame
            .child(centered(16.).child(designator))
            .child(centered(38.).h(px(52. * scale)).overflow_hidden().child(text(chip.title.clone(), title_role).text_center()))
            .child(centered(96.).children(chip.lines.iter().map(|l| text(l.clone(), line_role).whitespace_nowrap())))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, window, _| window.paint_quad(ring(b.center(), 4.25 * scale, transparent_black(), 1.5 * scale, color(p.copper))),
                )
                .absolute()
                .left(s(5.))
                .top(s(5.))
                .size(px(16. * scale)),
            );
    } else {
        let mut top = if rect[3] < 80. { 12. } else { 14. };
        frame = frame.child(line(top).child(designator));
        top += 17.;
        frame = frame.child(line(top).child(text(chip.title.clone(), title_role).truncate()));
        top += 23.;
        let issue = Some((&chip.issue, theme::text_color(chip.level))).filter(|(issue, _)| !issue.is_empty());
        for (value, tint) in chip.lines.iter().map(|l| (l, p.dim)).chain(issue) {
            if top + 15. > rect[3] - 4. {
                break;
            }
            frame = frame.child(line(top).child(text(value.clone(), line_role.color(tint)).truncate()));
            top += 16.;
        }
        let tint = chip_color(chip);
        let led = canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                if missing {
                    window.paint_quad(ring(b.center(), 5. * scale, transparent_black(), 2. * scale, tint));
                } else {
                    glow(window, b.center(), 11. * scale, tint, 0.7);
                    window.paint_quad(disc(b.center(), 5. * scale, tint));
                }
            },
        );
        frame = frame.child(led.absolute().right(s(8.)).top(s(8.)).size(px(24. * scale)));
    }
    let (main, page) = (main.clone(), chip.page);
    frame.on_click(move |_, _, cx| main.update(cx, |main, cx| main.open_page(page, cx)))
}

/// Barrette mémoire vue de face, dessinée sur 680 × 104. — Memory module, front view, drawn at 680 × 104.
pub fn dimm(width: f32) -> impl IntoElement {
    let width = width.clamp(300., 680.);
    let scale = width / 680.;
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let at = |x: f32, y: f32| point(b.left() + px(x * scale), b.top() + px(y * scale));
            let rect = |x: f32, y: f32, w: f32, h: f32| Bounds::new(at(x, y), size(px(w * scale), px(h * scale)));
            // Vert de circuit imprimé, plus clair que les cartes en thème sombre pour que la barrette s'en détache.
            // Circuit board green, lighter than the cards in the dark theme so that the module stands out.
            let pcb = color(if p().dark { 0x24493cff } else { 0x142520ff });
            let round = |r: f32| Corners::all(px(r * scale));
            let line = |b: Bounds<Pixels>, r: f32, bg: Hsla, w: f32, tint: u32, style| quad(b, round(r), bg, Edges::all(px(w)), color(tint), style);
            window.paint_quad(line(rect(4., 4., 672., 68.), 4., pcb, 1., 0xc98a4b5a, BorderStyle::Solid));
            window.paint_quad(fill(rect(4., 66., 536., 14.), pcb));
            window.paint_quad(fill(rect(556., 66., 120., 14.), pcb));
            for x in [4., 676.] {
                window.paint_quad(disc(at(x, 40.), 6. * scale, color(p().panel)));
                // encoches latérales — side notches
            }
            for x in [56., 176., 296., 416.] {
                window.paint_quad(line(rect(x, 14., 96., 44.), 3., color(0x0c1512ff), 1., 0xeef4f01e, BorderStyle::Solid));
            }
            window.paint_quad(line(rect(540., 16., 110., 40.), 3., transparent_black(), 1., 0xeef4f02e, BorderStyle::Dashed));
            for (x, w) in [(20., 500.), (560., 96.)] {
                window.paint_quad(fill(rect(x, 63.25, w, 1.5), color(0xc98a4b73)));
            }
            for (start, end) in [(16., 540.), (556., 664.)] {
                let mut x = start + 1.;
                while x + 6. <= end {
                    window.paint_quad(fill(rect(x, 78., 6., 20.), color(0xc98a4bff)).corner_radii(round(1.)));
                    x += 9.;
                }
            }
        },
    )
    .w(px(width))
    .h(px((104. * scale).round()))
    .flex_none()
}

/// Piste du conseiller : de la capacité actuelle (point creux) à la cible (point plein).
/// Advisor trace: from the current capacity (hollow dot) to the target (solid dot).
pub fn route_trace() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |b, _, window, _| {
            let tint = color(p().bright);
            let (from, to) = (point(b.left() + px(8.), b.center().y), point(b.right() - px(8.), b.center().y));
            stroke(window, &[from, to], 3., tint);
            via(window, from, tint, false, 1.);
            via(window, to, tint, true, 1.);
        },
    )
    .h(px(18.))
    .flex_1()
    .min_w(px(80.))
}
