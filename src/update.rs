//! Mise à jour automatique : au lancement, le jeu lit un petit fichier
//! version.json sur le site. Si une version plus récente existe, il télécharge
//! le nouvel exécutable, vérifie son empreinte SHA-256, remplace le fichier du
//! jeu sur le disque, puis redémarre (ou attend que le joueur le demande).

use bevy::prelude::*;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::sync::{Arc, Mutex};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Où le jeu cherche ses mises à jour (GitHub d'abord, Netlify en secours).
const MANIFEST_URLS: &[&str] = &["https://github.com/joKaryY/brasier/releases/latest/download/version.json", "https://brasier-fps.netlify.app/pc/version.json"];

#[derive(Clone, Debug, PartialEq)]
pub enum UpStatus {
    Checking,
    UpToDate,
    Downloading(u32),
    /// Le nouvel exécutable est en place : un redémarrage suffit.
    Ready(String),
    Failed(String),
    Disabled,
}

#[derive(Resource, Clone)]
pub struct Updater(pub Arc<Mutex<UpStatus>>);

impl Updater {
    pub fn get(&self) -> UpStatus {
        self.0.lock().map(|s| s.clone()).unwrap_or(UpStatus::Disabled)
    }
}

#[derive(Deserialize)]
struct Manifest {
    version: String,
    windows: Option<Asset>,
    linux: Option<Asset>,
    launcher: Option<LauncherAsset>,
}

#[derive(Deserialize)]
struct LauncherAsset {
    url: String,
    sha256: String,
}

/// Nom du launcher dans le dossier d'installation.
pub const LAUNCHER_EXE: &str = "BrasierLauncher.exe";

/// Le jeu a-t-il été ouvert par le launcher (qui s'occupe alors des mises à jour) ?
pub fn from_launcher() -> bool {
    std::env::var_os("BRASIER_FROM_LAUNCHER").is_some()
}

#[derive(Deserialize)]
struct Asset {
    url: String,
    sha256: String,
}

fn parse(v: &str) -> Vec<u32> {
    v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    parse(remote) > parse(local)
}

/// Dossier d'installation (Windows : %LOCALAPPDATA%\\Brasier).
pub fn install_dir() -> Option<std::path::PathBuf> {
    if let Some(d) = std::env::var_os("BRASIER_INSTALL_DIR") {
        return Some(std::path::PathBuf::from(d));
    }
    if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(|d| std::path::PathBuf::from(d).join("Brasier"))
    } else {
        None
    }
}

/// Journal des mises à jour (pour comprendre un échec).
pub fn log(msg: &str) {
    let dir = install_dir().or_else(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())));
    if let Some(d) = dir {
        let _ = std::fs::create_dir_all(&d);
        let p = d.join("brasier-maj.txt");
        // on garde le journal court
        let old = std::fs::read_to_string(&p).unwrap_or_default();
        let keep: String = old.lines().rev().take(200).collect::<Vec<_>>().into_iter().rev().map(|l| format!("{l}\n")).collect();
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = std::fs::write(&p, format!("{keep}[{secs}] v{VERSION} : {msg}\n"));
    }
}

