#!/usr/bin/env python3
"""Publie une nouvelle version de Brasier PC sur GitHub (gratuit, téléchargements illimités).

1. compile le jeu pour Windows en mode release ;
2. crée la version vX.Y.Z dans les « Releases » du dépôt joKaryY/brasier ;
3. y envoie Brasier.exe et version.json (version + adresse + empreinte SHA-256).

Les jeux installés lisent
    https://github.com/joKaryY/brasier/releases/latest/download/version.json
au lancement et se mettent à jour tout seuls. Pour publier : augmenter `version`
dans Cargo.toml puis lancer
    python3 scripts/release.py
Variables : GITHUB_TOKEN (jeton, sinon celui du proxy), NO_BUILD=1, NOTES="texte".
Le dossier du site Netlify (SITE_DIR) reçoit aussi un pc/version.json qui pointe vers
GitHub, pour les anciennes versions du jeu qui interrogent encore Netlify.
"""
import hashlib, json, os, re, subprocess, sys, time, urllib.error, urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = "joKaryY/brasier"
API = f"https://api.github.com/repos/{REPO}"
SITE = os.environ.get("SITE_DIR", os.path.join(os.path.dirname(ROOT), "brasier-site"))

version = re.search(r'^version\s*=\s*"([^"]+)"', open(os.path.join(ROOT, "Cargo.toml")).read(), re.M).group(1)
tag = f"v{version}"
print("version", version)
triple = "x86_64-pc-windows-gnu"
if not os.environ.get("NO_BUILD"):
    subprocess.run(["cargo", "build", "--release", "--target", triple], cwd=ROOT, check=True)
exe = open(os.path.join(ROOT, "target", triple, "release", "brasier.exe"), "rb").read()
manifest = {
    "version": version,
    "date": time.strftime("%Y-%m-%d"),
    "windows": {
        "url": f"https://github.com/{REPO}/releases/download/{tag}/Brasier.exe",
        "sha256": hashlib.sha256(exe).hexdigest(),
        "size": len(exe),
    },
}
mjson = json.dumps(manifest, indent=2).encode()
print(f"  Brasier.exe : {len(exe) / 1e6:.1f} Mo")

headers = {"Accept": "application/vnd.github+json", "User-Agent": "brasier-release"}
if os.environ.get("GITHUB_TOKEN"):
    headers["Authorization"] = "Bearer " + os.environ["GITHUB_TOKEN"]


def call(method, url, body=None, ctype="application/json"):
    req = urllib.request.Request(url, data=body, method=method, headers={**headers, "Content-Type": ctype})
    try:
        with urllib.request.urlopen(req, timeout=900) as r:
            return json.loads(r.read() or b"{}")
    except urllib.error.HTTPError as e:
        print("erreur GitHub", e.code, e.read()[:500].decode("utf-8", "replace"))
        raise


# la version existe déjà ? on la réutilise (et on remplace ses fichiers)
try:
    rel = call("GET", f"{API}/releases/tags/{tag}")
except urllib.error.HTTPError as e:
    if e.code != 404:
        raise
    notes = os.environ.get("NOTES", f"Brasier {version}. Télécharge Brasier.exe et lance-le : il s'installe et se met ensuite à jour tout seul.")
    rel = call("POST", f"{API}/releases", json.dumps({"tag_name": tag, "name": f"Brasier {version}", "body": notes, "make_latest": "true"}).encode())
print("release", rel["html_url"])
for a in rel.get("assets", []):
    if a["name"] in ("Brasier.exe", "version.json"):
        call("DELETE", f"{API}/releases/assets/{a['id']}")
up = rel["upload_url"].split("{")[0]
for name, data, ctype in (("Brasier.exe", exe, "application/octet-stream"), ("version.json", mjson, "application/json")):
    for attempt in range(4):
        try:
            call("POST", f"{up}?name={name}", data, ctype)
            print("  envoyé", name)
            break
        except Exception as e:
            print("  nouvel essai", name, e)
            time.sleep(2 ** attempt)
    else:
        sys.exit(f"échec de l'envoi de {name}")

# relais pour les anciennes versions qui lisent encore Netlify
pc = os.path.join(SITE, "pc")
if os.path.isdir(pc):
    for f in os.listdir(pc):
        if f.lower().startswith("brasier") and f.endswith(".exe"):
            os.remove(os.path.join(pc, f))
    open(os.path.join(pc, "version.json"), "wb").write(mjson)
print("Lien de téléchargement : https://github.com/" + REPO + "/releases/latest/download/Brasier.exe")
