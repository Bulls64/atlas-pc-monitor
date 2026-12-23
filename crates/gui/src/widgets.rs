//! Composants dessinés à la manière d'une carte électronique (LED, pistes, points de soudure), textes, boutons, tableaux.
//!
//! Components drawn like a circuit board (LEDs, traces, solder points), texts, buttons, tables.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::Arc;

use atlas_core::findings::Level;
use atlas_core::formatting as f;
use atlas_core::tr;
use gpui::prelude::*;
use gpui::*;
use gpui_base::SelectableText;

use crate::theme::{self, color, p, Role};
use crate::window::MainWindow;

// ---------------------------------------------------------------------- textes / texts

fn font_of(role: &Role) -> Font {
    let mut found = font(role.family);
    found.weight = FontWeight(role.weight as f32);
    found
}

/// Boîte au style du rôle, avec retour à la ligne. — Box with the role's style, wrapping.
pub fn styled(role: Role) -> Div {
    div()
        .font_family(role.family)
        .text_size(px(role.size))
        .font_weight(FontWeight(role.weight as f32))
        .text_color(color(role.color))
        .line_height(role.line_height())
}

pub fn text(value: impl Into<SharedString>, role: Role) -> Div {
    styled(role).child(value.into())
}

/// Texte sélectionnable à la souris (Ctrl+C pour copier). — Text selectable with the mouse (Ctrl+C to copy).
pub fn selectable(id: impl Into<ElementId>, value: impl Into<SharedString>, role: Role) -> Div {
    styled(role).child(SelectableText::new(id, value).selection_color(color(p().solder).opacity(0.4)))
}

/// Ligne de texte avec interlettrage : GPUI n'en a pas, chaque lettre est donc posée à la main.
/// Line of text with tracking: GPUI has none, so each letter is placed by hand.
#[derive(IntoElement)]
pub struct Tracked {
    text: SharedString,
    role: Role,
}

pub fn tracked(value: impl Into<SharedString>, role: Role) -> Tracked {
    Tracked { text: value.into(), role }
}

impl RenderOnce for Tracked {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let role = self.role;
        let mut x = px(0.);
        let mut glyphs = Vec::with_capacity(self.text.len());
        for letter in self.text.chars() {
            let letter = SharedString::from(letter.to_string());
            let run = TextRun {
                len: letter.len(),
                font: font_of(&role),
                color: color(role.color),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window.text_system().shape_line(letter, px(role.size), &[run], None);
            let width = line.width();
            glyphs.push((x, line));
            x += width + px(role.tracking);
        }
        let height = role.line_height();
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                for (x, line) in glyphs {
                    let _ = line.paint(point(bounds.left() + x, bounds.top()), height, TextAlign::Left, None, window, cx);
                }
            },
        )
        .w(x)
        .h(height)
        .flex_none()
    }
}

// ---------------------------------------------------------------------- mise en page / layout

pub fn column(gap: f32) -> Div {
    div().flex().flex_col().w_full().min_w_0().gap(px(gap))
}

pub fn row(gap: f32) -> Div {
    div().flex().items_center().gap(px(gap))
}

pub fn spacer() -> Div {
    div().flex_1()
}

/// Carte du thème ; `top` : filet de couleur en haut. — Theme card; `top`: colored rule at the top.
pub fn card(top: Option<u32>, padding: [f32; 4], gap: f32) -> Div {
    let [left, above, right, below] = padding;
    let frame = div().relative().flex().flex_col().min_w_0().rounded(px(10.)).bg(color(p().panel)).border_1().border_color(color(p().border));
    let frame = match top {
        // Filet peint par-dessus la bordure et rogné par l'arrondi. — Rule painted over the border and clipped by the rounding.
        Some(rule) => frame.child(top_rule(rule)).pt(px(above + 2.)),
        None => frame.pt(px(above)),
    };
    frame.pl(px(left)).pr(px(right)).pb(px(below)).gap(px(gap))
}

