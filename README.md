# Atlas PC Monitor

**[English](#english)** · **[Français](#français)**

Website / Site web : **https://bulls64.github.io/atlas-pc-monitor/** · Documentation (FR) : https://bulls64.github.io/atlas-pc-monitor/documentation.html

## English

A hardware inventory and diagnostic tool for Windows PCs, in the spirit of Speccy.
Atlas PC Monitor reads the machine's configuration, turns it into **findings** (what needs fixing,
what to keep an eye on, what is fine) and prepares a printable **intervention sheet**.

The interface is available in English and French: the **EN/FR** button in the header switches
language on the fly. Its visual identity comes from the BAUSTECH PC website: the application is drawn
like a circuit board.

![Atlas PC Monitor overview in the dark theme: motherboard map, findings and memory in use](docs/captures/en/vue-ensemble.png)

> All screenshots use the sample inventory from the tests, not a real machine.
> To regenerate them: `tools/captures.sh en` (French: `tools/captures.sh`).

### What Atlas PC Monitor does

- **Full inventory** in a single PowerShell/CIM query: machine model, BIOS/UEFI, processor,
  memory (type, form factor, speeds), graphics cards and monitors, disks (actual SSD/HDD, NVMe/SATA, health,
  wear), volumes and BitLocker, network, audio, battery, TPM, Secure Boot, Windows activation.
- **Automatic findings**, each with a piece of advice: single-channel memory or memory below its rated
  speed, mismatched modules, failing or worn disk, full volume, worn battery, Windows 10 end of support and
  Windows 11 eligibility, generic or outdated graphics driver, devices in error…
- **A4 intervention sheet**, printable or saved as PDF.
- **Memory upgrade advisor**: which modules to buy, and how to reach the next capacity.
- **Sharing mode**: hides the machine's identifiers before a screenshot or an export.
- **Comparison** with an older report: what changed on the machine.
- **JSON, PDF, HTML and text exports**, and a **command line** to do everything without the interface.
- **Terminal version** (`AtlasPCMonitor-CLI.exe`): summary, findings and every page in color in PowerShell or
  the Command Prompt, without the graphical interface.
- **Report viewer**, on Windows as well as on Linux (AppImage): open a JSON report made on another PC,
  with its findings, intervention sheet and comparison.
- **English and French**: interface, findings, reports and intervention sheet, switched with the **EN/FR**
  button or `--lang`.

### Screenshots

#### Findings: the test bench

Each item is rated *to fix*, *to watch*, *to note* or *OK*, with an
explanation, a piece of advice and a link to the relevant page. Thresholds are set at the top of
[`crates/core/src/findings.rs`](crates/core/src/findings.rs).

![Findings page: counters by level, findings with status LEDs and advice, intervention sheet panel](docs/captures/en/constats.png)

#### Memory and upgrade advisor

The memory modules are drawn, a mismatched module is flagged, and the advisor shows the possible upgrades
based on the motherboard's slots, memory type, form factor and maximum capacity. Shown here in the light theme.

![Memory page in the light theme: drawn modules, upgrade advisor and module comparison](docs/captures/en/memoire-clair.png)

#### Intervention sheet

The technician fills in the customer, the request, the work done and the recommendations; one link imports
the advice from the findings. Fields left empty are printed as blank lines to fill in by hand.

| Entry in the application | Printed sheet (A4) |
| :---: | :---: |
| ![Intervention sheet form](docs/captures/en/fiche.png) | ![Completed A4 intervention sheet, with the diagnosed machine and its findings](docs/captures/en/fiche-a4.png) |

#### Sharing mode

One click hides the computer name, the domain, serial numbers, the end of MAC and IPv4 addresses and
IPv6 addresses, on screen as well as in copies, exports and the intervention sheet.

![Motherboard page in sharing mode: serial numbers replaced with “[hidden]”](docs/captures/en/mode-partage.png)

#### Detail pages and light theme

Every value can be selected and copied (Ctrl+C, double-click or right-click). Search (Ctrl+F)
goes through every page and ignores accents.

| Storage, dark theme | Overview, light theme |
| :---: | :---: |
| ![Storage page: one table per disk with type, interface, health and wear](docs/captures/en/stockage.png) | ![Overview in the light theme](docs/captures/en/vue-ensemble-clair.png) |

### Installation and launch

