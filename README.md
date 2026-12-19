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
> To regenerate them: `python tools/captures.py --lang en` (French: `python tools/captures.py`).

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
[`atlas/findings.py`](atlas/findings.py).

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

- **Without Python**: download `AtlasPCMonitor.exe` from the
  [Releases](https://github.com/Bulls64/atlas-pc-monitor/releases) page and run it (Windows 10 or 11).
  `AtlasPCMonitor-windows.zip` holds the same application as a folder: it starts faster and triggers
  fewer antivirus warnings. Changes from one version to the next are listed in [CHANGELOG.md](CHANGELOG.md).

  The executables are not code-signed: on first launch, Windows SmartScreen may show
  “Windows protected your PC”. Click **More info**, then **Run anyway**. To make sure the file is the one
  published here, compare its fingerprint (`Get-FileHash AtlasPCMonitor.exe` in PowerShell) with
  `SHA256SUMS.txt`, attached to each release.

With Python 3.9 or later:

- **Easiest**: double-click `lancer_atlas.bat`. On first launch, it installs PySide6
  (the graphical interface) for the current user.
- **By hand**:

  ```
  python -m pip install -r requirements.txt
  python atlas_pc.py
  ```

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

- single file `AtlasPCMonitor.exe`: replaced in place (the old one is kept as `.old` until the next launch);
- folder (`AtlasPCMonitor-windows.zip`): `_internal` and the exe are swapped once the application has closed;
  your own files in the folder are left alone;
- AppImage: replaced by the new AppImage;
- run from source (`python atlas_pc.py`): nothing is replaced, use `git pull` or download the new version.

At the first launch after an update, a *What's new in vX* window lists the changes of the version
(from [CHANGELOG.md](CHANGELOG.md)); it can be reopened from the settings.

In a folder you cannot write to (Program Files), restart as administrator before installing. Checking at
startup is an option, off by default. While the repository is private, GitHub only answers with a token:
set the `ATLAS_GITHUB_TOKEN` environment variable (a token with read access to the repository).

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

Commands without the interface do not need PySide6. Option names are in French; `--lang en` gives
the help, messages and reports in English.

```
python atlas_pc.py --json                    JSON inventory on standard output
python atlas_pc.py --text                    text report
python atlas_pc.py -o report.html            report to a file (.json, .pdf, .html or .txt)
python atlas_pc.py --pdf -o report.pdf       A4 PDF report
python atlas_pc.py --fiche -o sheet.html --client "Jane Smith" --technicien Chris
                                             intervention sheet
python atlas_pc.py --json --anonyme          inventory without identifiers
python atlas_pc.py report.json               opens a JSON report in the interface
python atlas_pc.py --fiche report.json -o sheet.html
                                             sheet for an existing report, without scanning this PC
python atlas_pc.py --lang en --text          report in English (--lang fr: in French)
python atlas_pc.py --debug                   detailed log in the temporary folder
python atlas_pc.py --help
```

The `--debug` log contains the raw inventory, **not masked**.

### Terminal version

`AtlasPCMonitor-CLI.exe` (or `python atlas_cli.py`) shows the same diagnosis in a terminal (PowerShell,
Command Prompt, Windows Terminal), in color, without the graphical interface. It is a console program,
about three times lighter than the application, as it does not need Qt.

```
AtlasPCMonitor-CLI.exe                       summary: computer, findings, components
AtlasPCMonitor-CLI.exe findings              every finding, with its advice
AtlasPCMonitor-CLI.exe show memory           one detail page (show all: every page)
AtlasPCMonitor-CLI.exe pages                 list of the pages: system, processor, memory, storage…
AtlasPCMonitor-CLI.exe search ddr4           search across every page
AtlasPCMonitor-CLI.exe compare old.json      what changed since an earlier report
AtlasPCMonitor-CLI.exe export report.html    report as HTML, JSON or text
AtlasPCMonitor-CLI.exe sheet sheet.html --client "Jane Smith"
                                             intervention sheet
AtlasPCMonitor-CLI.exe -r report.json        works on a report instead of scanning this computer
AtlasPCMonitor-CLI.exe findings --fail-on watch
                                             exit code 3 if something is to watch or to fix (scripts)
```

Commands also take their French name (`constats`, `page`, `chercher`, `comparer`, `fiche`), and pages
their name in either language (`memoire` or `memory`, or the beginning: `mem`). `--partage` hides the
identifiers, `--lang en` switches to English, and `--no-color` (or the `NO_COLOR` variable) removes the
colors; they are also left out when the output goes to a file. PDF export needs the application:
`AtlasPCMonitor.exe --pdf -o report.pdf`.

### Standalone executable

```
python -m pip install -r requirements-dev.txt pillow
set "QT_QPA_PLATFORM=offscreen" && python tools/make_icon.py build/atlas-pc-monitor.ico
pyinstaller atlas_pc.spec --noconfirm                           → dist/AtlasPCMonitor/ folder
set "ATLAS_ONEFILE=1" && pyinstaller atlas_pc.spec --noconfirm   → single file dist/AtlasPCMonitor.exe
pyinstaller atlas_cli.spec --noconfirm                          → terminal version dist/AtlasPCMonitor-CLI.exe
```

The folder (“onedir”) is distributed whole, zipped: it starts faster and antivirus software and
SmartScreen flag it less often. The single file is easier to carry around, but unpacks itself to the
temporary folder on every launch. Pushing a `v*` tag makes the CI publish both, along with the AppImage,
as a GitHub release.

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

The CI AppImage (“AppImage Linux” job) is built on Ubuntu 22.04: it runs on distributions with
glibc 2.35 or later. To build it yourself:

```
sudo apt install libxcb-cursor0 squashfs-tools
python -m pip install -r requirements-dev.txt
tools/build_appimage.sh                            → dist/AtlasPCMonitor-<version>-x86_64.AppImage
sudo apt install rpm
tools/build_linux_packages.sh                      → dist/atlas-pc-monitor_<version>-1_amd64.deb and .x86_64.rpm
```

The script assembles the AppImage without appimagetool: a squashfs image of the PyInstaller folder,
preceded by the official AppImage runtime, pinned to a dated release and checked against its SHA-256 hash.

### Development

```
python -m pip install -r requirements-dev.txt
pytest                          tests (the interface is tested headless)
ruff check . ; ruff format .    linting and formatting
python tools/captures.py [--lang en]
                                regenerates the screenshots in this README
python tools/check_scan.py scan.json
                                checks a real Windows inventory
```

The GitHub CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) runs the tests on Linux and
Windows, takes a real inventory on Windows and checks it, builds and runs the Windows executable, then
builds and tries the Linux AppImage.
The manual checks to run on real PCs are listed (in French) in [`docs/ESSAIS-WINDOWS.md`](docs/ESSAIS-WINDOWS.md).

