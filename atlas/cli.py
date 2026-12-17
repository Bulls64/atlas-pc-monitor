"""Version terminal d'Atlas PC Monitor : le même diagnostic, affiché dans la console, sans interface graphique.

N'utilise pas PySide6 (sauf pour l'export PDF) : l'exécutable console qui en est tiré reste léger.

    atlas-cli                       résumé : poste, constats, composants
    atlas-cli constats              tous les constats, avec leurs conseils
    atlas-cli page memoire          une page de détail (atlas-cli pages : la liste)
    atlas-cli chercher ddr4         recherche dans toutes les pages
    atlas-cli comparer ancien.json  ce qui a changé depuis un rapport antérieur
    atlas-cli export rapport.pdf    rapport en PDF, HTML, JSON ou texte
    atlas-cli -r poste.json …       travaille sur un rapport au lieu d'analyser ce poste (seul usage hors Windows)

Terminal version of Atlas PC Monitor: the same diagnosis, shown in the console, with no graphical interface.

Does not use PySide6 (except for the PDF export): the console executable made from it stays light.

    atlas-cli                       summary: computer, findings, components
    atlas-cli findings              every finding, with its advice
    atlas-cli show memory           one detail page (atlas-cli pages: the list)
    atlas-cli search ddr4           search across every page
    atlas-cli compare old.json      what changed since an earlier report
    atlas-cli export report.pdf     report as PDF, HTML, JSON or text
    atlas-cli -r computer.json …    works on a report instead of scanning this computer (the only use outside Windows)
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
import textwrap
from pathlib import Path

from . import __version__, collect, export, fiche, i18n, privacy, settings
from . import findings as F
from . import formatting as f
from .gui.model import board_chips, page_heading
from .i18n import _
from .locale_en import EN
from .pages import DETAIL_PAGES, build_page, diff_reports, fold, search

PROG = "atlas-cli"
# Couleurs ANSI de chaque niveau de constat (rouge, jaune, cyan, vert).
# ANSI colors of each finding level (red, yellow, cyan, green).
LEVEL_COLORS = {F.FIX: "1;31", F.WATCH: "1;33", F.INFO: "36", F.OK: "32"}
LEVEL_RANK = {F.FIX: 0, F.WATCH: 1, F.INFO: 2, F.OK: 3}
CHIPS = ("cpu", "ram", "disks", "gpu", "net", "battery", "bios")


class UsageError(Exception):
    """Erreur d'utilisation, déjà traduite : code de sortie 2.

    Usage error, already translated: exit code 2.
    """


# ---------------------------------------------------------------------- affichage / display


class Terminal:
    """Sortie console : couleurs ANSI si c'est un terminal, lignes coupées à sa largeur.

    Console output: ANSI colors when it is a terminal, lines wrapped to its width.
    """

    def __init__(self, stream, color: bool | None = None, width: int | None = None):
        self.stream = stream
        if hasattr(stream, "reconfigure"):
            # UTF-8 même redirigé vers un fichier ou un tube — UTF-8 even when redirected to a file or a pipe
            stream.reconfigure(encoding="utf-8", errors="replace")
        if color is None:
            color = bool(getattr(stream, "isatty", lambda: False)()) and "NO_COLOR" not in os.environ
            color = color or bool(os.environ.get("FORCE_COLOR"))
        self.color = color and _enable_ansi()
        self.width = width or max(60, min(120, shutil.get_terminal_size((100, 24)).columns))

    def paint(self, text: str, code: str) -> str:
        return f"\x1b[{code}m{text}\x1b[0m" if self.color and text and code else text

    def line(self, text: str = "") -> None:
        self.stream.write(text + "\n")

    def wrapped(self, text: str, indent: int, first: str = "", code: str = "", suffix: str = "", room: int = 0) -> None:
        """Paragraphe coupé à la largeur du terminal ; `first` précède la première ligne, `suffix` suit la dernière.

        `room` : largeur visible de `suffix`, laissée libre sur la dernière ligne (le texte, lui, est sans couleur).

        Paragraph wrapped to the terminal width; `first` comes before the first line, `suffix` after the last one.

        `room`: visible width of `suffix`, kept free on the last line (the text itself has no color).
        """
        width = max(30, self.width - indent)
        lines = []
        for paragraph in str(text).splitlines() or [""]:
            lines += textwrap.wrap(paragraph, width) or [""]
        if room and len(lines[-1]) + room > width:
            lines.append("")
        for index, part in enumerate(lines):
            end = suffix if index == len(lines) - 1 else ""
            self.line(((first if index == 0 else " " * indent) + self.paint(part, code) + end).rstrip())

    def heading(self, text: str) -> None:
        self.line()
        self.line(self.paint(text.upper(), "1;33"))

    def rows(self, rows: list[tuple], indent: int = 2) -> None:
        """Libellés alignés, valeurs coupées et alignées sous elles-mêmes ; un 3e élément facultatif, le niveau, suit la valeur.

        Aligned labels, values wrapped and aligned under themselves; an optional third item, the level, follows the value.
        """
        if not rows:
            return
        label_width = min(max(len(row[0]) for row in rows), 34, self.width // 3)
        for label, value, *level in rows:
            head = " " * indent + self.paint(label.ljust(label_width), "2") + "  "
            if len(label) > label_width:
                self.line(" " * indent + self.paint(label, "2"))
                head = " " * (indent + label_width + 2)
            suffix, room = ("  " + self.badge(level[0]), 4 + len(_(F.LEVELS[level[0]]))) if level else ("", 0)
            self.wrapped(value, indent + label_width + 2, head, suffix=suffix, room=room)

    def badge(self, level: str) -> str:
        return self.paint("● " + _(F.LEVELS[level]), LEVEL_COLORS[level])


def _enable_ansi() -> bool:
    """Active les séquences ANSI de la console Windows (Windows 10 et plus) ; vrai ailleurs.

    Turns on ANSI sequences in the Windows console (Windows 10 and later); true elsewhere.
    """
    if os.name != "nt":
        return True
    try:
        import ctypes

        kernel = ctypes.windll.kernel32
        handle = kernel.GetStdHandle(-11)
        mode = ctypes.c_uint32()
        if not kernel.GetConsoleMode(handle, ctypes.byref(mode)):
            return False
        return bool(kernel.SetConsoleMode(handle, mode.value | 0x0004))
    except (AttributeError, OSError):
        return False


# ---------------------------------------------------------------------- pages


def page_slugs() -> dict[str, str]:
    """Noms acceptés pour chaque page, en français et en anglais, sans accents : {nom: page}.

    Accepted names for each page, in French and in English, without accents: {name: page}.
    """
    slugs = {}
    for page in DETAIL_PAGES:
        for name in (page, EN.get(page, page)):
            slugs[fold(name).replace(" ", "-")] = page
    return slugs


def find_page(name: str) -> str:
    wanted = fold(name).replace(" ", "-").replace("_", "-")
    slugs = page_slugs()
    if wanted in slugs:
        return slugs[wanted]
    matches = {page for slug, page in slugs.items() if slug.startswith(wanted)}
    if len(matches) == 1:
        return matches.pop()
    raise UsageError(_("Page inconnue : {0}. Pages : {1}", name, ", ".join(page_list())))


def page_list() -> list[str]:
    """Nom court de chaque page dans la langue courante (« memoire », « memory »).

    Short name of each page in the current language ("memoire", "memory").
    """
    return [fold(_(page)).replace(" ", "-") for page in DETAIL_PAGES]


# ---------------------------------------------------------------------- commandes / commands


def show_header(term: Terminal, data: dict) -> None:
    computer = f.clean((data.get("system") or {}).get("computer"))
    title, sub = page_heading(data, "Système")
    term.line(term.paint(f"ATLAS PC MONITOR {__version__}", "1;33"))
    term.line(term.paint(computer if computer != f.EMPTY else title, "1"))
    if title != computer:
        term.line(" · ".join(part for part in (title, sub) if part))
    stamp = _("Analyse du {0}", f.fmt_stamp(data.get("captured_at"))) if data.get("captured_at") else ""
    masked = _("identifiants masqués (mode partage)") if data.get("anonymized") else ""
    meta = " · ".join(part for part in (stamp, masked) if part)
    if meta:
        term.line(term.paint(meta, "2"))
    if data.get("note"):
        term.line()
        term.wrapped(data["note"], 2, "  ", "33")


def cmd_summary(term: Terminal, data: dict, args) -> int:
    show_header(term, data)
    found = F.analyze(data)
    term.heading(_("Constats — {0}", F.summary_text(found)))
    urgent = [item for item in found if item.level in (F.FIX, F.WATCH)]
    width = max((len(_(F.LEVELS[item.level])) for item in urgent), default=0) + 2
    for item in urgent:
        badge = term.badge(item.level) + " " * (width - len(_(F.LEVELS[item.level])))
        term.wrapped(item.title, 4 + width, "  " + badge)
    counts = F.summary(found)
    rest = [_("{0} à noter", counts[F.INFO]) if counts[F.INFO] else "", _("{0} OK", counts[F.OK]) if counts[F.OK] else ""]
    rest = " · ".join(part for part in rest if part)
    if not urgent and found:
        term.line("  " + term.paint(_("Rien à corriger ni à surveiller."), "32"))
    if rest:
        term.line(term.paint(_("  Et aussi : {0}. Détail et conseils : {1} constats", rest, PROG), "2"))

    term.heading(_("Composants"))
    chips = board_chips(data, found)
    rows = []
    for key in CHIPS:
        chip = chips.get(key)
        if chip is None:
            continue
        value = " · ".join(part for part in [chip.title, *chip.lines] if part and part != f.EMPTY) or f.EMPTY
        name = _(chip.page) if key != "bios" else "BIOS"
        rows.append((name, value, chip.level) if chip.level in (F.FIX, F.WATCH) else (name, value))
    term.rows(rows)
    term.line()
    term.line(term.paint(_("Détail : {0} page <nom> · pages : {1}", PROG, ", ".join(page_list())), "2"))
    return 0


def cmd_findings(term: Terminal, data: dict, args) -> int:
    show_header(term, data)
    found = F.analyze(data)
    term.heading(_("Constats — {0}", F.summary_text(found)))
    for item in found:
        term.line()
        term.line("  " + term.badge(item.level) + "  " + term.paint(item.title, "1") + term.paint(f"  · {_(item.topic)}", "2"))
        if item.detail:
            term.wrapped(item.detail, 4, "    ")
        if item.advice:
            term.wrapped(item.advice, 6, "    " + term.paint("→ ", "36"))
    if args.fail_on:
        limit = LEVEL_RANK[F.FIX if args.fail_on == "fix" else F.WATCH]
        if any(LEVEL_RANK[item.level] <= limit for item in found):
            return 3
    return 0


def show_page(term: Terminal, data: dict, page: str) -> None:
    title, sub = page_heading(data, page)
    term.line()
    term.line(term.paint(f"━━ {_(page).upper()} ", "1;33") + term.paint(title, "1"))
    if sub:
        term.line(term.paint("   " + sub, "2"))
    for section in build_page(data, page):
        term.line()
        term.line("  " + term.paint(section.title, "1;36"))
        term.rows([(row.label, row.value) for row in section.rows], indent=4)
        if section.note or not section.rows:
            term.wrapped(section.note or _("Aucune information détectée."), 4, "    ", "2")
        if section.tip:
            term.wrapped(section.tip, 6, "    " + term.paint("→ ", "36"), "2")


def cmd_show(term: Terminal, data: dict, args) -> int:
    names = args.pages or ["all"]
    all_names = {"all", "tout", "toutes"}
    pages = DETAIL_PAGES if any(fold(name) in all_names for name in names) else [find_page(name) for name in names]
    show_header(term, data)
    for page in pages:
        show_page(term, data, page)
    return 0


def cmd_pages(term: Terminal, data, args) -> int:
    rows = [(fold(_(page)).replace(" ", "-"), _(page)) for page in DETAIL_PAGES]
    term.line(_("Pages de détail ({0} page <nom>, ou « all » pour toutes) :", PROG))
    term.rows(rows)
    return 0


def cmd_search(term: Terminal, data: dict, args) -> int:
    query = " ".join(args.words)
    hits = search(data, query)
    term.line(_("{0} résultat(s) pour « {1} »", len(hits), query))
    groups: dict[str, list[tuple[str, str]]] = {}
    for page, section, row in hits:
        groups.setdefault(f"{_(page)} › {section}", []).append((row.label, row.value))
    for where, rows in groups.items():
        term.line()
        term.line("  " + term.paint(where, "1;36"))
        term.rows(rows, indent=4)
    return 0 if hits else 1


def cmd_compare(term: Terminal, data: dict, args) -> int:
    before = _load(args.before)
    changes = diff_reports(before, data)
    when = f.fmt_stamp(before.get("captured_at")) if before.get("captured_at") else args.before
    term.line(_("Comparaison avec le rapport du {0} : {1} changement(s)", when, len(changes)))
    last = None
    for where, label, old, new in changes:
        if where != last:
            term.line()
            term.line("  " + term.paint(where, "1;36"))
            last = where
        term.line("    " + term.paint(label, "1"))
        term.wrapped(old, 8, "      " + term.paint("− ", "31"), "31")
        term.wrapped(new, 8, "      " + term.paint("+ ", "32"), "32")
    return 0


def cmd_export(term: Terminal, data: dict, args) -> int:
    try:
        target = export.save(data, args.file)
    except ImportError as error:
        raise UsageError(_("Le PDF demande PySide6 ({0}) : utilisez AtlasPCMonitor.exe --pdf -o rapport.pdf.", error)) from error
    except OSError as error:
        raise UsageError(_("Impossible d'écrire {0} : {1}", args.file, error.strerror or error)) from error
    print(_("Rapport enregistré : {0}", target), file=sys.stderr)
    return 0


def cmd_sheet(term: Terminal, data: dict, args) -> int:
    info = fiche.FicheInfo(technician=args.technicien, client=args.client, reference=args.reference)
    target = Path(args.file).with_suffix(".html")
    try:
        target.write_text(fiche.to_html(data, info), encoding="utf-8")
    except OSError as error:
        raise UsageError(_("Impossible d'écrire {0} : {1}", target, error.strerror or error)) from error
    print(_("Fiche enregistrée : {0}", target), file=sys.stderr)
    return 0


def cmd_json(term: Terminal, data: dict, args) -> int:
    term.line(export.to_json(data))
    return 0


# ---------------------------------------------------------------------- arguments


def build_parser() -> argparse.ArgumentParser:
    # Options communes, acceptées avant comme après la commande.
    # Common options, accepted before as well as after the command.
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("-r", "--rapport", metavar=_("FICHIER"), default=argparse.SUPPRESS,
                        help=_("rapport JSON à afficher au lieu d'analyser ce poste (seul usage possible hors Windows)"))  # fmt: skip
    common.add_argument("--anonyme", "--partage", action="store_true", default=argparse.SUPPRESS,
                        help=_("masque nom du poste, numéros de série, MAC et IP"))  # fmt: skip
    common.add_argument("--lang", choices=sorted(i18n.LANGUAGES), default=argparse.SUPPRESS, help=_("langue de l'affichage"))
    common.add_argument("--no-color", "--sans-couleur", dest="no_color", action="store_true", default=argparse.SUPPRESS,
                        help=_("sans couleurs (aussi avec la variable NO_COLOR)"))  # fmt: skip

    parser = argparse.ArgumentParser(prog=PROG, parents=[common],
                                     description=_("Atlas PC Monitor en terminal : inventaire et diagnostic du poste."))  # fmt: skip
    parser.add_argument("--version", action="version", version=f"Atlas PC Monitor {__version__}")
    commands = parser.add_subparsers(dest="command", metavar=_("COMMANDE"))

    def add(name: str, aliases: list[str], help_text: str, handler) -> argparse.ArgumentParser:
        sub = commands.add_parser(name, aliases=aliases, parents=[common], help=help_text, description=help_text)
        sub.set_defaults(handler=handler)
        return sub

    add("summary", ["resume"], _("résumé : poste, constats, composants (par défaut)"), cmd_summary)
    sub = add("findings", ["constats"], _("tous les constats, avec leurs conseils"), cmd_findings)
    sub.add_argument("--fail-on", choices=["fix", "watch"],
                     help=_("code de sortie 3 s'il y a un constat à corriger (fix) ou à surveiller (watch)"))  # fmt: skip
    sub = add("show", ["page", "voir"], _("pages de détail : memoire, stockage… ou all"), cmd_show)
    sub.add_argument("pages", nargs="*", metavar=_("PAGE"))
    add("pages", [], _("liste des pages de détail"), cmd_pages)
    sub = add("search", ["chercher"], _("recherche dans toutes les pages"), cmd_search)
    sub.add_argument("words", nargs="+", metavar=_("MOT"))
    sub = add("compare", ["comparer"], _("ce qui a changé depuis un rapport JSON antérieur"), cmd_compare)
    sub.add_argument("before", metavar=_("ANCIEN.json"))
    sub = add("export", ["exporter"], _("enregistre le rapport (.pdf, .html, .json ou .txt)"), cmd_export)
    sub.add_argument("file", metavar=_("FICHIER"))
    sub = add("sheet", ["fiche"], _("fiche d'intervention HTML imprimable"), cmd_sheet)
    sub.add_argument("file", metavar=_("FICHIER.html"))
    sub.add_argument("--technicien", default="", help=_("nom du technicien sur la fiche"))
    sub.add_argument("--client", default="", help=_("nom du client sur la fiche"))
    sub.add_argument("--reference", default="", help=_("référence de l'intervention sur la fiche"))
    add("json", [], _("inventaire complet en JSON sur la sortie standard"), cmd_json)
    return parser


def _load(path: str) -> dict:
    try:
        return export.load(path)
    except (OSError, ValueError) as error:
        raise UsageError(_("Rapport illisible : {0} ({1})", path, error)) from error


def _inventory(args, scanner) -> dict:
    if getattr(args, "rapport", None):
        data = _load(args.rapport)
    else:
        if not collect.is_windows():
            raise UsageError(_("Hors Windows, ouvrez un rapport fait sous Windows : {0} -r poste.json", PROG))
        if sys.stderr and sys.stderr.isatty():
            print(_("Analyse du poste en cours…"), file=sys.stderr, flush=True)
        data = scanner()
    return privacy.anonymize(data) if getattr(args, "anonyme", False) else data


def main(argv: list[str] | None = None, scanner=collect.scan, stream=None) -> int:
    from .__main__ import requested_language

    argv = sys.argv[1:] if argv is None else argv
    i18n.set_language(requested_language(argv) or settings.preferred_language())
    args = build_parser().parse_args(argv)
    handler = getattr(args, "handler", cmd_summary)
    if stream is None and sys.stdout is None:
        return 2
    term = Terminal(stream or sys.stdout, color=False if getattr(args, "no_color", False) else None)
    try:
        data = None if handler is cmd_pages else _inventory(args, scanner)
        code = handler(term, data, args)
    except UsageError as error:
        print(str(error), file=sys.stderr)
        return 2
    except BrokenPipeError:  # sortie coupée (| head) — output cut short (| head)
        return 0
    # Sous Windows, un inventaire sans section « os » est un échec de collecte : code 1 pour les scripts.
    # On Windows, an inventory without an "os" section means the collection failed: exit code 1 for scripts.
    if data is not None and data.get("note") and "os" not in data and collect.is_windows() and not getattr(args, "rapport", None):
        return 1
    return code


if __name__ == "__main__":
    sys.exit(main())