Download `AtlasPCMonitor.exe` from the
[Releases](https://github.com/Bulls64/atlas-pc-monitor/releases) page and run it (Windows 10 or 11): there is
nothing to install. `AtlasPCMonitor-windows.zip` holds the application, the terminal version and the licenses.
Changes from one version to the next are listed in [CHANGELOG.md](CHANGELOG.md).

The executables are not code-signed: on first launch, Windows SmartScreen may show
“Windows protected your PC”. Click **More info**, then **Run anyway**. To make sure the file is the one
published here, compare its fingerprint (`Get-FileHash AtlasPCMonitor.exe` in PowerShell) with
`SHA256SUMS.txt`, attached to each release.

Some sources (TPM, BitLocker, Secure Boot, disk reliability counters, temperatures) require an
administrator session: the “Restart as administrator” button appears
when it helps, and each page explains why a piece of information is missing.

Shortcuts: **F5** to refresh, **Ctrl+F** to search, **Esc** to leave the search.
The **⚙ Settings** button in the header gathers the language, the theme and the updates. The language,
theme (dark or light), sharing mode, technician name and update option are saved in
`%APPDATA%\AtlasPC\config.json`. On first launch, the language follows the Windows display language
(French if Windows is in French, English otherwise).

### Updates

In **⚙ Settings**, *Check for updates* looks up the latest release on GitHub. *Install and restart*
downloads the file that matches your installation, checks its SHA-256 fingerprint against `SHA256SUMS.txt`,
replaces the application and restarts it:

- `AtlasPCMonitor.exe`: replaced in place (the old one is kept as `.old` until the next launch); this also
  works from the Python versions, 1.1.0 to 1.3.0;
- AppImage: replaced by the new AppImage;
- `.deb` or `.rpm` package, or run from source: nothing is replaced, the settings point to the new version.

At the first launch after an update, a *What's new in vX* window lists the changes of the version
(from [CHANGELOG.md](CHANGELOG.md)); it can be reopened from the settings.

In a folder you cannot write to (Program Files), restart as administrator before installing. Checking at
startup is an option, off by default.

### Privacy

Atlas PC Monitor has no telemetry and sends no inventory data over the network. It only goes online to
check for updates, when you ask for it or at startup if you turned that option on: it then queries
`api.github.com` and downloads the new version from GitHub. The inventory is read on the computer itself (PowerShell/CIM) and only leaves it if you
export, copy or print it.

- Saved on the computer: only the preferences above, in `%APPDATA%\AtlasPC\config.json`.
- The intervention sheet is written to the temporary folder (`%TEMP%\AtlasPCMonitor`) to open it in the browser.
- `--debug` writes a log with the raw, **unmasked** inventory to the temporary folder (`atlas-debug.log`).
- Reports contain identifiers (computer name, serial numbers, MAC and IP addresses): switch on
  **sharing mode** before sending one to someone else.

### Command line

These commands do not open the interface. Option names are in French; `--lang en` gives
the help, messages and reports in English.

```
AtlasPCMonitor.exe --json                    JSON inventory on standard output
AtlasPCMonitor.exe --text                    text report
AtlasPCMonitor.exe -o report.html            report to a file (.json, .pdf, .html or .txt)
AtlasPCMonitor.exe --pdf -o report.pdf       A4 PDF report
AtlasPCMonitor.exe --fiche -o sheet.html --client "Jane Smith" --technicien Chris
                                             intervention sheet
AtlasPCMonitor.exe --json --anonyme          inventory without identifiers
AtlasPCMonitor.exe report.json               opens a JSON report in the interface
AtlasPCMonitor.exe --fiche report.json -o sheet.html
                                             sheet for an existing report, without scanning this PC
AtlasPCMonitor.exe --lang en --text          report in English (--lang fr: in French)
AtlasPCMonitor.exe --debug                   detailed log in the temporary folder
AtlasPCMonitor.exe --help
```

The `--debug` log contains the raw inventory, **not masked**.

### Terminal version

`AtlasPCMonitor-CLI.exe` shows the same diagnosis in a terminal (PowerShell, Command Prompt, Windows
Terminal), in color, without the graphical interface. On Linux, it is included in the AppImage and the
packages: `atlas-pc-monitor --cli -r report.json`.

```
AtlasPCMonitor-CLI.exe                       summary: computer, findings, components
AtlasPCMonitor-CLI.exe findings              every finding, with its advice
AtlasPCMonitor-CLI.exe show memory           one detail page (show all: every page)
AtlasPCMonitor-CLI.exe pages                 list of the pages: system, processor, memory, storage…
AtlasPCMonitor-CLI.exe search ddr4           search across every page
AtlasPCMonitor-CLI.exe compare old.json      what changed since an earlier report
AtlasPCMonitor-CLI.exe export report.html    report as HTML, PDF, JSON or text
AtlasPCMonitor-CLI.exe sheet sheet.html --client "Jane Smith"
                                             intervention sheet
AtlasPCMonitor-CLI.exe -r report.json        works on a report instead of scanning this computer
AtlasPCMonitor-CLI.exe findings --fail-on watch
                                             exit code 3 if something is to watch or to fix (scripts)
```

Commands also take their French name (`constats`, `page`, `chercher`, `comparer`, `fiche`), and pages
their name in either language (`memoire` or `memory`, or the beginning: `mem`). `--partage` hides the
identifiers, `--lang en` switches to English, and `--no-color` (or the `NO_COLOR` variable) removes the
colors; they are also left out when the output goes to a file.

### Building from source

Install [Rust](https://rustup.rs/) and the Visual Studio *Build Tools* (“Desktop development with C++”, with the
Windows SDK), then:

```
cargo build --release -p atlas-gui -p atlas-cli       → target\release\AtlasPCMonitor.exe and AtlasPCMonitor-CLI.exe
```

The executables need nothing else on the computer. Pushing a `v*` tag makes the CI publish them, along with
the Linux packages, as a GitHub release.

To build the Windows executables from Linux, use `mingw-w64` and the shaders already compiled in `shaders/`:

```
rustup target add x86_64-pc-windows-gnu
GPUI_SHADERS_DIR=$PWD/shaders cargo build --release --target x86_64-pc-windows-gnu -p atlas-gui -p atlas-cli
```

### Linux: AppImage, .deb and .rpm packages

The inventory is done on Windows. On Linux, Atlas PC Monitor is a **viewer**: it opens JSON reports made on
Windows PCs (“Export report” button, or `AtlasPCMonitor.exe --json -o report.json`) and derives
findings, the intervention sheet, exports and comparison from them.

```
chmod +x AtlasPCMonitor-1.4.0-x86_64.AppImage
./AtlasPCMonitor-1.4.0-x86_64.AppImage                    interface
./AtlasPCMonitor-1.4.0-x86_64.AppImage report.json        opens a report directly
./AtlasPCMonitor-1.4.0-x86_64.AppImage --fiche report.json -o sheet.html
```

A report can also be opened by dragging it onto the window, or with Ctrl+O. If the AppImage does not
start because FUSE is missing, install `libfuse2` (or run it with `--appimage-extract-and-run`).

The same viewer also comes as a package, which adds the `atlas-pc-monitor` command and a menu entry
(installed in `/opt/atlas-pc-monitor`):

```
sudo apt install ./atlas-pc-monitor_1.4.0-1_amd64.deb                 Debian 12+, Ubuntu 22.04+, Linux Mint 21+
sudo dnf install ./atlas-pc-monitor-1.4.0-1.x86_64.rpm                Fedora
sudo zypper install --allow-unsigned-rpm ./atlas-pc-monitor-1.4.0-1.x86_64.rpm     openSUSE
atlas-pc-monitor report.json
```

The packages are not signed. Installed this way, the application does not update itself: the settings
point to the new package, to install the same way.

The AppImage and the packages run on distributions with glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36…)
and need an OpenGL or Vulkan driver (in a virtual machine: `mesa-vulkan-drivers`, or `libvulkan_lvp` on openSUSE). The “Open” and “Save” windows use the desktop portal, or `zenity` as a
fallback. Under Wayland, the window goes through XWayland to keep its title bar (`ATLAS_WAYLAND=1` avoids it).
To build them yourself, on any distribution (required tools are listed at the top of each script):

