//! Thème BAUSTECH PC : palettes sombre et claire, polices embarquées, rôles de texte.
//!
//! BAUSTECH PC theme: dark and light palettes, embedded fonts, text roles.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};

use atlas_core::findings::Level;
use gpui::{px, rgba, App, Hsla, Pixels};

pub const DISPLAY: &str = "Space Grotesk";
pub const BODY: &str = "Inter";
pub const MONO: &str = "IBM Plex Mono";

/// Couleurs en 0xRRGGBBAA. — Colors as 0xRRGGBBAA.
pub struct Palette {
    pub dark: bool,
    pub board: u32,
    pub board2: u32,
    pub panel: u32,
    pub panel2: u32,
    pub silk: u32,
    pub dim: u32,
    pub copper: u32,
    pub bright: u32,
    pub solder: u32,
    pub led: u32,
    pub link: u32,
    pub eyebrow: u32,
    pub border: u32,
    pub border2: u32,
    pub dot: u32,
    pub primary_text: u32,
    pub badge: u32,
    pub rail: u32,
    pub via_off: u32,
    /// « à surveiller » en petit texte (contraste suffisant sur fond clair) — "to watch" in small text
    pub warn_text: u32,
    /// bouton principal survolé — hovered main button
    pub primary_hover: u32,
}

const DARK: Palette = Palette {
    dark: true,
    board: 0x0c1512ff,
    board2: 0x101c17ff,
    panel: 0x142520ff,
    panel2: 0x1a2f28ff,
    silk: 0xeef4f0ff,
    dim: 0xa9bdb4ff,
    copper: 0xc98a4bff,
    bright: 0xe8a33dff,
    solder: 0x52d6c2ff,
    led: 0xff4a3dff,
    link: 0x52d6c2ff,
    eyebrow: 0xe8a33dff,
    border: 0xe9a43d2e,
    border2: 0xe9a43d4d,
    dot: 0xeef4f00d,
    primary_text: 0x16110aff,
    badge: 0xe8a33d24,
    rail: 0xe9a43d38,
    via_off: 0xe9a43d59,
    warn_text: 0xe8a33dff,
    primary_hover: 0xf0b152ff,
};
const LIGHT: Palette = Palette {
    dark: false,
    board: 0xf7f6f3ff,
    board2: 0xffffffff,
    panel: 0xffffffff,
    panel2: 0xfbfaf8ff,
    silk: 0x17140fff,
    dim: 0x6b6459ff,
    copper: 0xa3480fff,
    bright: 0xff5500ff,
    solder: 0x0f7a6cff,
    led: 0xc1272dff,
    link: 0xb8460eff,
    eyebrow: 0xb8460eff,
    border: 0x17140f24,
    border2: 0x17140f38,
    dot: 0x17140f0f,
    primary_text: 0x17140fff,
    badge: 0xff55001a,
    rail: 0x17140f1f,
    via_off: 0x17140f40,
    warn_text: 0xb8460eff,
    primary_hover: 0xa3480fff,
};

static IS_LIGHT: AtomicBool = AtomicBool::new(false);

pub fn p() -> &'static Palette {
    if IS_LIGHT.load(Ordering::Relaxed) {
        &LIGHT
    } else {
        &DARK
    }
}

pub fn color(value: u32) -> Hsla {
    rgba(value).into()
}

pub fn name() -> &'static str {
    if p().dark {
        "dark"
    } else {
        "light"
    }
}

/// Change le thème, y compris les champs de saisie fournis par gpui-component.
/// Changes the theme, including the input fields provided by gpui-component.
pub fn set(name: &str, cx: &mut App) {
    IS_LIGHT.store(name == "light", Ordering::Relaxed);
    use gpui_component::{Theme, ThemeMode};
    Theme::change(if p().dark { ThemeMode::Dark } else { ThemeMode::Light }, None, cx);
    let p = p();
    Theme::update(cx, |theme| {
        theme.font_family = BODY.into();
        theme.mono_font_family = MONO.into();
        theme.font_size = px(14.);
        let c = &mut theme.colors;
        c.background = color(p.board);
        c.foreground = color(p.silk);
        c.muted_foreground = color(p.dim);
        c.muted = color(p.panel2);
        c.border = color(p.border2);
        c.input = color(p.border2);
        c.ring = color(p.link);
        c.caret = color(p.silk);
        c.selection = color(p.solder).opacity(0.4);
        c.link = color(p.link);
        c.primary = color(p.bright);
        c.primary_foreground = color(p.primary_text);
        c.popover = color(p.panel2);
        c.popover_foreground = color(p.silk);
        c.accent = color(p.badge);
        c.accent_foreground = color(p.silk);
        c.scrollbar = gpui::transparent_black();
        c.scrollbar_thumb = color(p.border2);
        c.scrollbar_thumb_hover = color(p.copper);
    });
}

