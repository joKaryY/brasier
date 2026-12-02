#!/usr/bin/env python3
"""Publie une nouvelle version de Brasier PC.

1. augmenter `version` dans Cargo.toml (et écrire les nouveautés dans NOTES.md) ;
2. valider (commit) et pousser les changements sur GitHub ;
3. lancer `python3 scripts/release.py` : il crée l'étiquette vX.Y.Z et la pousse.

GitHub compile alors le jeu (.github/workflows/publier.yml) et crée la Release avec
Brasier.exe et version.json. Les jeux installés lisent
https://github.com/joKaryY/brasier/releases/latest/download/version.json au lancement
et se mettent à jour tout seuls.
"""
import os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
version = re.search(r'^version\s*=\s*"([^"]+)"', open(os.path.join(ROOT, "Cargo.toml")).read(), re.M).group(1)
tag = f"v{version}"
git = lambda *a: subprocess.run(["git", "-C", ROOT, *a], check=True, capture_output=True, text=True).stdout
if git("status", "--porcelain").strip():
    sys.exit("Des changements ne sont pas validés : faites un commit d'abord.")
if tag in git("tag", "--list", tag).split():
    sys.exit(f"L'étiquette {tag} existe déjà : augmentez la version dans Cargo.toml.")
git("push", "origin", "HEAD")
git("tag", "-a", tag, "-m", f"Brasier {version}")
git("push", "origin", tag)
print(f"{tag} envoyée. Suivi de la compilation : https://github.com/joKaryY/brasier/actions")
print("Lien de téléchargement : https://github.com/joKaryY/brasier/releases/latest/download/Brasier.exe")