/// Premier lancement sous Windows : le jeu se copie dans son dossier
/// d'installation, crée les raccourcis « Brasier » (bureau et menu Démarrer),
/// puis se relance depuis là. Ensuite, c'est toujours cette copie qui se met à
/// jour. Renvoie vrai si le programme doit s'arrêter (la copie installée a pris le relais).
pub fn ensure_installed() -> bool {
    let Some(dir) = install_dir() else { return false };
    if std::env::var_os("BRASIER_NO_INSTALL").is_some() || from_launcher() {
        return false;
    }
    let Ok(me) = std::env::current_exe() else { return false };
    let target = dir.join("Brasier.exe");
    let same = |a: &std::path::Path, b: &std::path::Path| match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    };
    let ver_file = dir.join("version.txt");
    if same(&me, &target) {
        // on tourne déjà depuis l'installation : on note la version et on vérifie les raccourcis
        let _ = std::fs::write(&ver_file, VERSION);
        // raccourcis recréés à chaque nouvelle version (icône toujours à jour)
        let done = std::fs::read_to_string(dir.join("raccourcis.ok")).unwrap_or_default();
        if done.trim() != VERSION {
            make_shortcuts(&target, &dir);
        }
        return false;
    }
    // lancé depuis un autre endroit (Téléchargements…)
    let installed = std::fs::read_to_string(&ver_file).ok().filter(|_| target.exists());
    let replace = match &installed {
        Some(v) => is_newer(VERSION, v.trim()),
        None => true,
    };
    if replace {
        if std::fs::create_dir_all(&dir).is_err() || std::fs::copy(&me, &target).is_err() {
            log("installation impossible, le jeu tourne depuis son emplacement actuel");
            return false;
        }
        let _ = std::fs::write(&ver_file, VERSION);
        log(&format!("installé dans {}", target.display()));
        make_shortcuts(&target, &dir);
    }
    match std::process::Command::new(&target).current_dir(&dir).spawn() {
        Ok(_) => true,
        Err(e) => {
            log(&format!("lancement de la copie installée impossible : {e}"));
            false
        }
    }
}

fn make_shortcuts(target: &std::path::Path, dir: &std::path::Path) {
    // avec le launcher installé, les raccourcis l'ouvrent lui
    let launcher = dir.join(LAUNCHER_EXE);
    let target = if launcher.exists() { launcher.as_path() } else { target };
    let t = target.display().to_string().replace('\'', "''");
    let d = dir.display().to_string().replace('\'', "''");
    let script = format!(
        "$w=New-Object -ComObject WScript.Shell;foreach($f in @([Environment]::GetFolderPath('Desktop'),[Environment]::GetFolderPath('Programs'))){{$s=$w.CreateShortcut((Join-Path $f 'Brasier.lnk'));$s.TargetPath='{t}';$s.WorkingDirectory='{d}';$s.IconLocation='{t},0';$s.Description='Brasier';$s.Save()}}"
    );
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // pas de fenêtre de console
    }
    match cmd.status() {
        Ok(s) if s.success() => {
            let _ = std::fs::write(dir.join("raccourcis.ok"), VERSION);
            log("raccourcis créés (bureau et menu Démarrer)");
            // Windows garde les icônes en cache : on lui demande de les relire
            let mut r = std::process::Command::new("ie4uinit.exe");
            r.arg("-show");
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                r.creation_flags(0x0800_0000);
            }
            let _ = r.status();
        }
        Ok(s) => log(&format!("création des raccourcis : code {s}")),
        Err(e) => log(&format!("création des raccourcis impossible : {e}")),
    }
}

pub fn start() -> Updater {
    let st = Arc::new(Mutex::new(UpStatus::Checking));
    if std::env::var_os("BRASIER_NO_UPDATE").is_some() {
        *st.lock().unwrap() = UpStatus::Disabled;
        return Updater(st);
    }
    if from_launcher() {
        // le launcher vient de vérifier et d'installer la dernière version
        *st.lock().unwrap() = UpStatus::UpToDate;
        return Updater(st);
    }
    let s2 = st.clone();
    std::thread::spawn(move || {
        // jusqu'à trois essais (connexion qui coupe, téléchargement interrompu…)
        let mut res = run(&s2);
        for k in 1..3 {
            match &res {
                Err(e) if !e.starts_with("empreinte") => {
                    log(&format!("essai {k} échoué : {e}"));
                    std::thread::sleep(std::time::Duration::from_secs(3 * k));
                    res = run(&s2);
                }
                _ => break,
            }
        }
        match &res {
            Ok(Some(v)) => log(&format!("mise à jour vers {v} installée")),
            Ok(None) => log("déjà à jour"),
            Err(e) => log(&format!("échec : {e}")),
        }
        let mut g = s2.lock().unwrap();
        match res {
            Ok(Some(v)) => *g = UpStatus::Ready(v),
            Ok(None) => *g = UpStatus::UpToDate,
            Err(e) => *g = UpStatus::Failed(e),
        }
    });
    Updater(st)
}

