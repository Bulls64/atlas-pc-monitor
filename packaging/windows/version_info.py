"""Propriétés des exécutables Windows (onglet « Détails » de l'Explorateur), communes aux deux recettes PyInstaller.

Properties of the Windows executables (Explorer's "Details" tab), shared by both PyInstaller recipes.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VERSION = re.search(r'__version__ = "([^"]+)"', (ROOT / "atlas" / "__init__.py").read_text(encoding="utf-8")).group(1)


def version_info(name: str, description: str):
    """Ressource de version d'un exe ; None hors Windows (PyInstaller ne s'en sert que sous Windows).

    Version resource of an exe; None outside Windows (PyInstaller only uses it on Windows).
    """
    if sys.platform != "win32":
        return None
    from PyInstaller.utils.win32 import versioninfo as v

    numbers = tuple(int(n) for n in re.findall(r"\d+", VERSION)[:3]) + (0,)
    strings = {
        "CompanyName": "Bulls64",
        "FileDescription": description,
        "FileVersion": VERSION,
        "InternalName": name,
        "LegalCopyright": "© 2026 Bulls64 — MIT License",
        "OriginalFilename": f"{name}.exe",
        "ProductName": "Atlas PC Monitor",
        "ProductVersion": VERSION,
    }
    return v.VSVersionInfo(
        ffi=v.FixedFileInfo(filevers=numbers, prodvers=numbers),
        kids=[
            v.StringFileInfo([v.StringTable("040904B0", [v.StringStruct(k, val) for k, val in strings.items()])]),
            v.VarFileInfo([v.VarStruct("Translation", [0x0409, 1200])]),
        ],
    )