```
tools/build_appimage.sh                            → dist/AtlasPCMonitor-<version>-x86_64.AppImage
tools/build_linux_packages.sh                      → dist/atlas-pc-monitor_<version>-1_amd64.deb and .x86_64.rpm
```

### Development

```
cargo test -p atlas-core -p atlas-cli         tests: every output compared with reference files, in both languages
cargo run -p atlas-gui                        interface; ATLAS_FAKE_SCAN=tests/exemple.json shows the sample inventory
cargo clippy --all-targets ; cargo fmt        linting and formatting
cargo run -p atlas-core --example check_scan -- scan.json
                                              checks a real Windows inventory
cargo run -p atlas-core --example notices     regenerates the third-party notices
tools/captures.sh [en]                        regenerates the screenshots in this README (Linux)
```

The GitHub CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) runs the tests on Linux and Windows, takes
a real inventory on Windows and checks it, opens the interface, installs this version over 1.3.0, then builds,
installs and tries the Linux packages on four distributions.
The manual checks to run on real PCs are listed (in French) in [`docs/ESSAIS-WINDOWS.md`](docs/ESSAIS-WINDOWS.md).

#### Code layout

| File | Role |
| --- | --- |
| `crates/core/` | engine without interface; `src/` holds the files below |
| `collect.rs`, `assets/inventory.ps1` | PowerShell script, call, inventory normalization |
| `findings.rs` | finding rules and their thresholds |
| `pages.rs` | page content, search, report comparison |
| `upgrade.rs` | memory upgrade advisor |
| `fiche.rs` | A4 intervention sheet |
| `privacy.rs` | sharing mode (identifier masking) |
| `export.rs`, `pdf.rs` | JSON, text, HTML and PDF exports |
| `formatting.rs` | value formatting (numbers, units and dates follow the language) |
| `i18n.rs`, `assets/locale_en.json` | language choice and English catalog |
| `settings.rs` | preferences, restart as administrator |
| `update.rs`, `changelog.rs` | updates from the GitHub releases, “What's new” notes |
| `crates/gui/` | GPUI interface: theme, board map, memory modules, screens, dialogs, window |
| `crates/cli/` | terminal version: commands, colors, layout |
| `vendor/` | GPUI 0.3.0 components, changed by a few lines to build with stable Rust |
| `shaders/` | compiled Direct3D shaders, for cross-building from Linux |
| `tests/` | sample inventory and Linux package check |
| `tools/` | AppImage, .deb and .rpm builds, screenshots |
| `packaging/linux/` | AppImage and package launchers, icon, `.desktop` shortcut |
| `site/` | promotional website, published on GitHub Pages by `.github/workflows/pages.yml` |