#### Code layout

| File | Role |
| --- | --- |
| `atlas_pc.py` | launcher |
| `atlas_cli.py`, `atlas/cli.py` | terminal version: commands, colors, layout |
| `atlas/collect.py` | PowerShell script, call, inventory normalization |
| `atlas/findings.py` | finding rules and their thresholds |
| `atlas/pages.py` | page content, search, report comparison |
| `atlas/upgrade.py` | memory upgrade advisor |
| `atlas/fiche.py` | A4 intervention sheet |
| `atlas/privacy.py` | sharing mode (identifier masking) |
| `atlas/export.py` | JSON, text and HTML exports |
| `atlas/pdf.py` | A4 PDF report, laid out by Qt |
| `atlas/formatting.py` | value formatting (numbers, units and dates follow the language) |
| `atlas/i18n.py`, `atlas/locale_en.py` | language choice and English catalog |
| `atlas/settings.py` | preferences, restart as administrator |
| `atlas/update.py` | updates from the GitHub releases (check, verified download, replacement) |
| `atlas/changelog.py` | "What's new" notes of a version, read from the shipped CHANGELOG.md |
| `atlas/gui/` | PySide6 interface: theme, board map, memory modules, screens, window |
| `tests/` | tests (pytest, pytest-qt) |
| `tools/` | real inventory check, screenshots, icon, AppImage, .deb and .rpm builds |
| `packaging/linux/` | AppImage and package launchers, `.desktop` shortcut |
| `site/` | promotional website, published on GitHub Pages by `.github/workflows/pages.yml` |

### License

Code under the [MIT](LICENSE) license. The bundled fonts (Space Grotesk, Inter, IBM Plex Mono) are under
the SIL Open Font License; their license texts are in [`atlas/gui/fonts/`](atlas/gui/fonts).

The executables and the AppImage also contain Qt and PySide6 (LGPL-3.0) and Python (PSF License):
see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) and the [`licenses/`](licenses) folder, which are
shipped with each build.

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
> Pour les régénérer : `python tools/captures.py` (en anglais : `python tools/captures.py --lang en`).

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
et un lien vers la page concernée. Les seuils se règlent en tête de [`atlas/findings.py`](atlas/findings.py).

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

