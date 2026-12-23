//! Atlas PC Monitor : interface graphique par défaut, ou rapport sur la sortie standard avec les options de la ligne
//! de commande.
//!
//! Atlas PC Monitor: graphical interface by default, or a report on standard output with the command-line options
//! instead.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod board;
mod dialogs;
mod screens;
mod theme;
mod widgets;
mod window;

use std::path::PathBuf;

use atlas_core::args::{self, Outcome};
use atlas_core::{i18n, settings, update};

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match args::run(&argv) {
        Outcome::Exit(code) => std::process::exit(code),
        Outcome::Interface(report) => run(report),
    }
}

/// Ouvre la fenêtre : analyse de ce poste, ou le rapport JSON donné. — Opens the window: this computer, or the given JSON report.
fn run(report: Option<PathBuf>) {
    update::cleanup();
    gpui_platform::application().with_assets(widgets::Assets).run(move |cx| {
        // Avant tout le reste : un Linux minimal peut n'avoir aucune police. — First of all: a minimal Linux may have no font.
        theme::load_fonts(cx);
        gpui_component::init(cx);
        gpui_component::set_locale(i18n::language());
        theme::set(settings::load_config()["theme"].as_str().unwrap_or("dark"), cx);
        window::open_main(report, cx);
        cx.activate(true);
    });
}