fn top_rule(rule: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let quad =
                quad(b, Corners::all(px(10.)), transparent_black(), Edges { top: px(3.), ..Default::default() }, color(rule), BorderStyle::Solid);
            window.with_content_mask(Some(ContentMask { bounds: Bounds::new(b.origin, size(b.size.width, px(8.))) }), |w| w.paint_quad(quad));
        },
    )
    .absolute()
    .top(px(-1.))
    .left(px(-1.))
    .right(px(-1.))
    .h(px(40.))
}

/// Espace ajouté à l'écart normal d'une colonne. — Space added to a column's normal gap.
pub fn skip(extra: f32, gap: f32) -> Div {
    div().flex_none().h(px(extra)).mt(px(-gap))
}

pub fn separator() -> Div {
    div().h(px(1.)).w_full().flex_none().bg(color(p().border2))
}

/// Répartit des éléments en colonnes de même largeur. — Lays items out in columns of equal width.
pub fn grid(items: Vec<AnyElement>, columns: usize, gap: f32) -> Div {
    let columns = columns.max(1);
    let mut rows = column(gap);
    let mut items = items.into_iter().peekable();
    while items.peek().is_some() {
        let mut line = div().flex().w_full().gap(px(gap));
        for _ in 0..columns {
            line = line.child(match items.next() {
                Some(item) => div().flex().flex_1().flex_basis(px(0.)).min_w_0().child(item),
                None => div().flex_1().flex_basis(px(0.)),
            });
        }
        rows = rows.child(line);
    }
    rows
}

// ---------------------------------------------------------------------- dessin / drawing

pub fn disc(center: Point<Pixels>, radius: f32, fill: Hsla) -> PaintQuad {
    ring(center, radius, fill, 0., transparent_black())
}

/// Disque avec contour (rayon extérieur). — Disc with an outline (outer radius).
pub fn ring(center: Point<Pixels>, radius: f32, fill: Hsla, width: f32, stroke: Hsla) -> PaintQuad {
    let r = px(radius);
    quad(
        Bounds::new(point(center.x - r, center.y - r), size(r * 2., r * 2.)),
        Corners::all(r),
        fill,
        Edges::all(px(width)),
        stroke,
        BorderStyle::Solid,
    )
}

/// Halo lumineux, en thème sombre seulement. — Glow, in the dark theme only.
pub fn glow(window: &mut Window, center: Point<Pixels>, radius: f32, tint: Hsla, strength: f32) {
    if !p().dark {
        return;
    }
    let r = px(radius * 0.6);
    let bounds = Bounds::new(point(center.x - r, center.y - r), size(r * 2., r * 2.));
    let shadow = BoxShadow {
        color: tint.opacity(strength),
        offset: point(px(0.), px(0.)),
        blur_radius: px(radius * 0.5),
        spread_radius: px(0.),
        inset: false,
    };
    window.paint_drop_shadows(bounds, Corners::all(r), &[shadow]);
}

/// Point de soudure. — Solder point.
pub fn via(window: &mut Window, center: Point<Pixels>, tint: Hsla, filled: bool, scale: f32) {
    let fill = if filled { tint } else { color(p().board2) };
    window.paint_quad(ring(center, 6.5 * scale, fill, 3. * scale, tint));
}

/// LED d'état ; `off` : simple anneau (compteur à zéro). — Status LED; `off`: plain ring (counter at zero).
pub fn led(level: Option<Level>, diameter: f32, off: bool) -> impl IntoElement {
    let side = diameter + 10.;
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (center, tint, r) = (b.center(), color(theme::level_color(level)), diameter / 2.);
            if off {
                window.paint_quad(ring(center, r, transparent_black(), 2., tint));
                return;
            }
            if matches!(level, Some(Level::Ok | Level::Watch | Level::Fix)) {
                glow(window, center, r + 5., tint, 0.85);
            }
            window.paint_quad(disc(center, r, tint));
        },
    )
    .size(px(side))
    .flex_none()
}

pub fn ring_led(level: Level) -> impl IntoElement {
    let tint = color(theme::level_color(Some(level)));
    div()
        .flex()
        .flex_none()
        .size(px(36.))
        .items_center()
        .justify_center()
        .relative()
        .child(led(Some(level), 14., false))
        .child(div().absolute().inset(px(1.25)).rounded_full().border(px(1.5)).border_color(tint))
}