- **Sans Python** : télécharger `AtlasPCMonitor.exe` sur la page
  [Releases](https://github.com/Bulls64/atlas-pc-monitor/releases) et le lancer (Windows 10 ou 11).
  `AtlasPCMonitor-windows.zip` contient la même application en dossier : elle démarre plus vite et alerte moins
  les antivirus. Les changements d'une version à l'autre sont décrits dans [CHANGELOG.md](CHANGELOG.md).

  Les exécutables ne sont pas signés : au premier lancement, Windows SmartScreen peut afficher
  « Windows a protégé votre ordinateur ». Cliquer sur **Informations complémentaires**, puis sur
  **Exécuter quand même**. Pour s'assurer que le fichier est bien celui publié ici, comparer son empreinte
  (`Get-FileHash AtlasPCMonitor.exe` dans PowerShell) avec `SHA256SUMS.txt`, joint à chaque release.

Avec Python 3.9 ou plus récent :

- **Le plus simple** : double-cliquer sur `lancer_atlas.bat`. Au premier lancement, il installe PySide6
  (l'interface graphique) pour l'utilisateur courant.
- **À la main** :

  ```
  python -m pip install -r requirements.txt
  python atlas_pc.py
  ```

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

- fichier unique `AtlasPCMonitor.exe` : remplacé sur place (l'ancien reste en `.old` jusqu'au lancement suivant) ;
- dossier (`AtlasPCMonitor-windows.zip`) : `_internal` et l'exe sont échangés une fois l'application fermée ;
  vos propres fichiers rangés dans le dossier ne sont pas touchés ;
- AppImage : remplacée par la nouvelle AppImage ;
- lancement depuis les sources (`python atlas_pc.py`) : rien n'est remplacé, faites `git pull` ou
  téléchargez la nouvelle version.

Au premier lancement après une mise à jour, une fenêtre *Nouveautés de la vX* liste les changements de
la version (tirés de [CHANGELOG.md](CHANGELOG.md)) ; elle se rouvre depuis les paramètres.

Dans un dossier où vous n'avez pas le droit d'écrire (Program Files), relancez en administrateur avant
d'installer. La recherche au démarrage est une option, désactivée par défaut. Tant que le dépôt est privé,
GitHub ne répond qu'avec un jeton : définissez la variable d'environnement `ATLAS_GITHUB_TOKEN` (un jeton
avec accès en lecture au dépôt).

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

Les commandes sans interface n'ont pas besoin de PySide6.

```
python atlas_pc.py --json                    inventaire JSON sur la sortie standard
python atlas_pc.py --text                    rapport texte
python atlas_pc.py -o rapport.html           rapport dans un fichier (.json, .pdf, .html ou .txt)
python atlas_pc.py --pdf -o rapport.pdf      rapport PDF au format A4
python atlas_pc.py --fiche -o fiche.html --client "Mme Dupont" --technicien Chris
                                             fiche d'intervention
python atlas_pc.py --json --anonyme          inventaire sans identifiants
python atlas_pc.py rapport.json              ouvre un rapport JSON dans l'interface
python atlas_pc.py --fiche rapport.json -o fiche.html
                                             fiche d'un rapport déjà fait, sans analyser ce poste
python atlas_pc.py --lang en --text          rapport en anglais (--lang fr : en français)
python atlas_pc.py --debug                   journal détaillé dans le dossier temporaire
python atlas_pc.py --help
```

Le journal `--debug` contient l'inventaire brut, **non masqué**.

### Version terminal

`AtlasPCMonitor-CLI.exe` (ou `python atlas_cli.py`) affiche le même diagnostic dans un terminal
(PowerShell, Invite de commandes, Windows Terminal), en couleur, sans interface graphique. C'est un
programme console, environ trois fois plus léger que l'application, car il se passe de Qt.

```
AtlasPCMonitor-CLI.exe                       résumé : poste, constats, composants
AtlasPCMonitor-CLI.exe constats              tous les constats, avec leurs conseils
AtlasPCMonitor-CLI.exe page memoire          une page de détail (page all : toutes)
AtlasPCMonitor-CLI.exe pages                 liste des pages : systeme, processeur, memoire, stockage…
AtlasPCMonitor-CLI.exe chercher ddr4         recherche dans toutes les pages
AtlasPCMonitor-CLI.exe comparer ancien.json  ce qui a changé depuis un rapport antérieur
AtlasPCMonitor-CLI.exe export rapport.html   rapport en HTML, JSON ou texte
AtlasPCMonitor-CLI.exe fiche fiche.html --client "Mme Dupont"
                                             fiche d'intervention
AtlasPCMonitor-CLI.exe -r rapport.json       travaille sur un rapport au lieu d'analyser ce poste
AtlasPCMonitor-CLI.exe constats --fail-on watch
                                             code de sortie 3 s'il y a quelque chose à surveiller ou à corriger (scripts)
```

Les commandes ont aussi leur nom anglais (`findings`, `show`, `search`, `compare`, `sheet`), et les pages
se nomment dans l'une ou l'autre langue (`memoire` ou `memory`, ou leur début : `mem`). `--partage`
masque les identifiants, `--lang en` passe en anglais et `--no-color` (ou la variable `NO_COLOR`) retire
les couleurs ; elles disparaissent aussi quand la sortie part dans un fichier. L'export PDF demande
l'application : `AtlasPCMonitor.exe --pdf -o rapport.pdf`.

### Exécutable autonome

```
python -m pip install -r requirements-dev.txt pillow
set "QT_QPA_PLATFORM=offscreen" && python tools/make_icon.py build/atlas-pc-monitor.ico
pyinstaller atlas_pc.spec --noconfirm                           → dossier dist/AtlasPCMonitor/
set "ATLAS_ONEFILE=1" && pyinstaller atlas_pc.spec --noconfirm   → fichier unique dist/AtlasPCMonitor.exe
pyinstaller atlas_cli.spec --noconfirm                          → version terminal dist/AtlasPCMonitor-CLI.exe
```

Le dossier (« onedir ») se distribue entier, zippé : il démarre plus vite et les antivirus comme
SmartScreen le signalent moins souvent. Le fichier unique se transporte plus facilement, mais se
décompresse dans le dossier temporaire à chaque lancement. Un tag `v*` poussé fait publier les deux par
la CI, avec l'AppImage, dans une release GitHub.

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

L'AppImage de la CI (job « AppImage Linux ») est construite sur Ubuntu 22.04 : elle tourne sur les
distributions dont la glibc vaut 2.35 ou plus. Pour la construire soi-même :

```
sudo apt install libxcb-cursor0 squashfs-tools
python -m pip install -r requirements-dev.txt
tools/build_appimage.sh                            → dist/AtlasPCMonitor-<version>-x86_64.AppImage
sudo apt install rpm
tools/build_linux_packages.sh                      → dist/atlas-pc-monitor_<version>-1_amd64.deb et .x86_64.rpm
```

Le script assemble l'AppImage sans appimagetool : image squashfs du dossier PyInstaller, précédée du
runtime AppImage officiel, épinglé à une version datée et vérifié par son empreinte SHA-256.

### Développement

```
python -m pip install -r requirements-dev.txt
pytest                          tests (l'interface est testée sans écran)
ruff check . ; ruff format .    contrôle et mise en forme
python tools/captures.py [--lang en]
                                régénère les captures de ce README
python tools/check_scan.py scan.json
                                vérifie un inventaire Windows réel
```

La CI GitHub ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) lance les tests sous Linux et
Windows, fait un vrai inventaire sur Windows, le vérifie, construit et lance l'exécutable Windows, puis
construit et essaie l'AppImage Linux.
Les essais à faire à la main sur de vrais PC sont listés dans [`docs/ESSAIS-WINDOWS.md`](docs/ESSAIS-WINDOWS.md).

#### Organisation du code

| Fichier | Rôle |
| --- | --- |
| `atlas_pc.py` | lanceur |
| `atlas_cli.py`, `atlas/cli.py` | version terminal : commandes, couleurs, mise en page |
| `atlas/collect.py` | script PowerShell, appel, normalisation de l'inventaire |
| `atlas/findings.py` | règles des constats et leurs seuils |
| `atlas/pages.py` | contenu des pages, recherche, comparaison de rapports |
| `atlas/upgrade.py` | conseiller d'évolution mémoire |
| `atlas/fiche.py` | fiche d'intervention A4 |
| `atlas/privacy.py` | mode partage (masquage des identifiants) |
| `atlas/export.py` | exports JSON, texte et HTML |
| `atlas/pdf.py` | rapport PDF A4, mis en page par Qt |
| `atlas/formatting.py` | mise en forme des valeurs (nombres, unités et dates suivent la langue) |
| `atlas/i18n.py`, `atlas/locale_en.py` | choix de la langue et catalogue anglais |
| `atlas/settings.py` | préférences, relance en administrateur |
| `atlas/update.py` | mises à jour depuis les releases GitHub (recherche, téléchargement vérifié, remplacement) |
| `atlas/changelog.py` | « Nouveautés » d'une version, lues dans le CHANGELOG.md livré avec l'application |
| `atlas/gui/` | interface PySide6 : thème, plan de carte, barrettes, écrans, fenêtre |
| `tests/` | tests (pytest, pytest-qt) |
| `tools/` | vérification d'un inventaire réel, captures, icône, construction de l'AppImage et des paquets .deb et .rpm |
| `packaging/linux/` | lanceurs de l'AppImage et des paquets, raccourci `.desktop` |
| `site/` | site de présentation, publié sur GitHub Pages par `.github/workflows/pages.yml` |

### Licence

Code sous licence [MIT](LICENSE). Les polices embarquées (Space Grotesk, Inter, IBM Plex Mono) sont sous
licence SIL Open Font License ; leurs textes de licence sont dans [`atlas/gui/fonts/`](atlas/gui/fonts).

Les exécutables et l'AppImage contiennent aussi Qt et PySide6 (LGPL-3.0) et Python (licence PSF) :
voir [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) et le dossier [`licenses/`](licenses), livrés avec
chaque version.