### License

Code under the [MIT](LICENSE) license. The bundled fonts (Space Grotesk, Inter, IBM Plex Mono) are under
the SIL Open Font License; their license texts are in [`crates/core/assets/fonts/`](crates/core/assets/fonts).

The executables also contain GPUI (Apache-2.0) and other Rust libraries: see
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) and the [`licenses/`](licenses) folder.

---

## Français

Inventaire matériel et diagnostic d'un PC Windows, dans l'esprit de Speccy.
Atlas PC Monitor lit la configuration du poste, la traduit en **constats** (ce qui est à corriger,
à surveiller ou en ordre) et prépare une **fiche d'intervention** prête à imprimer.

L'interface existe en français et en anglais : le bouton **FR/EN** de l'en-tête change de langue à la
volée. Elle reprend l'identité visuelle du site BAUSTECH PC : l'application est dessinée comme une
carte électronique.

![Vue d'ensemble d'Atlas PC Monitor en thème sombre : plan de carte mère, constats et mémoire utilisée](docs/captures/vue-ensemble.png)

> Toutes les captures sont faites avec l'inventaire d'exemple des tests, et non avec un vrai poste.
> Pour les régénérer : `tools/captures.sh` (en anglais : `tools/captures.sh en`).

### Ce que fait Atlas PC Monitor

- **Inventaire complet** en une seule requête PowerShell/CIM : modèle du poste, BIOS/UEFI, processeur,
  mémoire (type, format, vitesses), cartes graphiques et écrans, disques (SSD/HDD réel, NVMe/SATA, santé,
  usure), volumes et BitLocker, réseau, audio, batterie, TPM, démarrage sécurisé, activation de Windows.
- **Constats automatiques**, avec un conseil pour chacun : mémoire en mono-canal ou sous sa vitesse
  nominale, barrettes dépareillées, disque en alerte ou usé, volume plein, batterie usée, Windows 10 en fin
  de support et éligibilité à Windows 11, pilote graphique générique ou ancien, périphériques en erreur…