/// Séparateur en piste de circuit, sous l'en-tête. — Circuit-trace separator, under the header.
pub fn bus_line() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |b, _, window, _| {
            let (p, w) = (p(), b.size.width);
            let bar = |x: Pixels, width: Pixels| Bounds::new(point(b.left() + x, b.top() + px(6.)), size(width, px(2.)));
            window.paint_quad(fill(bar(px(0.), w), color(p.border2)));
            window.paint_quad(fill(bar(w * 0.14, w * 0.33), color(p.solder).opacity(0.55)));
            for (at, tint) in [(0.14, p.copper), (0.47, p.solder), (0.83, p.copper)] {
                window.paint_quad(ring(point(b.left() + w * at, b.top() + px(7.)), 6., color(p.board), 3., color(tint)));
            }
        },
    )
    .h(px(14.))
    .w_full()
}

/// Jauge en piste : un point de soudure s'allume à chaque palier franchi. — Trace gauge: a solder point lights up at each step reached.
pub fn trace_meter(percent: f64) -> impl IntoElement {
    let percent = percent.clamp(0., 100.) as f32;
    let bar = canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (p, w) = (p(), b.size.width - px(2.));
            let (x0, y) = (b.left() + px(1.), b.top() + px(12.));
            let strip = |width: Pixels, h: f32, tint: Hsla| {
                fill(Bounds::new(point(x0, y - px(h / 2.)), size(width, px(h))), tint).corner_radii(Corners::all(px(h / 2.)))
            };
            window.paint_quad(strip(w, 3., color(p.rail)));
            let solder = color(p.solder);
            let end = w * (percent / 100.);
            if p.dark {
                window.paint_quad(strip(end, 8., solder.opacity(0.25)));
            }
            window.paint_quad(strip(end, 3., solder));
            for step in [25., 50., 75.] {
                let (on, center) = (percent >= step, point(x0 + w * (step / 100.), y));
                if on {
                    glow(window, center, 11., solder, 0.5);
                }
                via(window, center, if on { solder } else { color(p.via_off) }, on, 1.);
            }
        },
    );
    let mark = |value: f64| text(f::percent(Some(value)), theme::mono().size(10.)).flex_1();
    div().relative().w_full().h(px(42.)).child(bar.size_full().absolute()).child(
        div()
            .absolute()
            .top(px(26.))
            .left_0()
            .right_0()
            .flex()
            .child(text("0", theme::mono().size(10.)).flex_1())
            .child(mark(50.).text_center())
            .child(mark(100.).text_right()),
    )
}

/// Trame de points du fond, comme le site. — Dot grid of the background, like the website.
pub fn dot_grid() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |b, _, window, _| {
            let tint = color(p().dot);
            let mut y = px(12.);
            while y < b.size.height {
                let mut x = px(12.);
                while x < b.size.width {
                    window.paint_quad(disc(point(b.left() + x, b.top() + y), 1.1, tint));
                    x += px(24.);
                }
                y += px(24.);
            }
        },
    )
    .absolute()
    .size_full()
}

// ---------------------------------------------------------------------- icônes / icons

