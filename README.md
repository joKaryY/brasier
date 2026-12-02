# Brasier PC (Rust + Bevy)

Réécriture en Rust du FPS d'arène Brasier, en version PC téléchargeable.

- Page de téléchargement : https://brasier-fps.netlify.app/pc/
- Moteur : Bevy 0.16. Un seul exécutable : cartes, modèles, textures, polices
  (Chakra Petch et Barlow, licence OFL) et sons sont intégrés.

## Version 0.2

- Les 3 cartes du jeu web (Le Cratère, Le Glacier, La Station), exportées
  directement du jeu web en glTF : mêmes formes, textures et décors.
- Les règles du jeu web reprises telles quelles (`assets/web/meta.json`) :
  3 personnages (Pyromane, Givre, Ninja) avec pouvoir et ultime, ruée,
  bouclier, coup de poing, 4 armes (pistolet, fusil à pompe, sniper,
  lance-grenades), plaques de saut, soins, lave, vide, caisses cassables.
- Bots avec la même intelligence (navigation A*, esquive, pouvoirs).
- Modes : Duel (manches), Chacun pour soi, 2 contre 2.
- Menu, HUD et écran de fin dans le style du jeu web.
- Sons et musique synthétisés comme dans le jeu web.

Pas encore : jeu en ligne, autres modes, progression, réglages.

## Launcher (0.5)

`launcher/` : petit programme Rust (egui) d'environ 7 Mo, publié comme `Brasier.exe` (le
fichier à partager). Au premier lancement il s'installe dans `%LOCALAPPDATA%\Brasier`
(`BrasierLauncher.exe`) et crée les raccourcis « Brasier ». Ensuite il affiche les nouveautés
(notes des Releases GitHub), se met à jour lui-même, télécharge ou met à jour le jeu
(`Brasier-Jeu.exe` → `Brasier.exe`) avec une barre de progression, et lance le jeu avec
`BRASIER_FROM_LAUNCHER=1` (le jeu ne fait alors plus sa propre mise à jour). Les anciennes
installations reçoivent le launcher automatiquement à la mise à jour du jeu.
Tests : `cargo test -p brasier-launcher`. Variables : `BRASIER_MANIFEST`, `BRASIER_NEWS`
(acceptent `file://`), `BRASIER_INSTALL_DIR`, `BRASIER_NO_INSTALL`.

## Parties en ligne (0.4)

Onglet « En ligne » du menu Jouer : l'hôte clique sur « Créer une partie » et reçoit un
code de 4 caractères ; ses amis le tapent pour rejoindre (4 joueurs au plus, tous les modes
sauf l'entraînement).

- En réseau local, le jeu trouve l'hôte par diffusion UDP (port 47777).
- Par internet, les deux PC s'échangent leurs adresses via le serveur de rendez-vous public
  de PeerJS (`wss://0.peerjs.com`, le même que la version web), puis se parlent directement
  en UDP après un perçage de NAT (STUN Google). Pas de serveur à payer.
- Chaque joueur gère son personnage (déplacements, tirs) ; le tireur envoie les dégâts à sa
  victime. L'hôte décide des manches, drapeaux, colline et fin de partie.
- Code : `src/net.rs` (transport, code, rendez-vous), `src/online.rs` (salon et messages).
- Tests : `cargo test -- --test-threads=1` (réseau local, faux serveur de rendez-vous,
  parties simulées hôte/invité). Variables de test : `BRASIER_NET=host|hostonly|join`,
  `BRASIER_CODE`, `BRASIER_SIGNAL` (autre serveur de rendez-vous), `BRASIER_NO_LAN`.

## Organisation du code

| Fichier | Rôle |
| --- | --- |
| `src/data.rs` | lecture de `meta.json` (cartes, règles) |
| `src/phys.rs` | collisions, rayons, navigation des bots |
| `src/game.rs` | simulation : combattants, armes, projectiles, parties |
| `src/bots.rs` | intelligence des bots (+ tests de parties complètes) |
| `src/stage.rs` | décor : carte glTF, ciel, lumières, halos, particules |
| `src/play.rs` | commandes, caméra, modèles animés, arme en main |
| `src/fx.rs` | effets visuels |
| `src/hud.rs`, `src/menu.rs` | interface |
| `src/sound.rs` | synthèse des sons et de la musique |
| `src/update.rs` | mise à jour automatique |
| `tools/export_web.js` | exporte cartes et modèles depuis le jeu web |

## Mise à jour automatique

Au lancement, le jeu lit `https://github.com/joKaryY/brasier/releases/latest/download/version.json`.
Si la version est plus récente, il télécharge le nouvel exécutable, vérifie son
empreinte SHA-256, remplace son propre fichier puis redémarre (tout de suite au
menu, ou avec F5 en partie). En cas de plantage, l'erreur est écrite dans
`brasier-erreur.txt` à côté du jeu.

## Publier une nouvelle version

1. Augmenter `version` dans `Cargo.toml` et décrire les nouveautés dans `NOTES.md`.
2. Valider et pousser sur GitHub.
3. Dès que la nouvelle version arrive sur `main`, GitHub compile le jeu (`.github/workflows/publier.yml`) et crée la Release avec
`Brasier.exe` et `version.json`. Lien de téléchargement fixe :
https://github.com/joKaryY/brasier/releases/latest/download/Brasier.exe
Page de téléchargement (GitHub Pages, dossier `docs/`) : https://jokaryy.github.io/brasier/

## Réexporter depuis le jeu web

```bash
node tools/export_web.js <dossier du jeu web servi en local> assets/web
```

## Développement

```bash
cargo run
cargo test --release
BRASIER_TEST=1 BRASIER_AUTOPLAY=ffa,cratere,pyro BRASIER_BOTPLAYER=1 BRASIER_SHOT=shot.png cargo run
```

Compilation Windows depuis Linux : `rustup target add x86_64-pc-windows-gnu`,
paquet `gcc-mingw-w64-x86-64`, puis
`cargo build --release --target x86_64-pc-windows-gnu`.
