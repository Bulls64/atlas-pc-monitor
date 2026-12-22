# Changelog · Journal des versions

All notable changes to Atlas PC Monitor are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/).

Toutes les évolutions notables d'Atlas PC Monitor sont décrites ici. Le format suit
[Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et les numéros de version suivent
[le versionnage sémantique](https://semver.org/lang/fr/).

## [1.4.0] - 2026-12-23

### English

#### Changed

- The application is rewritten in Rust, with a GPUI interface: same screens, same texts, same reports. Python and Qt are no longer needed or embedded; the Windows executable goes from 39 MB to about 23 MB and the AppImage from 63 MB to about 17 MB.
- `AtlasPCMonitor-windows.zip` now holds the application, the terminal version and the licenses. The executable starts directly, without unpacking itself to the temporary folder.
- Updating from 1.1.0 to 1.3.0 works as usual, from the settings. Preferences are kept.

#### Added

- Terminal version, `AtlasPCMonitor-CLI.exe`: summary, findings with their advice, every detail page, search, comparison, exports and intervention sheet, in color in PowerShell or the Command Prompt; commands and pages in English or in French. On Linux: `--cli` as the first argument.
- Website: https://bulls64.github.io/atlas-pc-monitor/ (published from the `site/` folder by GitHub Pages), with download links to the latest release.

### Français

#### Changements

- L'application est réécrite en Rust, avec une interface GPUI : mêmes écrans, mêmes textes, mêmes rapports. Python et Qt ne sont plus ni nécessaires ni embarqués ; l'exécutable Windows passe de 39 Mo à environ 23 Mo et l'AppImage de 63 Mo à environ 17 Mo.
- `AtlasPCMonitor-windows.zip` contient maintenant l'application, la version terminal et les licences. L'exécutable démarre directement, sans se décompresser dans le dossier temporaire.
- La mise à jour depuis les versions 1.1.0 à 1.3.0 se fait comme d'habitude, depuis les paramètres. Les préférences sont conservées.

#### Ajouts

- Version terminal, `AtlasPCMonitor-CLI.exe` : résumé, constats avec leurs conseils, toutes les pages de détail, recherche, comparaison, exports et fiche d'intervention, en couleur dans PowerShell ou l'Invite de commandes ; commandes et pages en français ou en anglais. Sous Linux : `--cli` en premier argument.
- Site web : https://bulls64.github.io/atlas-pc-monitor/ (publié depuis le dossier `site/` par GitHub Pages), avec les liens de téléchargement de la dernière version.

## [1.3.0] - 2026-11-16

### English

#### Added

- Linux packages: `.deb` (Debian, Ubuntu, Linux Mint) and `.rpm` (Fedora, openSUSE), with the `atlas-pc-monitor` command and a menu entry. Installed this way, the settings point to the new package instead of updating the application.

#### Fixed

- PDF export from the command line of the AppImage in a session without a display (SSH): Qt no longer tries to open X11.

### Français

#### Ajouts

- Paquets Linux : `.deb` (Debian, Ubuntu, Linux Mint) et `.rpm` (Fedora, openSUSE), avec la commande `atlas-pc-monitor` et une entrée de menu. Installée ainsi, l'application renvoie dans les paramètres vers le nouveau paquet au lieu de se mettre à jour.

#### Corrections

- Export PDF en ligne de commande avec l'AppImage dans une session sans écran (SSH) : Qt ne cherche plus à ouvrir X11.

## [1.2.0] - 2026-11-15

### English

#### Added

- "About" section in the settings: version, link to the GitHub repository, license.
- PDF export of the report (A4, findings in color, one table per section), from the export button or with `--pdf -o report.pdf`.

#### Fixed

- HTML report in English: "No information detected." was left in French.

### Français

#### Ajouts

- Section « À propos » dans les paramètres : version, lien vers le dépôt GitHub, licence.
- Export du rapport en PDF (A4, constats en couleur, un tableau par section), depuis le bouton d'export ou avec `--pdf -o rapport.pdf`.

#### Corrections

- Rapport HTML en anglais : « Aucune information détectée. » restait en français.

## [1.1.0] - 2026-11-14

### English

#### Added

- Settings window (⚙ button in the header): language, theme and updates.
- Updates from the GitHub releases: check, then install and restart in one click; the download is checked against `SHA256SUMS.txt`. Works for the single file, the folder and the AppImage; optional check at startup, off by default.
- "What's new in vX" window at the first launch after an update, with this version's changes from the changelog; it can be reopened from the settings.

### Français

#### Ajouts

- Fenêtre Paramètres (bouton ⚙ de l'en-tête) : langue, thème et mises à jour.
- Mises à jour depuis les releases GitHub : recherche, puis installation et redémarrage en un clic ; le téléchargement est vérifié avec `SHA256SUMS.txt`. Fonctionne pour le fichier unique, le dossier et l'AppImage ; recherche au démarrage en option, désactivée par défaut.
- Fenêtre « Nouveautés de la vX » au premier lancement après une mise à jour, avec les changements de la version tirés du CHANGELOG ; elle se rouvre depuis les paramètres.

## [1.0.0] - 2026-11-14

### English

First public release. Atlas PC Monitor takes over from Atlas PC, an in-house tool whose versions 2.x and 3.0 were never published: with the new name, numbering starts again at 1.0.0.

#### Added

- Full hardware inventory of a Windows 10 or 11 PC in a single PowerShell/CIM query: machine, BIOS/UEFI, processor, memory, graphics cards and monitors, disks and their health, volumes and BitLocker, network, audio, battery, TPM, Secure Boot, Windows activation.
- Automatic findings (to fix, to watch, to note, OK), each with a piece of advice: memory, storage, Windows 10 end of support and Windows 11 eligibility, drivers and devices in error, battery.
- Printable A4 intervention sheet, ready to save as PDF.
- Memory upgrade advisor: which modules to buy to reach the next capacity.
- Sharing mode, which hides the computer's identifiers before a screenshot or an export.
- Comparison with an earlier report, search across every page, JSON, text and HTML exports.
- Command line (`--json`, `--text`, `--html`, `--fiche`, `--lang`…) to do everything without the interface.
- PySide6 interface with the BAUSTECH PC look, dark and light themes, board map of the components.
- Interface, findings, reports and sheet in English and French, switched with the EN/FR button or `--lang`.
- Report viewer, on Windows and on Linux (AppImage).
- Windows executables (single file and folder) with file properties, and a Linux AppImage, built and checked by the CI on a real Windows inventory.
- Third-party notices and license texts shipped with every build (Qt and PySide6 under the LGPL-3.0).

### Français

Première version publique. Atlas PC Monitor prend la suite d'Atlas PC, un outil interne dont les versions 2.x et 3.0 n'ont jamais été publiées : avec le nouveau nom, la numérotation repart de 1.0.0.

#### Ajouts

- Inventaire matériel complet d'un PC sous Windows 10 ou 11 en une seule requête PowerShell/CIM : machine, BIOS/UEFI, processeur, mémoire, cartes graphiques et écrans, disques et leur santé, volumes et BitLocker, réseau, audio, batterie, TPM, démarrage sécurisé, activation de Windows.
- Constats automatiques (à corriger, à surveiller, à noter, OK), chacun avec un conseil : mémoire, stockage, fin de prise en charge de Windows 10 et compatibilité Windows 11, pilotes et périphériques en erreur, batterie.
- Fiche d'intervention A4 prête à imprimer ou à enregistrer en PDF.
- Conseiller d'évolution mémoire : quelles barrettes acheter pour passer à la capacité suivante.
- Mode partage, qui masque les identifiants du poste avant une capture ou un export.
- Comparaison avec un rapport antérieur, recherche dans toutes les pages, exports JSON, texte et HTML.
- Ligne de commande (`--json`, `--text`, `--html`, `--fiche`, `--lang`…) pour tout faire sans l'interface.
- Interface PySide6 au look BAUSTECH PC, thèmes sombre et clair, plan de carte des composants.
- Interface, constats, rapports et fiche en français et en anglais, au choix avec le bouton FR/EN ou `--lang`.
- Visionneuse de rapports, sous Windows comme sous Linux (AppImage).
- Exécutables Windows (fichier unique et dossier) avec leurs propriétés de fichier, et AppImage Linux, construits et vérifiés par la CI sur un vrai inventaire Windows.
- Mentions tierces et textes de licence livrés avec chaque version (Qt et PySide6 sous LGPL-3.0).

[1.4.0]: https://github.com/Bulls64/atlas-pc-monitor/releases/tag/v1.4.0
[1.3.0]: https://github.com/Bulls64/atlas-pc-monitor/releases/tag/v1.3.0
[1.2.0]: https://github.com/Bulls64/atlas-pc-monitor/releases/tag/v1.2.0
[1.1.0]: https://github.com/Bulls64/atlas-pc-monitor/releases/tag/v1.1.0
[1.0.0]: https://github.com/Bulls64/atlas-pc-monitor/releases/tag/v1.0.0