const ICONS: &[(&str, &str)] = &[
    ("search", r#"<circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/>"#),
    ("cross", r#"<path d="M5 5l14 14M19 5L5 19" stroke-width="4"/>"#),
    ("refresh", r#"<path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 4v7h-7"/>"#),
    (
        "globe",
        r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3z"/>"#,
    ),
    ("share", r#"<path d="M12 3l7 3v5c0 5-3.5 8.5-7 10-3.5-1.5-7-5-7-10V6z"/><path d="M9 12h6"/>"#),
    (
        "sun",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>"#,
    ),
    ("moon", r#"<path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"/>"#),
    ("print", r#"<path d="M7 9V3h10v6"/><rect x="3" y="9" width="18" height="8" rx="2"/><path d="M7 14h10v7H7z"/>"#),
    ("export", r#"<path d="M12 3v12"/><path d="M7 10l5 5 5-5"/><path d="M4 21h16"/>"#),
    ("copy", r#"<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/>"#),
    ("compare", r#"<path d="M7 4v16"/><path d="M3 8l4-4 4 4"/><path d="M17 20V4"/><path d="M13 16l4 4 4-4"/>"#),
    (
        "open",
        r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 11v5"/><path d="M9.5 13.5L12 11l2.5 2.5"/>"#,
    ),
    ("arrow", r#"<path d="M5 12h14"/><path d="M13 6l6 6-6 6"/>"#),
    (
        "settings",
        r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>"#,
    ),
    ("admin", r#"<path d="M12 3l7 3v5c0 5-3.5 8.5-7 10-3.5-1.5-7-5-7-10V6z"/><path d="M9 12l2 2 4-4"/>"#),
];

/// Icônes et logo, dessinés en SVG dans le code. — Icons and logo, drawn as SVG in the code.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let Some(body) = path.strip_prefix("atlas/").and_then(|name| ICONS.iter().find(|(n, _)| *n == name)).map(|(_, body)| body) else {
            return Ok(None);
        };
        Ok(Some(Cow::Owned(
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"24\" height=\"24\" fill=\"none\" stroke=\"#000\" stroke-width=\"2\" \
                 stroke-linecap=\"round\" stroke-linejoin=\"round\">{body}</svg>"
            )
            .into_bytes(),
        )))
    }
    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec![])
    }
}

pub fn icon(name: &'static str, tint: u32, side: f32) -> Svg {
    svg().path(format!("atlas/{name}")).size(px(side)).flex_none().text_color(color(tint))
}

pub fn logo_svg() -> String {
    let p = p();
    let hex = |v: u32| format!("#{:06x}", v >> 8);
    let pins: String = [13, 20, 27].iter().map(|x| format!("<path d=\"M{x} 3v4M{x} 33v4M3 {x}h4M33 {x}h4\"/>")).collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 40 40\" width=\"80\" height=\"80\" fill=\"none\"><g stroke=\"{}\" stroke-width=\"2\" \
         stroke-linecap=\"round\">{pins}</g><rect x=\"8\" y=\"8\" width=\"24\" height=\"24\" rx=\"4\" fill=\"{}\" stroke=\"{b}\" stroke-width=\"2\"/>\
         <path d=\"M20 13l7 7-7 7-7-7z\" fill=\"{}\"/><circle cx=\"12.5\" cy=\"12.5\" r=\"1.6\" fill=\"{b}\"/></svg>",
        hex(p.copper), hex(p.panel2), hex(p.solder), b = hex(p.bright)
    )
}

pub fn logo(side: f32) -> Img {
    img(Arc::new(Image::from_bytes(ImageFormat::Svg, logo_svg().into_bytes()))).size(px(side)).flex_none()
}

// ---------------------------------------------------------------------- info-bulle / tooltip

pub struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Décalée du pointeur, comme une info-bulle du système. — Offset from the pointer, like a system tooltip.
        div().pl(px(6.)).pt(px(10.)).child(
            div()
                .max_w(px(460.))
                .p(px(6.))
                .bg(color(p().panel2))
                .border_1()
                .border_color(color(p().border2))
                .child(text(self.0.clone(), theme::body())),
        )
    }
}

pub fn tip(value: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let value = value.into();
    move |_, cx| cx.new(|_| Tip(value.clone())).into()
}

// ---------------------------------------------------------------------- boutons / buttons

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Plain,
    Primary,
    Icon,
    Language,
    /// bouton à deux états : enfoncé = cuivre vif — two-state button: pressed = bright copper
    Toggle(bool),
    Choice(bool),
    Link,
}

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    kind: Kind,
    label: SharedString,
    icon: Option<(&'static str, Option<u32>, f32)>,
    trailing: bool,
    disabled: bool,
    fill: bool,
    tip: Option<SharedString>,
    click: Option<Click>,
}

pub fn button(id: impl Into<ElementId>, kind: Kind, label: impl Into<SharedString>) -> Button {
    Button { id: id.into(), kind, label: label.into(), icon: None, trailing: false, disabled: false, fill: false, tip: None, click: None }
}

/// Lien « TEXTE → » des cartes. — "TEXT →" link of the cards.
pub fn link_button(id: impl Into<ElementId>, label: String) -> Button {
    let mut link = button(id, Kind::Link, label.to_uppercase()).icon("arrow", None, 14.);
    link.trailing = true;
    link
}

impl Button {
    pub fn icon(mut self, name: &'static str, tint: Option<u32>, side: f32) -> Self {
        self.icon = Some((name, tint, side));
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Prend toute la largeur. — Takes the full width.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
    pub fn tip(mut self, value: impl Into<SharedString>) -> Self {
        self.tip = Some(value.into());
        self
    }
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Box::new(click));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = p();
        let on = matches!(self.kind, Kind::Toggle(true) | Kind::Choice(true));
        let mut role = match self.kind {
            Kind::Primary => theme::button_primary(),
            Kind::Language => theme::button_language(),
            Kind::Link => theme::link(),
            _ => theme::button(),
        };
        if on {
            role.color = p.primary_text;
        }
        if self.disabled {
            role.color = p.dim;
        }
        let base = row(4.).id(self.id).flex_none().rounded(px(8.)).tab_index(0).cursor_default();
        let frame = match self.kind {
            Kind::Plain | Kind::Toggle(_) => base.px(px(14.)).py(px(9.)),
            Kind::Choice(_) => base.px(px(14.)).py(px(9.)).min_w(px(126.)).justify_center(),
            Kind::Primary => base.px(px(16.)).py(px(10.)).justify_center(),
            Kind::Icon => base.size(px(42.)).justify_center(),
            Kind::Language => base.px(px(10.)).h(px(42.)).justify_center(),
            Kind::Link => base.py(px(2.)).gap(px(4.)),
        };
        let frame = match self.kind {
            Kind::Link => frame.cursor_pointer().focus_visible(move |s| s.text_color(color(p.silk))),
            Kind::Primary if self.disabled => frame.bg(color(p.panel2)),
            Kind::Primary => frame
                .bg(color(p.bright))
                .hover(move |s| s.bg(color(p.primary_hover)))
                .focus_visible(move |s| s.border_2().border_color(color(p.silk)).px(px(14.)).py(px(8.))),
            _ if self.disabled => frame.border_1().border_color(color(p.border)),
            _ => frame
                .border_1()
                .border_color(color(if on { p.bright } else { p.border2 }))
                .when(on, |d| d.bg(color(p.bright)))
                .hover(move |s| s.border_color(color(p.bright)))
                .active(move |s| if on { s } else { s.bg(color(p.panel2)) })
                .focus_visible(move |s| s.border_color(color(p.link))),
        };
        let picture = self.icon.map(|(name, tint, side)| icon(name, if self.disabled { p.dim } else { tint.unwrap_or(role.color) }, side));
        let caption = (!self.label.is_empty()).then(|| {
            if role.tracking > 0. {
                tracked(self.label.clone(), role).into_any_element()
            } else {
                text(self.label.clone(), role).whitespace_nowrap().into_any_element()
            }
        });
        let frame = if self.trailing { frame.children(caption).children(picture) } else { frame.children(picture).children(caption) };
        let click = self.click.filter(|_| !self.disabled);
        frame.when(self.fill, |d| d.w_full()).when_some(self.tip, |d, t| d.tooltip(tip(t))).when_some(click, |d, click| d.on_click(click))
    }
}