- **Fiche d'intervention A4**, imprimable ou enregistrable en PDF.
- **Conseiller d'évolution mémoire** : quelles barrettes acheter, et comment passer à la capacité supérieure.
- **Mode partage** : masque les identifiants du poste avant une capture ou un export.
- **Comparaison** avec un ancien rapport : ce qui a changé sur le poste.
- **Exports** JSON, PDF, HTML et texte, et une **ligne de commande** pour tout faire sans interface.
- **Version terminal** (`AtlasPCMonitor-CLI.exe`) : résumé, constats et toutes les pages en couleur dans
  PowerShell ou l'Invite de commandes, sans interface graphique.
- **Visionneuse de rapports**, sous Windows comme sous Linux (AppImage) : ouvrir un rapport JSON fait
  sur un autre PC, avec ses constats, sa fiche d'intervention et la comparaison.
- **Français et anglais** : interface, constats, rapports et fiche d'intervention, au choix avec le bouton
  **FR/EN** ou `--lang`.

### Aperçu

#### Constats : le banc de test

Chaque point est classé *à corriger*, *à surveiller*, *à noter* ou *OK*, avec son explication, un conseil
et un lien vers la page concernée. Les seuils se règlent en tête de [`crates/core/src/findings.rs`](crates/core/src/findings.rs).

