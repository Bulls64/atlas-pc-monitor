//! Régénère THIRD-PARTY-NOTICES.md et licenses/THIRD-PARTY-LICENSES.txt d'après les dépendances réelles :
//!     cargo run -p atlas-core --example notices
//!
//! Regenerates THIRD-PARTY-NOTICES.md and licenses/THIRD-PARTY-LICENSES.txt from the actual dependencies (command above).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

const TARGETS: [(&str, &str); 2] = [("x86_64-pc-windows-msvc", "Windows"), ("x86_64-unknown-linux-gnu", "Linux")];
const HEADER: &str = "# Third-party notices · Mentions tierces

Atlas PC Monitor itself is released under the MIT License (see `LICENSE`). The executables and the Linux packages also
contain the software below, each under its own license. The license texts shipped by these projects are in
`licenses/THIRD-PARTY-LICENSES.txt`.

Atlas PC Monitor est publié sous licence MIT (voir `LICENSE`). Les exécutables et les paquets Linux contiennent aussi les
logiciels ci-dessous, chacun sous sa propre licence. Les textes de licence fournis par ces projets sont dans
`licenses/THIRD-PARTY-LICENSES.txt`.

## Fonts, AppImage and modified code · Polices, AppImage et code modifié

| Component · Composant | License · Licence |
| --- | --- |
| [Inter](https://rsms.me/inter/), [IBM Plex Mono](https://github.com/IBM/plex), [Space Grotesk](https://github.com/floriankarsten/space-grotesk) | SIL Open Font License 1.1 (`crates/core/assets/fonts/OFL-*.txt`) |
| [AppImage type2 runtime](https://github.com/AppImage/type2-runtime) (AppImage) | MIT; statically includes · contient libfuse (LGPL-2.1) and · et squashfuse (BSD-2-Clause) |
| [libxkbcommon](https://xkbcommon.org/), [libxcb](https://xcb.freedesktop.org/) (AppImage, Ubuntu 22.04 packages · paquets d'Ubuntu 22.04) | MIT |

`vendor/` holds four GPUI 0.3.0 crates (Apache-2.0), changed by a few lines so that they build with stable Rust.
`shaders/` holds the shaders of `gpui_renderer_d3d11` 0.3.0 (Apache-2.0), compiled for cross-building from Linux.

`vendor/` contient quatre composants de GPUI 0.3.0 (Apache-2.0), modifiés de quelques lignes pour compiler avec Rust stable.
`shaders/` contient les shaders de `gpui_renderer_d3d11` 0.3.0 (Apache-2.0), compilés pour la compilation croisée depuis Linux.

## Rust libraries · Bibliothèques Rust

Source code of each library · Code source de chaque bibliothèque : `https://crates.io/crates/<name>`.

| Package · Paquet | Version | License · Licence | System · Système |
| --- | --- | --- | --- |
";

fn metadata(target: &str) -> Value {
    let output =
        Command::new("cargo").args(["metadata", "--locked", "--format-version", "1", "--filter-platform", target]).output().expect("cargo metadata");
    serde_json::from_slice(&output.stdout).expect("cargo metadata")
}

fn main() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let mut packages: BTreeMap<(String, String), (String, String, Vec<&str>)> = BTreeMap::new();
    for (target, system) in TARGETS {
        let data = metadata(target);
        let used: BTreeSet<&str> = data["resolve"]["nodes"].as_array().unwrap().iter().filter_map(|n| n["id"].as_str()).collect();
        let own: BTreeSet<&str> = data["workspace_members"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        for package in data["packages"].as_array().unwrap() {
            let id = package["id"].as_str().unwrap();
            if !used.contains(id) || own.contains(id) {
                continue;
            }
            let field = |key: &str| package[key].as_str().unwrap_or("?").to_string();
            packages.entry((field("name"), field("version"))).or_insert_with(|| (field("license"), field("manifest_path"), vec![])).2.push(system);
        }
    }
    let mut notices = HEADER.to_string();
    // Un même texte n'apparaît qu'une fois, avec la liste de ses paquets. — A given text appears once, with the list of its packages.
    let mut texts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for ((name, version), (license, manifest, systems)) in &packages {
        notices += &format!("| {name} | {version} | {license} | {} |\n", systems.join(", "));
        let mut files: Vec<_> =
            std::fs::read_dir(Path::new(manifest).parent().unwrap()).unwrap().flatten().map(|f| f.path()).filter(|p| p.is_file()).collect();
        files.sort();
        for file in files {
            let upper = file.file_name().unwrap().to_string_lossy().to_uppercase();
            if ["LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE"].iter().any(|start| upper.starts_with(start)) {
                if let Ok(text) = std::fs::read_to_string(&file) {
                    let text = text.replace("\r\n", "\n").lines().map(str::trim_end).collect::<Vec<_>>().join("\n");
                    texts.entry(text.trim_matches('\n').to_string()).or_default().push(format!("{name} {version}"));
                }
            }
        }
    }
    let mut all = String::from("License texts of the third-party libraries · Textes de licence des bibliothèques tierces\n");
    for (text, users) in &texts {
        let mut users = users.clone();
        users.dedup();
        all += &format!("\n{}\n{}\n\n{text}\n", "=".repeat(100), users.join(", "));
    }
    std::fs::create_dir_all(root.join("licenses")).unwrap();
    std::fs::write(root.join("THIRD-PARTY-NOTICES.md"), notices).unwrap();
    std::fs::write(root.join("licenses/THIRD-PARTY-LICENSES.txt"), all).unwrap();
    println!("{} paquets, {} textes", packages.len(), texts.len());
}
