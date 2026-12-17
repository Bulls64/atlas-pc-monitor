"""Atlas PC Monitor en terminal : lanceur de la version console (tout le code est dans le paquet « atlas »).

    python atlas_cli.py             résumé du poste
    python atlas_cli.py --help      toutes les commandes

Atlas PC Monitor in the terminal: launcher of the console version (all the code lives in the "atlas" package).

    python atlas_cli.py             summary of the computer
    python atlas_cli.py --help      all the commands
"""

import sys

from atlas.cli import main

if __name__ == "__main__":
    sys.exit(main())
