"""Version terminal (atlas/cli.py) : chaque commande, en français et en anglais, sans PySide6.

Terminal version (atlas/cli.py): every command, in French and in English, without PySide6.
"""

from __future__ import annotations

import io
import json
import subprocess
import sys

import pytest

from atlas import cli, export


def run(argv, data=None, color=False):
    """Lance la version terminal ; renvoie (code, sortie). Couleurs coupées sauf demande.

    Runs the terminal version; returns (code, output). Colors off unless asked for.
    """
    out = io.StringIO()
    argv = [*argv] if color else ["--no-color", *argv]
    code = cli.main(argv, scanner=(lambda: data) if data is not None else (lambda: {}), stream=out)
    return code, out.getvalue()


@pytest.fixture
def report(data, tmp_path):
    path = tmp_path / "poste.json"
    path.write_text(export.to_json(data), encoding="utf-8")
    return str(path)


def test_summary_on_windows(win, data):
    code, text = run([], data)
    assert code == 0
    assert "ATLAS PC MONITOR" in text and "CONSTATS — " in text and "COMPOSANTS" in text
    assert "Barrettes dépareillées" in text and "AMD Ryzen 7 5800H" in text
    assert "\x1b[" not in text


def test_outside_windows_a_report_is_needed(data, report, capsys, monkeypatch):
    from atlas import collect

    monkeypatch.setattr(collect, "is_windows", lambda: False)
    assert run([], data)[0] == 2
    assert "-r poste.json" in capsys.readouterr().err
    code, text = run(["-r", report])
    assert code == 0 and "Barrettes dépareillées" in text


def test_findings_with_advice_and_exit_code(report):
    code, text = run(["-r", report, "constats"])
    assert code == 0 and "→ " in text and "Mémoire" in text
    assert run(["-r", report, "findings", "--fail-on", "watch"])[0] == 3
    assert run(["-r", report, "findings", "--fail-on", "fix"])[0] == 0


def test_pages_by_french_or_english_name_or_prefix(report, capsys):
    for name in ("memoire", "Mémoire", "memory", "mem"):
        code, text = run(["-r", report, "page", name])
        assert code == 0 and "MÉMOIRE" in text and "Évolution possible" in text
    code, text = run(["-r", report, "show", "all"])
    assert all(page in text for page in ("SYSTÈME", "STOCKAGE", "BATTERIE"))
    assert run(["-r", report, "page", "rien"])[0] == 2
    assert "Pages : systeme" in capsys.readouterr().err
    assert "carte-mere" in run(["pages"])[1]


def test_search_and_compare(data, report, tmp_path):
    code, text = run(["-r", report, "chercher", "ddr4"])
    assert code == 0 and "résultat(s)" in text and "Mémoire › " in text
    assert run(["-r", report, "search", "introuvablexyz"])[0] == 1
    before = json.loads(export.to_json(data))
    before["ram"] = before["ram"][:1]
    old = tmp_path / "avant.json"
    old.write_text(json.dumps(before), encoding="utf-8")
    code, text = run(["-r", report, "comparer", str(old)])
    assert code == 0 and "changement(s)" in text and "− 1 sur 2" in text and "+ 2 sur 2" in text


def test_exports_sheet_and_json(report, tmp_path):
    for name in ("rapport.html", "rapport.txt", "rapport.pdf"):
        assert run(["-r", report, "export", str(tmp_path / name)])[0] == 0
    assert (tmp_path / "rapport.pdf").read_bytes().startswith(b"%PDF")
    assert run(["-r", report, "fiche", str(tmp_path / "fiche"), "--technicien", "Chris"])[0] == 0
    assert "Chris" in (tmp_path / "fiche.html").read_text(encoding="utf-8")
    code, text = run(["-r", report, "json"])
    assert json.loads(text)["atlas_version"]


def test_sharing_mode_masks_identifiers(data, report):
    serial = data["bios"]["SerialNumber"]
    assert serial in run(["-r", report, "page", "carte-mere"])[1]
    text = run(["-r", report, "--partage", "page", "carte-mere"])[1]
    assert serial not in text and "[masqué]" in text and "mode partage" in text


def test_english(report):
    code, text = run(["--lang", "en", "-r", report])
    assert "FINDINGS — " in text and "COMPONENTS" in text and "Memory" in text
    text = run(["-r", report, "show", "memory", "--lang", "en"])[1]
    assert "MEMORY" in text and "Possible upgrade" in text


def test_colors_and_wrapping(report, monkeypatch):
    text = run(["-r", report], color=True)[1]
    assert text == run(["-r", report])[1]  # pas de terminal : pas de couleurs — no terminal: no colors
    # Couleurs forcées : la CI Windows n'a pas de vraie console où activer les séquences ANSI.
    # Colors forced: the Windows CI has no real console in which to turn on ANSI sequences.
    monkeypatch.setattr(cli, "_enable_ansi", lambda: True)
    out = io.StringIO()
    term = cli.Terminal(out, color=True, width=60)
    term.rows([("Libellé", "un texte assez long pour être coupé en plusieurs lignes à soixante colonnes", "watch")])
    lines = out.getvalue().splitlines()
    assert len(lines) > 1 and "\x1b[1;33m● À surveiller\x1b[0m" in lines[-1]
    assert all(len(cli_strip(line)) <= 60 for line in lines)


def cli_strip(line: str) -> str:
    import re

    return re.sub(r"\x1b\[[0-9;]*m", "", line)


def test_terminal_version_never_loads_qt(report):
    code = (
        "import sys, io; from atlas import cli; "
        f"cli.main(['-r', {report!r}, 'page', 'all'], stream=io.StringIO()); "
        "print('PySide6' in sys.modules)"
    )
    result = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, check=True)
    assert result.stdout.strip() == "False"