pub fn level_color(level: Option<Level>) -> u32 {
    let p = p();
    match level {
        Some(Level::Fix) => p.led,
        Some(Level::Watch) => p.bright,
        Some(Level::Info) => p.silk,
        Some(Level::Ok) => p.solder,
        None => p.dim,
    }
}

/// Couleur d'un niveau pour du petit texte. — Color of a level for small text.
pub fn text_color(level: Option<Level>) -> u32 {
    if level == Some(Level::Watch) {
        p().warn_text
    } else {
        level_color(level)
    }
}

pub fn load_fonts(cx: &App) {
    macro_rules! fonts {
        ($($file:literal),+) => { vec![$(Cow::Borrowed(include_bytes!(concat!("../../core/assets/fonts/", $file, ".ttf")).as_slice())),+] };
    }
    let fonts: Vec<Cow<'static, [u8]>> = fonts!(
        "Inter-Regular",
        "Inter-Medium",
        "Inter-SemiBold",
        "SpaceGrotesk-Medium",
        "SpaceGrotesk-SemiBold",
        "SpaceGrotesk-Bold",
        "IBMPlexMono-Regular",
        "IBMPlexMono-Medium",
        "IBMPlexMono-SemiBold"
    );
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        atlas_core::settings::warn(&format!("Polices : {error}"));
    }
}

/// Style d'un texte : police, taille, graisse, interlettrage, couleur. — Text style: font, size, weight, tracking, color.
#[derive(Clone, Copy)]
pub struct Role {
    pub family: &'static str,
    pub size: f32,
    pub weight: u16,
    pub tracking: f32,
    pub color: u32,
}

impl Role {
    pub fn color(mut self, color: u32) -> Self {
        self.color = color;
        self
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// Hauteur naturelle de la police, comme Qt. — Natural height of the font, like Qt.
    pub fn line_height(&self) -> Pixels {
        let (ascent, descent) = match self.family {
            DISPLAY => (0.984, 0.292),
            MONO => return px((self.size * 1.3).round() + 1.),
            _ => (0.96875, 0.2412),
        };
        px((self.size * ascent).round() + (self.size * descent).round())
    }
}

macro_rules! roles {
    ($($name:ident: $family:ident $size:literal $weight:literal $tracking:literal $color:ident;)+) => {
        $(pub fn $name() -> Role {
            Role { family: $family, size: $size, weight: $weight, tracking: $tracking, color: p().$color }
        })+
    };
}
roles! {
    brand: DISPLAY 22.0 700 0.5 silk;
    brand_sub: MONO 10.0 400 1.0 solder;
    eyebrow: MONO 11.0 500 1.2 eyebrow;
    eyebrow_dim: MONO 11.0 500 1.2 dim;
    h1: DISPLAY 34.0 600 0.0 silk;
    h2: DISPLAY 22.0 600 0.0 silk;
    h3: DISPLAY 18.0 600 0.0 silk;
    sub: BODY 15.0 400 0.0 dim;
    body: BODY 14.0 400 0.0 silk;
    dim: BODY 13.0 400 0.0 dim;
    small: BODY 12.0 400 0.0 dim;
    mono: MONO 12.0 400 0.0 dim;
    mono_strong: MONO 12.0 400 0.0 silk;
    big: DISPLAY 30.0 700 0.0 bright;
    bigger: DISPLAY 40.0 700 0.0 bright;
    stat: DISPLAY 26.0 700 0.0 silk;
    note: BODY 13.0 400 0.0 warn_text;
    status: MONO 11.0 400 0.5 solder;
    badge: MONO 11.0 600 0.0 warn_text;
    tag: MONO 11.0 600 1.5 warn_text;
    designator: MONO 11.0 500 1.0 copper;
    level: MONO 11.0 600 1.2 silk;
    counter: DISPLAY 40.0 700 0.0 dim;
    field: MONO 11.0 500 1.5 link;
    link: MONO 12.0 500 1.0 link;
    nav: BODY 14.0 500 0.0 dim;
    nav_active: BODY 14.0 600 0.0 silk;
    button: BODY 13.0 500 0.0 silk;
    button_primary: DISPLAY 14.0 600 0.0 primary_text;
    button_language: MONO 12.0 600 1.0 silk;
}
