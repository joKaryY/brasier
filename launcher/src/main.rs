// Launcher de Brasier : nouveautés, mise à jour du jeu avec barre de progression,
// et bouton Jouer. Pas de console sous Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, FontFamily, RichText, Vec2};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "joKaryY/brasier";
const MANIFEST_URLS: &[&str] = &["https://github.com/joKaryY/brasier/releases/latest/download/version.json", "https://brasier-fps.netlify.app/pc/version.json"];
const GAME_EXE: &str = "Brasier.exe";
const LAUNCHER_EXE: &str = "BrasierLauncher.exe";
const PAGE: &str = "https://jokaryy.github.io/brasier/";

const INK: Color32 = Color32::from_rgb(0x0f, 0x0b, 0x12);
const EMBER: Color32 = Color32::from_rgb(0xff, 0x6a, 0x2b);
const GOLD: Color32 = Color32::from_rgb(0xff, 0xc4, 0x6b);
const BONE: Color32 = Color32::from_rgb(0xf4, 0xea, 0xe0);
const ASH: Color32 = Color32::from_rgb(0xa8, 0x98, 0x9f);
const FOE: Color32 = Color32::from_rgb(0xff, 0x3d, 0x6a);

// ------------------------------------------------------------ fichiers

/// Dossier d'installation (Windows : %LOCALAPPDATA%\Brasier), partagé avec le jeu.
fn install_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("BRASIER_INSTALL_DIR") {
        return PathBuf::from(d);
    }
    if let Some(d) = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows)) {
        return PathBuf::from(d).join("Brasier");
    }
    std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}

fn log(msg: &str) {
    let d = install_dir();
    let _ = std::fs::create_dir_all(&d);
    let p = d.join("brasier-maj.txt");
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let keep: String = old.lines().rev().take(200).collect::<Vec<_>>().into_iter().rev().map(|l| format!("{l}\n")).collect();
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let _ = std::fs::write(&p, format!("{keep}[{secs}] launcher v{VERSION} : {msg}\n"));
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // pas de fenêtre de console
    }
    cmd
}

/// Raccourcis « Brasier » (bureau et menu Démarrer) vers le launcher.
fn make_shortcuts(target: &Path, dir: &Path) {
    if !cfg!(windows) {
        return;
    }
    let t = target.display().to_string().replace('\'', "''");
    let d = dir.display().to_string().replace('\'', "''");
    let script = format!(
        "$w=New-Object -ComObject WScript.Shell;foreach($f in @([Environment]::GetFolderPath('Desktop'),[Environment]::GetFolderPath('Programs'))){{$s=$w.CreateShortcut((Join-Path $f 'Brasier.lnk'));$s.TargetPath='{t}';$s.WorkingDirectory='{d}';$s.IconLocation='{t},0';$s.Description='Brasier';$s.Save()}}"
    );
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script]);
    match hidden(&mut cmd).status() {
        Ok(s) if s.success() => {
            log("raccourcis créés vers le launcher");
            let _ = hidden(std::process::Command::new("ie4uinit.exe").arg("-show")).status();
        }
        Ok(s) => log(&format!("raccourcis : code {s}")),
        Err(e) => log(&format!("raccourcis impossibles : {e}")),
    }
}

/// Premier lancement (depuis Téléchargements…) : le launcher se copie dans le
/// dossier d'installation, crée les raccourcis et se relance depuis là.
/// Renvoie vrai si ce programme doit s'arrêter.
fn ensure_installed() -> bool {
    if std::env::var_os("BRASIER_NO_INSTALL").is_some() || !cfg!(windows) {
        return false;
    }
    let dir = install_dir();
    let Ok(me) = std::env::current_exe() else { return false };
    let target = dir.join(LAUNCHER_EXE);
    if same_file(&me, &target) {
        if std::fs::read_to_string(dir.join("launcher.ok")).unwrap_or_default().trim() != VERSION {
            make_shortcuts(&target, &dir);
            let _ = std::fs::write(dir.join("launcher.ok"), VERSION);
        }
        return false;
    }
    if std::fs::create_dir_all(&dir).is_err() || std::fs::copy(&me, &target).is_err() {
        // déjà ouvert depuis l'installation ? on passe quand même la main
        if !target.exists() {
            log("installation du launcher impossible");
            return false;
        }
    } else {
        log(&format!("launcher installé dans {}", target.display()));
        make_shortcuts(&target, &dir);
        let _ = std::fs::write(dir.join("launcher.ok"), VERSION);
    }
    std::process::Command::new(&target).current_dir(&dir).spawn().is_ok()
}

