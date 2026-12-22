//! Export du rapport en PDF (A4), mis en page ici même : polices embarquées, texte sélectionnable, aucun outil externe.
//!
//! Report export to PDF (A4), laid out right here: embedded fonts, selectable text, no external tool.

use std::path::Path;

use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::Fill;
use krilla::surface::Surface;
use krilla::text::{Font, TextDirection};
use krilla::Document;
use serde_json::Value;

use crate::export::{header, note};
use crate::findings::{analyze, summary_text, Level};
use crate::i18n::translate;
use crate::pages::build_all;

const PAGE_W: f32 = 595.28;
const PAGE_H: f32 = 841.89;
const MARGIN: f32 = 39.68; // 14 mm
const WIDTH: f32 = PAGE_W - 2.0 * MARGIN;
const LINE: f32 = 1.21; // interligne d'Inter — Inter's line height
const PAD: f32 = 3.0;

// Couleurs d'impression : texte foncé sur fond blanc, une teinte par niveau de constat.
// Print colors: dark text on white, one tint per finding level.
const INK: u32 = 0x172333;
const DIM: u32 = 0x5b6b7d;
const RULE: u32 = 0xd5dee8;
const ZEBRA: u32 = 0xf4f6f9;
const ACCENT: u32 = 0x13865f;

fn level_colors(level: Level) -> (u32, u32) {
    match level {
        Level::Fix => (0xb42318, 0xfbebeb),
        Level::Watch => (0x8a5a06, 0xfdf3e1),
        Level::Info => (0x2766b2, 0xe7f1fb),
        Level::Ok => (0x13865f, 0xe5f4e4),
    }
}

fn paint(color: u32) -> Option<Fill> {
    let c = rgb::Color::new((color >> 16) as u8, (color >> 8) as u8, color as u8);
    Some(Fill { paint: c.into(), ..Default::default() })
}

#[derive(Clone, Copy)]
enum Face {
    Regular,
    Bold,
}

/// Paragraphe prêt à poser : lignes déjà coupées à la largeur. — Paragraph ready to place: lines already wrapped to the width.
struct Block {
    lines: Vec<String>,
    face: Face,
    size: f32,
    color: u32,
}

impl Block {
    fn height(&self) -> f32 {
        self.lines.len() as f32 * self.size * LINE
    }
}

enum Draw {
    Rect(f32, f32, f32, f32, u32),
    Text(f32, f32, Face, f32, u32, String),
}

struct Layout<'a> {
    faces: [ttf_parser::Face<'a>; 2],
    pages: Vec<Vec<Draw>>,
    y: f32,
}

impl Layout<'_> {
    fn width(&self, text: &str, face: Face, size: f32) -> f32 {
        let font = &self.faces[face as usize];
        let units: u32 = text.chars().map(|c| font.glyph_index(c).and_then(|g| font.glyph_hor_advance(g)).unwrap_or(1300) as u32).sum();
        units as f32 * size / font.units_per_em() as f32
    }

    fn block(&self, text: &str, face: Face, size: f32, color: u32, room: f32) -> Block {
        let mut lines = vec![];
        for paragraph in text.lines() {
            let mut line = String::new();
            for word in paragraph.split(' ') {
                let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if self.width(&candidate, face, size) <= room {
                    line = candidate;
                    continue;
                }
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                // Un mot plus large que la colonne (identifiant, chemin) est coupé. — A word wider than the column is cut.
                for c in word.chars() {
                    if self.width(&format!("{line}{c}"), face, size) > room && !line.is_empty() {
                        lines.push(std::mem::take(&mut line));
                    }
                    line.push(c);
                }
            }
            lines.push(line);
        }
        Block { lines, face, size, color }
    }

    fn reserve(&mut self, height: f32) {
        if self.y + height > PAGE_H - MARGIN && self.y > MARGIN {
            self.pages.push(vec![]);
            self.y = MARGIN;
        }
    }

    fn put(&mut self, draw: Draw) {
        self.pages.last_mut().unwrap().push(draw);
    }

    fn place(&mut self, block: &Block, x: f32, mut top: f32) -> f32 {
        for line in &block.lines {
            let baseline = top + block.size * (LINE / 2.0 + 0.36);
            self.put(Draw::Text(x, baseline, block.face, block.size, block.color, line.clone()));
            top += block.size * LINE;
        }
        top
    }

    /// Paragraphe sur toute la largeur, ligne par ligne d'une page à l'autre. — Full-width paragraph, flowing across pages.
    fn paragraph(&mut self, text: &str, face: Face, size: f32, color: u32, before: f32, after: f32) {
        self.y += before;
        let block = self.block(text, face, size, color, WIDTH);
        for line in block.lines {
            self.reserve(size * LINE);
            let one = Block { lines: vec![line], face, size, color };
            self.y = self.place(&one, MARGIN, self.y);
        }
        self.y += after;
    }

    fn heading(&mut self, text: &str) {
        self.y += 13.5;
        self.reserve(70.0); // jamais seul en bas de page — never alone at the bottom of a page
        self.paragraph(text, Face::Bold, 14.0, ACCENT, 0.0, 3.0);
        self.put(Draw::Rect(MARGIN, self.y, WIDTH, 0.75, ACCENT));
        self.y += 6.0;
    }

    /// Ligne de tableau à deux cellules. — Table row with two cells.
    fn row(&mut self, left: Block, right: Vec<Block>, split: f32, fill: Option<u32>, ruled: bool) {
        let height = left.height().max(right.iter().map(Block::height).sum()) + 2.0 * PAD;
        self.reserve(height);
        let top = self.y;
        if let Some(color) = fill {
            self.put(Draw::Rect(MARGIN, top, WIDTH, height, color));
        }
        if ruled {
            for (x, y, w, h) in [
                (MARGIN, top, WIDTH, 0.5),
                (MARGIN, top + height, WIDTH, 0.5),
                (MARGIN, top, 0.5, height),
                (MARGIN + WIDTH - 0.5, top, 0.5, height),
                (MARGIN + split, top, 0.5, height),
            ] {
                self.put(Draw::Rect(x, y, w, h, RULE));
            }
        }
        self.place(&left, MARGIN + PAD, top + PAD);
        let mut y = top + PAD;
        for block in &right {
            y = self.place(block, MARGIN + split + PAD, y);
        }
        self.y = top + height;
    }
}

const REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

fn compose(data: &Value) -> Vec<Vec<Draw>> {
    let parse = |bytes| ttf_parser::Face::parse(bytes, 0).expect("police embarquée");
    let mut l = Layout { faces: [parse(REGULAR), parse(BOLD)], pages: vec![vec![]], y: MARGIN };
    let (title, subtitle) = header(data);
    l.paragraph(&title, Face::Bold, 20.0, INK, 0.0, 1.5);
    l.paragraph(&subtitle, Face::Regular, 9.0, DIM, 0.0, 9.0);
    if let Some(note) = note(data) {
        l.paragraph(&note, Face::Regular, 9.0, 0xb42318, 0.0, 6.0);
    }
    let found = analyze(data);
    if !found.is_empty() {
        l.heading(&tr!("Constats — {0}", summary_text(&found)));
        let split = WIDTH * 0.18;
        let room = WIDTH - split - 2.0 * PAD;
        for item in &found {
            let (ink, tint) = level_colors(item.level);
            let label = l.block(&item.label().to_uppercase(), Face::Bold, 8.0, ink, split - 2.0 * PAD);
            let mut right = vec![l.block(&item.title, Face::Bold, 9.0, INK, room), l.block(&item.detail, Face::Regular, 9.0, INK, room)];
            if !item.advice.is_empty() {
                right.push(l.block(&format!("→ {}", item.advice), Face::Regular, 9.0, DIM, room));
            }
            l.row(label, right, split, Some(tint), false);
            l.y += 2.25;
        }
    }
    for (page, sections) in build_all(data) {
        l.heading(&translate(page));
        for section in sections {
            l.y += 7.5;
            l.reserve(48.0);
            l.paragraph(&section.title, Face::Bold, 10.5, INK, 0.0, 3.0);
            let split = WIDTH * 0.36;
            for (i, row) in section.rows.iter().enumerate() {
                let left = l.block(&row.label, Face::Regular, 9.0, DIM, split - 2.0 * PAD);
                let right = l.block(&row.value, Face::Regular, 9.0, INK, WIDTH - split - 2.0 * PAD);
                l.row(left, vec![right], split, (i % 2 == 1).then_some(ZEBRA), true);
            }
            if !section.note.is_empty() || section.rows.is_empty() {
                let text = if section.note.is_empty() { tr!("Aucune information détectée.") } else { section.note.clone() };
                l.paragraph(&text, Face::Regular, 9.0, DIM, 5.0, 3.0);
            }
            if !section.tip.is_empty() {
                l.paragraph(&section.tip, Face::Regular, 8.5, DIM, 5.0, 3.0);
            }
        }
    }
    l.paragraph(&tr!("Généré par Atlas PC Monitor {0}", crate::VERSION), Face::Regular, 8.0, DIM, 12.0, 0.0);
    l.pages
}

fn draw(surface: &mut Surface, fonts: &[Font; 2], item: &Draw) {
    match item {
        Draw::Rect(x, y, w, h, color) => {
            let mut path = PathBuilder::new();
            path.push_rect(Rect::from_xywh(*x, *y, *w, *h).unwrap());
            surface.set_fill(paint(*color));
            surface.draw_path(&path.finish().unwrap());
        }
        Draw::Text(x, baseline, face, size, color, text) => {
            surface.set_fill(paint(*color));
            surface.draw_text(Point::from_xy(*x, *baseline), fonts[*face as usize].clone(), *size, text, false, TextDirection::LeftToRight);
        }
    }
}

pub fn render(data: &Value) -> std::io::Result<Vec<u8>> {
    let failed = |detail: String| std::io::Error::other(tr!("Le PDF n'a pas pu être écrit : {0}", detail));
    let font = |bytes: &'static [u8]| Font::new(bytes.to_vec().into(), 0).ok_or_else(|| failed("Inter".into()));
    let fonts = [font(REGULAR)?, font(BOLD)?];
    let mut document = Document::new();
    document.set_metadata(
        Metadata::new().title(header(data).0).creator(format!("Atlas PC Monitor {}", crate::VERSION)).language(crate::i18n::language().into()),
    );
    for items in compose(data) {
        let mut page = document.start_page_with(PageSettings::from_wh(PAGE_W, PAGE_H).unwrap());
        let mut surface = page.surface();
        items.iter().for_each(|item| draw(&mut surface, &fonts, item));
        surface.finish();
        page.finish();
    }
    document.finish().map_err(|e| failed(format!("{e:?}")))
}

/// Écrit le rapport en PDF A4. — Writes the report as an A4 PDF.
pub fn write(data: &Value, path: &Path) -> std::io::Result<()> {
    std::fs::write(path, render(data)?)
}