// ---------------------------------------------------------------------- tableau / table

/// Références, numéros et adresses en police mono ; phrases en police de texte.
/// References, numbers and addresses in the monospace font; sentences in the text font.
fn looks_technical(value: &str) -> bool {
    let (total, letters) = (value.chars().count(), value.chars().filter(|c| c.is_alphabetic()).count());
    total > 0 && ((letters as f32) < total as f32 * 0.6 || (!value.contains(' ') && value.chars().any(|c| c.is_ascii_digit())))
}

/// Lignes choisies dans un tableau. — Rows chosen in a table.
#[derive(Default, Clone)]
pub struct Selection {
    pub table: SharedString,
    pub rows: BTreeSet<usize>,
    anchor: usize,
    /// texte des lignes, pour Ctrl+C — text of the rows, for Ctrl+C
    lines: Arc<Vec<String>>,
}

impl Selection {
    fn click(&mut self, table: &SharedString, at: usize, modifiers: Modifiers, lines: &Arc<Vec<String>>) {
        if self.table != *table {
            *self = Selection { table: table.clone(), ..Default::default() };
        }
        self.lines = lines.clone();
        if modifiers.shift {
            self.rows = (self.anchor.min(at)..=self.anchor.max(at)).collect();
            return;
        }
        if modifiers.control {
            if !self.rows.remove(&at) {
                self.rows.insert(at);
            }
        } else {
            self.rows = BTreeSet::from([at]);
        }
        self.anchor = at;
    }