// ------------------------------------------------------------ réseau

#[derive(Deserialize, Clone, Debug)]
struct Asset {
    url: String,
    sha256: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize, Clone, Debug)]
struct LauncherAsset {
    version: String,
    url: String,
    sha256: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize, Clone, Debug)]
struct Manifest {
    version: String,
    windows: Option<Asset>,
    launcher: Option<LauncherAsset>,
}

#[derive(Clone, Debug)]
struct News {
    title: String,
    date: String,
    body: String,
}

fn parse_ver(v: &str) -> Vec<u32> {
    v.trim().trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect()
}
fn is_newer(remote: &str, local: &str) -> bool {
    parse_ver(remote) > parse_ver(local)
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(8))
        .timeout_read(std::time::Duration::from_secs(60))
        .user_agent(&format!("brasier-launcher/{VERSION}"))
        .build()
}

/// Lit une adresse (ou un fichier local `file://…`, pour les tests).
fn fetch_text(a: &ureq::Agent, url: &str) -> Result<String, String> {
    if let Some(p) = url.strip_prefix("file://") {
        return std::fs::read_to_string(p).map_err(|e| e.to_string());
    }
    a.get(url).call().map_err(|e| e.to_string())?.into_string().map_err(|e| e.to_string())
}

fn manifest(a: &ureq::Agent) -> Result<Manifest, String> {
    let urls: Vec<String> = match std::env::var("BRASIER_MANIFEST") {
        Ok(u) => vec![u],
        Err(_) => MANIFEST_URLS.iter().map(|s| s.to_string()).collect(),
    };
    let mut best: Option<Manifest> = None;
    let mut err = String::from("aucune réponse");
    for u in urls {
        match fetch_text(a, &u).and_then(|t| serde_json::from_str::<Manifest>(&t).map_err(|e| e.to_string())) {
            Ok(m) => {
                if best.as_ref().is_none_or(|b| is_newer(&m.version, &b.version)) {
                    best = Some(m);
                }
            }
            Err(e) => err = e,
        }
    }
    best.ok_or(err)
}

/// Télécharge et vérifie l'empreinte SHA-256, en donnant la progression.
fn download(a: &ureq::Agent, url: &str, sha: &str, size: u64, mut progress: impl FnMut(u64, u64)) -> Result<Vec<u8>, String> {
    let data = if let Some(p) = url.strip_prefix("file://") {
        let d = std::fs::read(p).map_err(|e| e.to_string())?;
        progress(d.len() as u64, d.len() as u64);
        d
    } else {
        let resp = a.get(url).call().map_err(|e| format!("téléchargement : {e}"))?;
        let total = resp.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(size);
        let mut r = resp.into_reader();
        let mut data = Vec::with_capacity(total as usize);
        let mut buf = vec![0u8; 128 * 1024];
        loop {
            let n = r.read(&mut buf).map_err(|e| format!("téléchargement : {e}"))?;
            if n == 0 {
                break;
            }
            data.extend_from_slice(&buf[..n]);
            progress(data.len() as u64, total);
        }
        data
    };
    let hex: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
    if !hex.eq_ignore_ascii_case(sha.trim()) {
        return Err("fichier abîmé pendant le téléchargement (empreinte incorrecte), réessaie".into());
    }
    Ok(data)
}

fn news(a: &ureq::Agent) -> Result<Vec<News>, String> {
    let url = std::env::var("BRASIER_NEWS").unwrap_or_else(|_| format!("https://api.github.com/repos/{REPO}/releases?per_page=8"));
    let t = fetch_text(a, &url)?;
    let v: serde_json::Value = serde_json::from_str(&t).map_err(|e| e.to_string())?;
    let arr = v.as_array().ok_or("réponse inattendue")?;
    Ok(arr
        .iter()
        .map(|r| {
            let title = r["name"].as_str().filter(|s| !s.is_empty()).or(r["tag_name"].as_str()).unwrap_or("").to_string();
            let date = r["published_at"].as_str().unwrap_or("").get(..10).map(fr_date).unwrap_or_default();
            let mut body = clean_md(r["body"].as_str().unwrap_or(""));
            // le titre est souvent répété en première ligne
            if body.lines().next().is_some_and(|l| l.trim().eq_ignore_ascii_case(title.trim())) {
                body = body.lines().skip(1).collect::<Vec<_>>().join("\n").trim().to_string();
            }
            News { title, date, body }
        })
        .collect())
}