![Page Constats : compteurs par niveau, constats avec LED et conseils, encart fiche d'intervention](docs/captures/constats.png)

#### Mémoire et conseiller d'évolution

Les barrettes sont dessinées, la barrette dépareillée est signalée, et le conseiller montre les évolutions
possibles d'après les emplacements, le type, le format et la capacité maximale de la carte mère.
Ici en thème clair.

![Page Mémoire en thème clair : barrettes dessinées, conseiller d'évolution et comparatif des barrettes](docs/captures/memoire-clair.png)

#### Fiche d'intervention

Le technicien saisit le client, la demande, les travaux et les recommandations ; un lien reprend les
conseils des constats. Laissés vides, les champs s'impriment comme des lignes à remplir à la main.

| Saisie dans l'application | Fiche imprimée (A4) |
| :---: | :---: |
| ![Formulaire de la fiche d'intervention](docs/captures/fiche.png) | ![Fiche d'intervention A4 remplie, avec le poste diagnostiqué et les constats](docs/captures/fiche-a4.png) |

#### Mode partage

Un clic masque le nom du poste, le domaine, les numéros de série, la fin des adresses MAC et IPv4 et les
adresses IPv6, à l'écran comme dans les copies, les exports et la fiche.

![Page Carte mère en mode partage : numéros de série remplacés par « masqué »](docs/captures/mode-partage.png)

#### Pages de détail et thème clair

Chaque valeur se sélectionne et se copie (Ctrl+C, double-clic ou clic droit). La recherche (Ctrl+F)
parcourt toutes les pages sans tenir compte des accents.

| Stockage, thème sombre | Vue d'ensemble, thème clair |
| :---: | :---: |
| ![Page Stockage : un tableau par disque avec type, interface, santé et usure](docs/captures/stockage.png) | ![Vue d'ensemble en thème clair](docs/captures/vue-ensemble-clair.png) |

### Installation et lancement

Télécharger `AtlasPCMonitor.exe` sur la page
[Releases](https://github.com/Bulls64/atlas-pc-monitor/releases) et le lancer (Windows 10 ou 11) : il n'y a
rien à installer. `AtlasPCMonitor-windows.zip` contient l'application, la version terminal et les licences.
Les changements d'une version à l'autre sont décrits dans [CHANGELOG.md](CHANGELOG.md).

Les exécutables ne sont pas signés : au premier lancement, Windows SmartScreen peut afficher
« Windows a protégé votre ordinateur ». Cliquer sur **Informations complémentaires**, puis sur
**Exécuter quand même**. Pour s'assurer que le fichier est bien celui publié ici, comparer son empreinte
(`Get-FileHash AtlasPCMonitor.exe` dans PowerShell) avec `SHA256SUMS.txt`, joint à chaque release.

Certaines sources (TPM, BitLocker, démarrage sécurisé, compteurs de fiabilité des disques, températures)
demandent une session administrateur : le bouton « Relancer en administrateur » apparaît quand c'est utile,
et chaque page indique pourquoi une information manque.

Raccourcis : **F5** pour actualiser, **Ctrl+F** pour rechercher, **Échap** pour sortir de la recherche.
Le bouton **⚙ Paramètres** de l'en-tête regroupe la langue, le thème et les mises à jour. La langue, le
thème (sombre ou clair), le mode partage, le nom du technicien et l'option de mise à jour sont mémorisés
dans `%APPDATA%\AtlasPC\config.json`. Au premier lancement, la langue suit celle de l'affichage de Windows
(français si Windows est en français, anglais sinon).

### Mises à jour

Dans **⚙ Paramètres**, *Rechercher une mise à jour* interroge la dernière release sur GitHub. *Installer
et redémarrer* télécharge le fichier qui correspond à votre installation, vérifie son empreinte SHA-256
avec `SHA256SUMS.txt`, remplace l'application et la relance :

- `AtlasPCMonitor.exe` : remplacé sur place (l'ancien reste en `.old` jusqu'au lancement suivant) ; cela marche
  aussi depuis les versions Python, de la 1.1.0 à la 1.3.0 ;
- AppImage : remplacée par la nouvelle AppImage ;
- paquet `.deb` ou `.rpm`, ou lancement depuis les sources : rien n'est remplacé, les paramètres renvoient vers
  la nouvelle version.

Au premier lancement après une mise à jour, une fenêtre *Nouveautés de la vX* liste les changements de
la version (tirés de [CHANGELOG.md](CHANGELOG.md)) ; elle se rouvre depuis les paramètres.

Dans un dossier où vous n'avez pas le droit d'écrire (Program Files), relancez en administrateur avant
d'installer. La recherche au démarrage est une option, désactivée par défaut.

### Confidentialité

Atlas PC Monitor ne contient aucune télémétrie et n'envoie aucune donnée de l'inventaire sur le réseau. Il
ne se connecte que pour chercher une mise à jour, quand vous le demandez ou au démarrage si vous avez coché
cette option : il interroge alors `api.github.com` et télécharge la nouvelle version depuis GitHub.
L'inventaire est lu sur le poste lui-même (PowerShell/CIM) et
ne le quitte que si vous l'exportez, le copiez ou l'imprimez.

- Enregistré sur le poste : seulement les préférences ci-dessus, dans `%APPDATA%\AtlasPC\config.json`.
- La fiche d'intervention est écrite dans le dossier temporaire (`%TEMP%\AtlasPCMonitor`) pour l'ouvrir dans le navigateur.
- `--debug` écrit dans le dossier temporaire un journal avec l'inventaire brut, **non masqué** (`atlas-debug.log`).
- Les rapports contiennent des identifiants (nom du poste, numéros de série, adresses MAC et IP) :
  activer le **mode partage** avant d'en envoyer un à quelqu'un d'autre.

### Ligne de commande

Ces commandes n'ouvrent pas l'interface.

```
AtlasPCMonitor.exe --json                    inventaire JSON sur la sortie standard
AtlasPCMonitor.exe --text                    rapport texte
AtlasPCMonitor.exe -o rapport.html           rapport dans un fichier (.json, .pdf, .html ou .txt)
AtlasPCMonitor.exe --pdf -o rapport.pdf      rapport PDF au format A4
AtlasPCMonitor.exe --fiche -o fiche.html --client "Mme Dupont" --technicien Chris
                                             fiche d'intervention
AtlasPCMonitor.exe --json --anonyme          inventaire sans identifiants
AtlasPCMonitor.exe rapport.json              ouvre un rapport JSON dans l'interface
AtlasPCMonitor.exe --fiche rapport.json -o fiche.html
                                             fiche d'un rapport déjà fait, sans analyser ce poste
AtlasPCMonitor.exe --lang en --text          rapport en anglais (--lang fr : en français)
AtlasPCMonitor.exe --debug                   journal détaillé dans le dossier temporaire
AtlasPCMonitor.exe --help
```

Le journal `--debug` contient l'inventaire brut, **non masqué**.

### Version terminal

`AtlasPCMonitor-CLI.exe` affiche le même diagnostic dans un terminal (PowerShell, Invite de commandes,
Windows Terminal), en couleur, sans interface graphique. Sous Linux, elle est incluse dans l'AppImage et les
paquets : `atlas-pc-monitor --cli -r rapport.json`.

```
AtlasPCMonitor-CLI.exe                       résumé : poste, constats, composants
AtlasPCMonitor-CLI.exe constats              tous les constats, avec leurs conseils
AtlasPCMonitor-CLI.exe page memoire          une page de détail (page all : toutes)
AtlasPCMonitor-CLI.exe pages                 liste des pages : systeme, processeur, memoire, stockage…
AtlasPCMonitor-CLI.exe chercher ddr4         recherche dans toutes les pages
AtlasPCMonitor-CLI.exe comparer ancien.json  ce qui a changé depuis un rapport antérieur
AtlasPCMonitor-CLI.exe export rapport.html   rapport en HTML, PDF, JSON ou texte
AtlasPCMonitor-CLI.exe fiche fiche.html --client "Mme Dupont"
                                             fiche d'intervention
AtlasPCMonitor-CLI.exe -r rapport.json       travaille sur un rapport au lieu d'analyser ce poste
AtlasPCMonitor-CLI.exe constats --fail-on watch
                                             code de sortie 3 s'il y a quelque chose à surveiller ou à corriger (scripts)
```

Les commandes ont aussi leur nom anglais (`findings`, `show`, `search`, `compare`, `sheet`), et les pages
se nomment dans l'une ou l'autre langue (`memoire` ou `memory`, ou leur début : `mem`). `--partage`
masque les identifiants, `--lang en` passe en anglais et `--no-color` (ou la variable `NO_COLOR`) retire
les couleurs ; elles disparaissent aussi quand la sortie part dans un fichier.

### Compiler depuis les sources

Installer [Rust](https://rustup.rs/) et les *Build Tools* de Visual Studio (« Développement Desktop en C++ », avec
le SDK Windows), puis :

```
cargo build --release -p atlas-gui -p atlas-cli       → target\release\AtlasPCMonitor.exe et AtlasPCMonitor-CLI.exe
```

Les exécutables n'ont besoin de rien d'autre sur le poste. Un tag `v*` poussé les fait publier par la CI, avec
les paquets Linux, dans une release GitHub.

Pour compiler les exécutables Windows depuis Linux, utiliser `mingw-w64` et les shaders déjà compilés de `shaders/` :

```
rustup target add x86_64-pc-windows-gnu
GPUI_SHADERS_DIR=$PWD/shaders cargo build --release --target x86_64-pc-windows-gnu -p atlas-gui -p atlas-cli
```

### Linux : AppImage, paquets .deb et .rpm

L'inventaire se fait sous Windows. Sous Linux, Atlas PC Monitor est une **visionneuse** : il ouvre les rapports
JSON faits sur des PC Windows (bouton « Exporter le rapport », ou `AtlasPCMonitor.exe --json -o rapport.json`)
et en tire constats, fiche d'intervention, exports et comparaison.

```
chmod +x AtlasPCMonitor-1.4.0-x86_64.AppImage
./AtlasPCMonitor-1.4.0-x86_64.AppImage                    interface
./AtlasPCMonitor-1.4.0-x86_64.AppImage rapport.json       ouvre directement un rapport
./AtlasPCMonitor-1.4.0-x86_64.AppImage --fiche rapport.json -o fiche.html
```

Un rapport s'ouvre aussi par glisser-déposer sur la fenêtre, ou avec Ctrl+O. Si l'AppImage ne démarre
pas faute de FUSE, installer `libfuse2` (ou lancer avec `--appimage-extract-and-run`).

La même visionneuse existe aussi en paquet, qui ajoute la commande `atlas-pc-monitor` et une entrée de
menu (installation dans `/opt/atlas-pc-monitor`) :

```
sudo apt install ./atlas-pc-monitor_1.4.0-1_amd64.deb                 Debian 12+, Ubuntu 22.04+, Linux Mint 21+
sudo dnf install ./atlas-pc-monitor-1.4.0-1.x86_64.rpm                Fedora
sudo zypper install --allow-unsigned-rpm ./atlas-pc-monitor-1.4.0-1.x86_64.rpm     openSUSE
atlas-pc-monitor rapport.json
```

Les paquets ne sont pas signés. Installée ainsi, l'application ne se met pas à jour elle-même : les
paramètres renvoient vers le nouveau paquet, à installer de la même façon.

L'AppImage et les paquets tournent sur les distributions dont la glibc vaut 2.35 ou plus (Ubuntu 22.04, Debian 12,
Fedora 36…) et demandent un pilote OpenGL ou Vulkan (dans une machine virtuelle :
`mesa-vulkan-drivers`, ou `libvulkan_lvp` sur openSUSE). Les fenêtres « Ouvrir » et « Enregistrer » passent par le
portail du bureau, ou par `zenity` à défaut. Sous Wayland, la fenêtre passe par XWayland pour garder sa barre de
titre (`ATLAS_WAYLAND=1` pour l'éviter). Pour les construire soi-même, sur n'importe quelle distribution (outils
nécessaires en tête de chaque script) :

```
tools/build_appimage.sh                            → dist/AtlasPCMonitor-<version>-x86_64.AppImage
tools/build_linux_packages.sh                      → dist/atlas-pc-monitor_<version>-1_amd64.deb et .x86_64.rpm
```

### Développement

```
cargo test -p atlas-core -p atlas-cli         tests : chaque sortie comparée à des fichiers de référence, dans les deux langues
cargo run -p atlas-gui                        interface ; ATLAS_FAKE_SCAN=tests/exemple.json affiche l'inventaire d'exemple
cargo clippy --all-targets ; cargo fmt        contrôle et mise en forme
cargo run -p atlas-core --example check_scan -- scan.json
                                              vérifie un inventaire Windows réel
cargo run -p atlas-core --example notices     régénère les mentions tierces
tools/captures.sh [en]                        régénère les captures de ce README (Linux)
```

La CI GitHub ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) lance les tests sous Linux et Windows, fait un
vrai inventaire sur Windows et le vérifie, ouvre l'interface, installe cette version par-dessus la 1.3.0, puis
construit, installe et essaie les paquets Linux sur quatre distributions.
Les essais à faire à la main sur de vrais PC sont listés dans [`docs/ESSAIS-WINDOWS.md`](docs/ESSAIS-WINDOWS.md).

#### Organisation du code

| Fichier | Rôle |
| --- | --- |
| `crates/core/` | moteur sans interface ; les fichiers ci-dessous sont dans `src/` |
| `collect.rs`, `assets/inventory.ps1` | script PowerShell, appel, normalisation de l'inventaire |
| `findings.rs` | règles des constats et leurs seuils |
| `pages.rs` | contenu des pages, recherche, comparaison de rapports |
| `upgrade.rs` | conseiller d'évolution mémoire |
| `fiche.rs` | fiche d'intervention A4 |
| `privacy.rs` | mode partage (masquage des identifiants) |
| `export.rs`, `pdf.rs` | exports JSON, texte, HTML et PDF |
| `formatting.rs` | mise en forme des valeurs (nombres, unités et dates suivent la langue) |
| `i18n.rs`, `assets/locale_en.json` | choix de la langue et catalogue anglais |
| `settings.rs` | préférences, relance en administrateur |
| `update.rs`, `changelog.rs` | mises à jour depuis les releases GitHub, « Nouveautés » d'une version |
| `crates/gui/` | interface GPUI : thème, plan de carte, barrettes, écrans, boîtes de dialogue, fenêtre |
| `crates/cli/` | version terminal : commandes, couleurs, mise en page |
| `vendor/` | composants de GPUI 0.3.0, modifiés de quelques lignes pour compiler avec Rust stable |
| `shaders/` | shaders Direct3D compilés, pour la compilation croisée depuis Linux |
| `tests/` | inventaire d'exemple et essai des paquets Linux |
| `tools/` | construction de l'AppImage et des paquets .deb et .rpm, captures |
| `packaging/linux/` | lanceurs de l'AppImage et des paquets, icône, raccourci `.desktop` |
| `site/` | site de présentation, publié sur GitHub Pages par `.github/workflows/pages.yml` |

### Licence

Code sous licence [MIT](LICENSE). Les polices embarquées (Space Grotesk, Inter, IBM Plex Mono) sont sous
licence SIL Open Font License ; leurs textes de licence sont dans [`crates/core/assets/fonts/`](crates/core/assets/fonts).

Les exécutables contiennent aussi GPUI (Apache-2.0) et d'autres bibliothèques Rust : voir
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) et le dossier [`licenses/`](licenses).
