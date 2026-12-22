//! Atlas PC Monitor — moteur : collecte, constats, pages, exports, fiche, mise à jour.
//! Aucune dépendance graphique : l'interface GPUI et la version terminal s'appuient dessus.
//!
//! Atlas PC Monitor — engine: collection, findings, pages, exports, sheet, update.
//! No graphical dependency: the GPUI interface and the terminal version both rely on it.

#[macro_use]
pub mod i18n;
pub mod args;
pub mod changelog;
pub mod collect;
pub mod export;
pub mod fiche;
pub mod findings;
pub mod formatting;
pub mod model;
pub mod pages;
pub mod pdf;
pub mod privacy;
pub mod settings;
pub mod update;
pub mod upgrade;
pub mod val;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