fn fr_date(d: &str) -> String {
    const M: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
    let p: Vec<&str> = d.split('-').collect();
    match (p.first(), p.get(1).and_then(|m| m.parse::<usize>().ok()), p.get(2).and_then(|j| j.parse::<u32>().ok())) {
        (Some(y), Some(m), Some(j)) if (1..=12).contains(&m) => format!("{j} {} {y}", M[m - 1]),
        _ => d.to_string(),
    }
}

/// Markdown simple → texte lisible.
fn clean_md(s: &str) -> String {
    s.replace("\r", "")
        .lines()
        .map(|l| {
            let l = l.replace("**", "").replace('`', "").replace('→', "›");
            let t = l.trim_start();
            if let Some(r) = t.strip_prefix("- ").or(t.strip_prefix("* ")) {
                format!("•  {r}")
            } else {
                t.trim_start_matches('#').trim_start().to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

// ------------------------------------------------------------ travail en fond

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Checking,
    Downloading { what: String, done: u64, total: u64 },
    Ready { version: String, note: Option<String> },
    Error(String),
    /// Le launcher vient de se mettre à jour : il se relance.
    Restart,
}

#[derive(Default)]
struct Shared {
    phase: Option<Phase>,
    news: Option<Result<Vec<News>, String>>,
    busy: bool,
}

type Sh = Arc<Mutex<Shared>>;

fn set(sh: &Sh, ctx: &egui::Context, p: Phase) {
    sh.lock().unwrap().phase = Some(p);
    ctx.request_repaint();
}

fn game_version(dir: &Path) -> Option<String> {
    if !dir.join(GAME_EXE).exists() {
        return None;
    }
    std::fs::read_to_string(dir.join("version.txt")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn check(sh: Sh, ctx: egui::Context, repair: bool) {
    {
        let mut g = sh.lock().unwrap();
        if g.busy {
            return;
        }
        g.busy = true;
    }
    std::thread::spawn(move || {
        let r = check_inner(&sh, &ctx, repair);
        let dir = install_dir();
        let p = match r {
            Ok(p) => p,
            Err(e) => {
                log(&format!("échec : {e}"));
                match game_version(&dir) {
                    // hors ligne : on peut quand même jouer à la version installée
                    Some(v) if !repair => Phase::Ready { version: v, note: Some("Hors ligne : version installée".into()) },
                    _ => Phase::Error(e),
                }
            }
        };
        sh.lock().unwrap().busy = false;
        set(&sh, &ctx, p);
    });
}

fn check_inner(sh: &Sh, ctx: &egui::Context, repair: bool) -> Result<Phase, String> {
    set(sh, ctx, Phase::Checking);
    let a = agent();
    let dir = install_dir();
    let m = manifest(&a).map_err(|e| format!("pas de connexion au serveur de mises à jour ({e})"))?;
    // 1. le launcher lui-même
    if let Some(l) = &m.launcher {
        let me = std::env::current_exe().map_err(|e| e.to_string())?;
        if is_newer(&l.version, VERSION) && same_file(&me, &dir.join(LAUNCHER_EXE)) {
            let what = format!("Mise à jour du launcher ({})", l.version);
            let data = download(&a, &l.url, &l.sha256, l.size, |d, t| set(sh, ctx, Phase::Downloading { what: what.clone(), done: d, total: t }))?;
            let tmp = me.with_extension("new");
            std::fs::write(&tmp, &data).map_err(|e| format!("écriture : {e}"))?;
            let r = self_replace::self_replace(&tmp).map_err(|e| format!("remplacement du launcher : {e}"));
            let _ = std::fs::remove_file(&tmp);
            r?;
            log(&format!("launcher mis à jour vers {}", l.version));
            return Ok(Phase::Restart);
        }
    }
    // 2. le jeu
    let local = game_version(&dir);
    let need = repair || local.as_ref().is_none_or(|v| is_newer(&m.version, v));
    if need {
        let asset = m.windows.clone().ok_or("aucun fichier de jeu pour Windows")?;
        let what = if local.is_none() || repair { format!("Téléchargement du jeu ({})", m.version) } else { format!("Mise à jour {} → {}", local.clone().unwrap_or_default(), m.version) };
        let data = download(&a, &asset.url, &asset.sha256, asset.size, |d, t| set(sh, ctx, Phase::Downloading { what: what.clone(), done: d, total: t }))?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let game = dir.join(GAME_EXE);
        let tmp = dir.join("Brasier.exe.new");
        std::fs::write(&tmp, &data).map_err(|e| format!("écriture : {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
        }
        if std::fs::rename(&tmp, &game).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return Err("le jeu est encore ouvert : ferme-le puis réessaie".into());
        }
        let _ = std::fs::write(dir.join("version.txt"), &m.version);
        log(&format!("jeu installé : {}", m.version));
    }
    Ok(Phase::Ready { version: m.version.clone(), note: None })
}

fn load_news(sh: Sh, ctx: egui::Context) {
    std::thread::spawn(move || {
        let n = news(&agent());
        sh.lock().unwrap().news = Some(n);
        ctx.request_repaint();
    });
}

// ------------------------------------------------------------ interface

struct Ember {
    x: f32,
    y: f32,
    v: f32,
    r: f32,
    ph: f32,
}

struct App {
    sh: Sh,
    logo: egui::TextureHandle,
    shot: egui::TextureHandle,
    embers: Vec<Ember>,
    t: f32,
    launched: bool,
}

fn mk_embers(n: usize) -> Vec<Ember> {
    let mut s = 0x2545_f491u32;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s % 10_000) as f32 / 10_000.0
    };
    (0..n).map(|_| Ember { x: rnd(), y: rnd(), v: 0.02 + rnd() * 0.06, r: 0.8 + rnd() * 2.0, ph: rnd() * 6.3 }).collect()
}

fn fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("titre".into(), Arc::new(egui::FontData::from_static(include_bytes!("../../assets/ChakraPetch-Bold.ttf"))));
    f.font_data.insert("texte".into(), Arc::new(egui::FontData::from_static(include_bytes!("../../assets/Barlow-Medium.ttf"))));
    f.font_data.insert("gras".into(), Arc::new(egui::FontData::from_static(include_bytes!("../../assets/Barlow-SemiBold.ttf"))));
    f.families.insert(FontFamily::Name("titre".into()), vec!["titre".into(), "texte".into()]);
    f.families.insert(FontFamily::Name("gras".into()), vec!["gras".into(), "texte".into()]);
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "texte".into());
    ctx.set_fonts(f);
}

fn titre(s: &str, size: f32, c: Color32) -> RichText {
    RichText::new(s).family(FontFamily::Name("titre".into())).size(size).color(c)
}
fn gras(s: &str, size: f32, c: Color32) -> RichText {
    RichText::new(s).family(FontFamily::Name("gras".into())).size(size).color(c)
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        fonts(&cc.egui_ctx);
        let img = image::load_from_memory(include_bytes!("../../assets/logo/logo256.png")).expect("logo").to_rgba8();
        let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
        let logo = cc.egui_ctx.load_texture("logo", ci, egui::TextureOptions::LINEAR);
        let img = image::load_from_memory(include_bytes!("../apercu.png")).expect("aperçu").to_rgba8();
        let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
        let shot = cc.egui_ctx.load_texture("apercu", ci, egui::TextureOptions::LINEAR);
        let sh: Sh = Arc::default();
        check(sh.clone(), cc.egui_ctx.clone(), false);
        load_news(sh.clone(), cc.egui_ctx.clone());
        App { sh, logo, shot, embers: mk_embers(70), t: 0.0, launched: false }
    }

    fn play(&mut self, ctx: &egui::Context) {
        let dir = install_dir();
        let mut cmd = std::process::Command::new(dir.join(GAME_EXE));
        cmd.current_dir(&dir).env("BRASIER_FROM_LAUNCHER", "1");
        match cmd.spawn() {
            Ok(_) => {
                log("jeu lancé");
                self.launched = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(e) => set(&self.sh, ctx, Phase::Error(format!("impossible de lancer le jeu : {e}"))),
        }
    }

    fn background(&mut self, ui: &egui::Ui, dt: f32) {
        let r = ui.max_rect();
        let p = ui.painter();
        // dégradé : nuit violette en haut, braise en bas
        let mut mesh = egui::Mesh::default();
        let top = Color32::from_rgb(0x1a, 0x10, 0x22);
        let mid = INK;
        let bot = Color32::from_rgb(0x3a, 0x16, 0x0c);
        let ys = [r.top(), r.top() + r.height() * 0.55, r.bottom()];
        let cs = [top, mid, bot];
        for (k, (y, c)) in ys.iter().zip(cs).enumerate() {
            mesh.colored_vertex(egui::pos2(r.left(), *y), c);
            mesh.colored_vertex(egui::pos2(r.right(), *y), c);
            if k > 0 {
                let b = (k as u32 - 1) * 2;
                mesh.add_triangle(b, b + 1, b + 2);
                mesh.add_triangle(b + 1, b + 3, b + 2);
            }
        }
        p.add(mesh);
        // braises qui montent
        for e in &mut self.embers {
            e.y -= e.v * dt;
            if e.y < -0.02 {
                e.y = 1.02;
            }
            let x = r.left() + (e.x + (self.t * 0.6 + e.ph).sin() * 0.01) * r.width();
            let y = r.top() + e.y * r.height();
            let a = ((1.0 - e.y) * 0.6 + 0.2).min(1.0) * (0.6 + 0.4 * (self.t * 3.0 + e.ph).sin().abs());
            let c = if e.ph > 3.0 { EMBER } else { GOLD };
            p.circle_filled(egui::pos2(x, y), e.r, c.gamma_multiply(a * 0.8));
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        self.t += dt;
        let (phase, news, busy) = {
            let g = self.sh.lock().unwrap();
            (g.phase.clone(), g.news.clone(), g.busy)
        };
        if phase == Some(Phase::Restart) {
            if let Ok(me) = std::env::current_exe() {
                let _ = std::process::Command::new(me).current_dir(install_dir()).spawn();
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // Entrée = Jouer
        let ready = matches!(phase, Some(Phase::Ready { .. }));
        if ready && ctx.input(|i| i.key_pressed(egui::Key::Enter)) && !self.launched {
            self.play(ctx);
        }
        egui::CentralPanel::default().frame(egui::Frame::default().fill(INK)).show(ctx, |ui| {
            self.background(ui, dt);
            let full = ui.max_rect();
            let left = egui::Rect::from_min_size(full.min + Vec2::new(36.0, 30.0), Vec2::new(330.0, full.height() - 60.0));
            let right = egui::Rect::from_min_max(egui::pos2(left.right() + 30.0, full.top() + 30.0), full.max - Vec2::new(30.0, 30.0));

            // ---------------- colonne de gauche
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left), |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new((self.logo.id(), Vec2::splat(74.0))));
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        ui.label(titre("FPS D'ARÈNE", 13.0, EMBER));
                        ui.label(titre("BRASIER", 50.0, GOLD));
                    });
                });
                ui.add_space(26.0);
                // état
                let (line1, line2, color): (String, String, Color32) = match &phase {
                    None | Some(Phase::Checking) => ("Recherche de mises à jour…".into(), String::new(), BONE),
                    Some(Phase::Downloading { what, done, total }) => {
                        let mo = |b: u64| b as f32 / 1_048_576.0;
                        (what.clone(), if *total > 0 { format!("{:.0} / {:.0} Mo", mo(*done), mo(*total)) } else { format!("{:.0} Mo", mo(*done)) }, BONE)
                    }
                    Some(Phase::Ready { version, note }) => (format!("Prêt à jouer · version {version}"), note.clone().unwrap_or_else(|| "Le jeu est à jour.".into()), BONE),
                    Some(Phase::Error(e)) => ("Problème".into(), e.clone(), FOE),
                    Some(Phase::Restart) => ("Redémarrage du launcher…".into(), String::new(), BONE),
                };
                ui.label(gras(&line1, 17.0, color));
                if !line2.is_empty() {
                    ui.label(RichText::new(line2).size(14.0).color(ASH));
                }
                ui.add_space(10.0);
                let frac = match &phase {
                    Some(Phase::Downloading { done, total, .. }) if *total > 0 => Some(*done as f32 / *total as f32),
                    Some(Phase::Ready { .. }) => Some(1.0),
                    _ => None,
                };
                let (bar, _) = ui.allocate_exact_size(Vec2::new(left.width(), 8.0), egui::Sense::hover());
                ui.painter().rect_filled(bar, 0.0, Color32::from_white_alpha(28));
                match frac {
                    Some(f) => {
                        let mut b = bar;
                        b.set_width(bar.width() * f.clamp(0.0, 1.0));
                        ui.painter().rect_filled(b, 0.0, EMBER);
                    }
                    None => {
                        // barre qui défile pendant la recherche
                        let w = bar.width() * 0.3;
                        let x = bar.left() + ((self.t * 0.8).fract() * (bar.width() + w)) - w;
                        let b = egui::Rect::from_min_max(egui::pos2(x.max(bar.left()), bar.top()), egui::pos2((x + w).min(bar.right()), bar.bottom()));
                        ui.painter().rect_filled(b, 0.0, EMBER.gamma_multiply(0.8));
                    }
                }

                ui.add_space(22.0);
                let (ir, _) = ui.allocate_exact_size(Vec2::new(left.width(), left.width() * 320.0 / 660.0), egui::Sense::hover());
                egui::Image::new((self.shot.id(), ir.size())).corner_radius(3.0).paint_at(ui, ir);
                ui.painter().rect_stroke(ir, 3.0, egui::Stroke::new(1.0_f32, Color32::from_white_alpha(30)), egui::StrokeKind::Inside);
                // bouton Jouer, en bas
                let bottom = left.bottom() - 130.0;
                let y = ui.cursor().top();
                if bottom > y {
                    ui.add_space(bottom - y);
                }
                let label = if ready { "JOUER" } else if matches!(phase, Some(Phase::Error(_))) { "RÉESSAYER" } else { "PATIENTE…" };
                let enabled = ready || matches!(phase, Some(Phase::Error(_)));
                let fill = if enabled { EMBER } else { Color32::from_rgb(0x4a, 0x30, 0x2a) };
                let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
                let (br, resp) = ui.allocate_exact_size(Vec2::new(left.width(), 66.0), sense);
                let fill = if enabled && resp.hovered() { Color32::from_rgb(0xff, 0x80, 0x45) } else { fill };
                ui.painter().rect_filled(br, 2.0, fill);
                ui.painter().text(br.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::new(30.0, FontFamily::Name("titre".into())), INK);
                let resp = resp.on_hover_cursor(if enabled { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default });
                if resp.clicked() {
                    if ready {
                        self.play(ctx);
                    } else {
                        check(self.sh.clone(), ctx.clone(), false);
                    }
                }
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    let link = |ui: &mut egui::Ui, s: &str| ui.add(egui::Label::new(RichText::new(s).size(14.0).color(ASH).underline()).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
                    if link(ui, "Réparer le jeu") && !busy {
                        check(self.sh.clone(), ctx.clone(), true);
                    }
                    ui.label(RichText::new("·").color(ASH));
                    if link(ui, "Ouvrir le dossier") {
                        let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(install_dir()).spawn();
                    }
                    ui.label(RichText::new("·").color(ASH));
                    if link(ui, "Page du jeu") {
                        ctx.open_url(egui::OpenUrl::new_tab(PAGE));
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Launcher {VERSION}")).size(12.0).color(ASH.gamma_multiply(0.7)));
            });

            // ---------------- nouveautés à droite
            ui.painter().rect_filled(right, 4.0, Color32::from_rgba_unmultiplied(10, 6, 12, 190));
            ui.painter().rect_stroke(right, 4.0, egui::Stroke::new(1.0_f32, Color32::from_white_alpha(22)), egui::StrokeKind::Inside);
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right.shrink(22.0)), |ui| {
                ui.label(titre("NOUVEAUTÉS", 20.0, GOLD));
                ui.add_space(8.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match &news {
                        None => {
                            ui.label(RichText::new("Chargement…").size(15.0).color(ASH));
                        }
                        Some(Err(_)) => {
                            ui.label(RichText::new("Impossible de charger les nouveautés pour le moment.").size(15.0).color(ASH));
                        }
                        Some(Ok(list)) if list.is_empty() => {
                            ui.label(RichText::new("Pas encore de nouveautés.").size(15.0).color(ASH));
                        }
                        Some(Ok(list)) => {
                            for (k, n) in list.iter().enumerate() {
                                if k > 0 {
                                    ui.add_space(10.0);
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
                                    ui.painter().rect_filled(r, 0.0, Color32::from_white_alpha(20));
                                    ui.add_space(10.0);
                                }
                                ui.horizontal(|ui| {
                                    ui.label(titre(&n.title.to_uppercase(), 17.0, if k == 0 { EMBER } else { BONE }));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(RichText::new(&n.date).size(13.0).color(ASH));
                                    });
                                });
                                ui.add_space(4.0);
                                ui.label(RichText::new(&n.body).size(15.0).color(BONE.gamma_multiply(0.9)));
                            }
                        }
                    }
                });
            });
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
}