fn run(st: &Arc<Mutex<UpStatus>>) -> Result<Option<String>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(6))
        .timeout_read(std::time::Duration::from_secs(60))
        .user_agent(&format!("brasier/{VERSION}"))
        .build();
    let urls: Vec<String> = match std::env::var("BRASIER_MANIFEST") {
        Ok(u) => vec![u],
        Err(_) => MANIFEST_URLS.iter().map(|u| u.to_string()).collect(),
    };
    let mut found: Option<Manifest> = None;
    let mut err = String::new();
    for url in &urls {
        let r = agent
            .get(url)
            .call()
            .map_err(|e| format!("hors ligne ({e})"))
            .and_then(|r| r.into_string().map_err(|e| format!("manifeste illisible ({e})")))
            .and_then(|t| serde_json::from_str::<Manifest>(&t).map_err(|e| format!("manifeste illisible ({e})")));
        match r {
            // on garde la version la plus récente annoncée
            Ok(m) => {
                if found.as_ref().is_none_or(|f| is_newer(&m.version, &f.version)) {
                    found = Some(m);
                }
            }
            Err(e) => err = e,
        }
    }
    let Some(m) = found else { return Err(err) };
    if cfg!(windows) {
        install_launcher(&agent, &m);
    }
    if !is_newer(&m.version, VERSION) {
        return Ok(None);
    }
    let asset = if cfg!(windows) { m.windows } else { m.linux };
    let Some(asset) = asset else { return Ok(None) };

    let resp = agent.get(&asset.url).call().map_err(|e| format!("téléchargement : {e}"))?;
    let total: usize = resp.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut data = Vec::with_capacity(total.max(1 << 20));
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("téléchargement : {e}"))?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buf[..n]);
        if total > 0 {
            *st.lock().unwrap() = UpStatus::Downloading((data.len() * 100 / total) as u32);
        }
    }
    let hash = Sha256::digest(&data);
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    if !hex.eq_ignore_ascii_case(asset.sha256.trim()) {
        return Err("empreinte incorrecte, mise à jour ignorée".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp = exe.with_extension("new");
    std::fs::write(&tmp, &data).map_err(|e| format!("écriture : {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
    let r = self_replace::self_replace(&tmp).map_err(|e| format!("remplacement : {e}"));
    let _ = std::fs::remove_file(&tmp);
    r?;
    if let Some(dir) = install_dir() {
        if exe.starts_with(&dir) {
            let _ = std::fs::write(dir.join("version.txt"), &m.version);
        }
    }
    Ok(Some(m.version))
}

/// Anciennes installations sans launcher : on le télécharge et les raccourcis
/// l'ouvrent ensuite (il gère les nouveautés et les mises à jour).
fn install_launcher(agent: &ureq::Agent, m: &Manifest) {
    let (Some(dir), Some(l)) = (install_dir(), m.launcher.as_ref()) else { return };
    let path = dir.join(LAUNCHER_EXE);
    if path.exists() {
        return;
    }
    let data = match agent.get(&l.url).call() {
        Ok(r) => {
            let mut v = vec![];
            if r.into_reader().read_to_end(&mut v).is_err() {
                return;
            }
            v
        }
        Err(e) => {
            log(&format!("launcher : téléchargement impossible ({e})"));
            return;
        }
    };
    let hex: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
    if !hex.eq_ignore_ascii_case(l.sha256.trim()) {
        log("launcher : empreinte incorrecte");
        return;
    }
    if std::fs::write(&path, &data).is_ok() {
        log("launcher installé");
        make_shortcuts(&dir.join("Brasier.exe"), &dir);
    }
}

/// Relance le jeu (le fichier sur le disque est déjà la nouvelle version).
pub fn restart() -> ! {
    if let Ok(exe) = std::env::current_exe() {
        log("redémarrage sur la nouvelle version");
        let mut c = std::process::Command::new(&exe);
        if let Some(d) = exe.parent() {
            c.current_dir(d);
        }
        let _ = c.spawn();
    }
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions() {
        assert!(super::is_newer("0.1.1", "0.1.0"));
        assert!(super::is_newer("0.10.0", "0.9.9"));
        assert!(!super::is_newer("0.1.0", "0.1.0"));
        assert!(!super::is_newer("0.0.9", "0.1.0"));
    }
}