    pub fn copied_text(&self) -> Option<(String, usize)> {
        let lines: Vec<&str> = self.rows.iter().filter_map(|r| self.lines.get(*r)).map(String::as_str).collect();
        (!lines.is_empty()).then(|| (lines.join("\n"), lines.len()))
    }
}

/// Tableau en lecture seule : clic pour choisir, Ctrl+C, double-clic ou clic droit pour copier.
/// Read-only table: click to select, Ctrl+C, double-click or right-click to copy.
pub fn table(
    main: &Entity<MainWindow>,
    selection: &Selection,
    id: impl Into<SharedString>,
    headers: Option<Vec<String>>,
    rows: Vec<Vec<String>>,
) -> Div {
    let id: SharedString = id.into();
    let p = p();
    let columns = rows.first().map(Vec::len).unwrap_or(0);
    let cell = move |index: usize| {
        let cell = div().min_w_0().px(px(15.)).py(px(8.));
        if columns == 2 && index == 0 {
            cell.w(px(260.)).flex_none()
        } else {
            cell.flex_1().flex_basis(px(0.))
        }
    };
    let lines: Arc<Vec<String>> = Arc::new(rows.iter().map(|r| r.join("\t")).collect());
    let mut frame = column(0.);
    if let Some(headers) = headers {
        let role = Role { weight: 600, ..theme::field().color(p.dim) };
        let cells = headers.into_iter().enumerate().map(|(i, h)| cell(i).overflow_hidden().child(tracked(h.to_uppercase(), role)));
        frame = frame.child(div().flex().w_full().pb(px(1.)).border_b_1().border_color(color(p.border2)).children(cells));
    }
    for (at, values) in rows.into_iter().enumerate() {
        let chosen = selection.table == id && selection.rows.contains(&at);
        let last: SharedString = values.last().cloned().unwrap_or_default().into();
        let cells = values.into_iter().enumerate().map(|(i, value)| {
            let role = if i == 0 {
                theme::dim()
            } else if looks_technical(&value) {
                theme::mono_strong()
            } else {
                theme::dim().color(p.silk)
            };
            cell(i).flex().items_center().child(text(value, role).min_w_0().w_full())
        });
        let (left, right) = ((main.clone(), id.clone(), lines.clone(), last.clone()), (main.clone(), id.clone(), lines.clone(), last));
        frame = frame.child(
            div()
                .id(ElementId::NamedInteger(id.clone(), at as u64))
                .flex()
                .w_full()
                .min_h(px(38.))
                .border_b_1()
                .border_color(color(p.border))
                .when(chosen, |d| d.bg(color(p.badge)))
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    let (main, id, lines, last) = &left;
                    main.update(cx, |main, cx| {
                        if event.click_count == 2 {
                            main.copy(last.to_string(), tr!("Valeur copiée"), cx);
                        }
                        main.selection.click(id, at, event.modifiers, lines);
                        cx.notify();
                    });
                })
                .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    let (main, id, lines, last) = &right;
                    let window_id = window.window_handle().window_id();
                    main.update(cx, |main, cx| {
                        if !(main.selection.table == *id && main.selection.rows.contains(&at)) {
                            main.selection.click(id, at, Modifiers::none(), lines);
                        }
                        let (all, count) = main.selection.copied_text().unwrap_or_default();
                        let items = vec![
                            (tr!("Copier la valeur"), last.to_string(), tr!("Valeur copiée")),
                            (tr!("Copier la ligne"), all, tr!("{0} ligne(s) copiée(s)", count)),
                        ];
                        main.open_menu(window_id, event.position, items, cx);
                    });
                })
                .children(cells),
        );
    }
    frame
}