fn main() -> eframe::Result {
    if ensure_installed() {
        return Ok(());
    }
    let img = image::load_from_memory(include_bytes!("../../assets/logo/logo64.png")).expect("icône").to_rgba8();
    let icon = egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() };
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Brasier").with_inner_size([940.0, 580.0]).with_resizable(false).with_icon(icon),
        centered: true,
        ..Default::default()
    };
    eframe::run_native("Brasier", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_et_texte() {
        assert!(is_newer("0.5.0", "0.4.1"));
        assert!(!is_newer("0.4.1", "0.4.1"));
        assert!(is_newer("v1.0.1", "1.0.0"));
        assert_eq!(fr_date("2026-12-02"), "2 décembre 2026");
        assert_eq!(clean_md("**Titre**\n- un\n* deux\n## Sous"), "Titre\n•  un\n•  deux\nSous");
    }

    #[test]
    fn installe_et_met_a_jour_le_jeu() {
        let tmp = std::env::temp_dir().join(format!("brasier-launcher-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("srv")).unwrap();
        let game = b"faux jeu 0.5.0".to_vec();
        let sha: String = Sha256::digest(&game).iter().map(|b| format!("{b:02x}")).collect();
        std::fs::write(tmp.join("srv/Brasier-Jeu.exe"), &game).unwrap();
        let m = serde_json::json!({"version": "0.5.0", "windows": {"url": format!("file://{}", tmp.join("srv/Brasier-Jeu.exe").display()), "sha256": sha, "size": game.len()}});
        std::fs::write(tmp.join("srv/version.json"), m.to_string()).unwrap();
        std::env::set_var("BRASIER_MANIFEST", format!("file://{}", tmp.join("srv/version.json").display()));
        std::env::set_var("BRASIER_INSTALL_DIR", tmp.join("inst"));
        let sh: Sh = Arc::default();
        let ctx = egui::Context::default();
        let p = check_inner(&sh, &ctx, false).unwrap();
        assert_eq!(p, Phase::Ready { version: "0.5.0".into(), note: None });
        assert_eq!(std::fs::read(tmp.join("inst").join(GAME_EXE)).unwrap(), game);
        assert_eq!(game_version(&tmp.join("inst")).as_deref(), Some("0.5.0"));
        // déjà à jour : rien n'est retéléchargé
        std::fs::write(tmp.join("inst").join(GAME_EXE), b"modifie").unwrap();
        check_inner(&sh, &ctx, false).unwrap();
        assert_eq!(std::fs::read(tmp.join("inst").join(GAME_EXE)).unwrap(), b"modifie");
        // réparer : retéléchargé
        check_inner(&sh, &ctx, true).unwrap();
        assert_eq!(std::fs::read(tmp.join("inst").join(GAME_EXE)).unwrap(), game);
        // fichier abîmé : refusé
        std::fs::write(tmp.join("srv/Brasier-Jeu.exe"), b"pirate").unwrap();
        assert!(check_inner(&sh, &ctx, true).is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
