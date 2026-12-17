# Recette PyInstaller de la version terminal : un exécutable console, sans Qt.
#   pyinstaller atlas_cli.spec --noconfirm        → dist/AtlasPCMonitor-CLI.exe (dist/AtlasPCMonitor-CLI sous Linux)
# Il s'utilise dans un terminal (PowerShell, Invite de commandes, Windows Terminal) :
#   AtlasPCMonitor-CLI.exe             résumé du poste
#   AtlasPCMonitor-CLI.exe --help      toutes les commandes
# Sans Qt, il pèse une fraction de l'appli et démarre vite ; seul l'export PDF lui manque
# (AtlasPCMonitor.exe --pdf -o rapport.pdf le fait).
# PyInstaller recipe of the terminal version: a console executable, without Qt.
# The command above builds dist/AtlasPCMonitor-CLI.exe (dist/AtlasPCMonitor-CLI on Linux).
# It is used in a terminal (PowerShell, Command Prompt, Windows Terminal): see the commands above.
# Without Qt, it weighs a fraction of the application and starts fast; only the PDF export is missing
# (AtlasPCMonitor.exe --pdf -o report.pdf does it).

import os
import sys

# Propriétés de l'exe, communes avec atlas_pc.spec — exe properties, shared with atlas_pc.spec
sys.path.insert(0, os.path.join(SPECPATH, "packaging", "windows"))
from version_info import version_info  # noqa: E402

a = Analysis(
    ["atlas_cli.py"],
    pathex=[],
    binaries=[],
    datas=[
        ("LICENSE", "."),
        ("THIRD-PARTY-NOTICES.md", "."),
        ("CHANGELOG.md", "."),
        ("licenses", "licenses"),
    ],
    hiddenimports=["atlas.locale_en"],  # catalogue anglais, importé seulement à la demande — English catalog, imported only on demand
    # Qt n'est chargé que pour le PDF : sans lui, l'export PDF explique quoi faire.
    # Qt is only loaded for the PDF: without it, the PDF export explains what to do.
    excludes=["PySide6", "shiboken6", "pytest", "pytestqt", "tkinter"],
)
pyz = PYZ(a.pure)
ICON = "build/atlas-pc-monitor.ico" if os.path.exists("build/atlas-pc-monitor.ico") else None
exe = EXE(
    pyz, a.scripts, a.binaries, a.datas, [],
    name="AtlasPCMonitor-CLI", console=True, upx=False, icon=ICON,
    version=version_info("AtlasPCMonitor-CLI", "Atlas PC Monitor (terminal)"),
)  # fmt: skip
