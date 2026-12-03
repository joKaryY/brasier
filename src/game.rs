//! Simulation du jeu : combattants, armes, pouvoirs, ultimes, projectiles,
//! objets à ramasser et déroulé des parties. Portage du jeu web (mêmes règles,
//! mêmes chiffres), organisé autour d'une ressource `Game`.

use crate::data::{meta, rules, CharDef, DiffDef, WeaponDef, HALF};
use crate::phys::{Body, World};
use bevy::prelude::*;

pub fn rand(a: f32, b: f32) -> f32 {
    a + fastrand::f32() * (b - a)
}

// ---------------------------------------------------------------- types

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum W {
    Pistol,
    Shotgun,
    Sniper,
    Grenade,
    Smg,
    Crossbow,
    Flamer,
}

impl W {
    pub fn id(self) -> &'static str {
        match self {
            W::Pistol => "pistol",
            W::Shotgun => "shotgun",
            W::Sniper => "sniper",
            W::Grenade => "grenade",
            W::Smg => "smg",
            W::Crossbow => "crossbow",
            W::Flamer => "flamer",
        }
    }
    pub fn from_id(s: &str) -> W {
        match s {
            "shotgun" => W::Shotgun,
            "sniper" => W::Sniper,
            "grenade" => W::Grenade,
            "smg" => W::Smg,
            "crossbow" => W::Crossbow,
            "flamer" => W::Flamer,
            _ => W::Pistol,
        }
    }
    pub fn def(self) -> &'static WeaponDef {
        &rules().weapons[self.id()]
    }
    pub const ALL: [W; 7] = [W::Pistol, W::Shotgun, W::Sniper, W::Grenade, W::Smg, W::Crossbow, W::Flamer];
    /// Arme portée par les modèles des personnages (le jeu web n'a que 4 armes).
    pub fn model_id(self) -> &'static str {
        match self {
            W::Smg => "pistol",
            W::Crossbow => "sniper",
            W::Flamer => "shotgun",
            w => w.id(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Ch {
    Pyro,
    Givre,
    Ninja,
    Tempete,
    Golem,
    Spectre,
    Vampire,
}

impl Ch {
    pub fn id(self) -> &'static str {
        match self {
            Ch::Pyro => "pyro",
            Ch::Givre => "givre",
            Ch::Ninja => "ninja",
            Ch::Tempete => "tempete",
            Ch::Golem => "golem",
            Ch::Spectre => "spectre",
            Ch::Vampire => "vampire",
        }
    }
    pub fn from_id(s: &str) -> Ch {
        match s {
            "givre" => Ch::Givre,
            "ninja" => Ch::Ninja,
            "tempete" => Ch::Tempete,
            "golem" => Ch::Golem,
            "spectre" => Ch::Spectre,
            "vampire" => Ch::Vampire,
            _ => Ch::Pyro,
        }
    }
    pub fn def(self) -> &'static CharDef {
        &rules().chars[self.id()]
    }
    pub const ALL: [Ch; 7] = [Ch::Pyro, Ch::Givre, Ch::Ninja, Ch::Tempete, Ch::Golem, Ch::Spectre, Ch::Vampire];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PK {
    Fb,
    Ice,
    Shur,
    Gren,
    Met,
    Bolt,
    Blood,
}

impl PK {
    pub fn id(self) -> &'static str {
        match self {
            PK::Fb => "fb",
            PK::Ice => "ice",
            PK::Shur => "shur",
            PK::Gren => "gren",
            PK::Met => "met",
            PK::Bolt => "bolt",
            PK::Blood => "blood",
        }
    }
    pub fn def(self) -> &'static crate::data::ProjDef {
        &rules().proj[self.id()]
    }
}

#[derive(Clone)]
pub struct MetQ {
    pub pt: Vec3,
    pub n: i32,
    pub t: f32,
}

#[derive(Clone, Default)]
pub struct Ai {
    pub strafe: f32,
    pub strafe_t: f32,
    pub path: Vec<(f32, f32)>,
    pub pi: usize,
    pub repath_t: f32,
    pub react: f32,
    pub decide_t: f32,
    pub rush: bool,
    pub mode_t: f32,
    pub stuck_t: f32,
    pub last_pos: Vec3,
    pub last_seen: Vec3,
    pub seen_ago: f32,
    pub tgt: Option<usize>,
    pub tgt_t: f32,
}

impl Ai {
    pub fn new() -> Self {
        Ai { strafe: 1.0, decide_t: 0.8, mode_t: rand(1.0, 3.0), seen_ago: 99.0, ..default() }
    }
}

#[derive(Clone)]
pub struct Fighter {
    pub name: String,
    pub ch: Ch,
    /// Pouvoir et ultime équipés (ceux du personnage par défaut).
    pub abil: Ch,
    pub ultk: Ch,
    pub team: i32,
    pub local: bool,
    pub bot: bool,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub on_ground: bool,
    pub jumps: u32,
    pub dash_t: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec3,
    pub abil_cd: f32,
    pub shield_t: f32,
    pub shield_cd: f32,
    pub melee_cd: f32,
    pub shoot_cd: f32,
    pub ammo: u32,
    pub reload_t: f32,
    pub weapon: W,
    pub special: Option<W>,
    pub s_ammo: u32,
    pub s_mag: u32,
    pub s_reload: bool,
    pub shell_t: f32,
    pub s_empty: bool,
    pub ult: f32,
    pub bliz_t: f32,
    pub bliz_tick: f32,
    pub invis_t: f32,
    pub slow_t: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub respawn_t: f32,
    pub pad: bool,
    pub last_hurt: f32,
    pub last_attacker: Option<usize>,
    pub last_attack_t: f32,
    pub flash: f32,
    pub jump_buf: f32,
    pub kills: u32,
    pub deaths: u32,
    pub dealt: f32,
    pub shots: u32,
    pub hits: u32,
    pub heads: u32,
    pub lava_t: f32,
    pub punch_t: f32,
    pub cast_t: f32,
    pub zoom: bool,
    pub met_q: Option<MetQ>,
    pub streak: u32,
    pub streak_t: f32,
    pub spawn_idx: usize,
    pub ai: Option<Ai>,
    pub caps: u32,
    pub gun_lvl: i32,
    pub zone_t: f32,
    /// Joueur distant (en ligne) : piloté par le réseau.
    pub remote: bool,
    /// Place dans la partie en ligne (identique sur tous les PC).
    pub slot: u8,
    pub net_tgt: Vec3,
    pub gone: bool,
    /// Orage de Tempête (éclairs en file).
    pub storm_q: Option<MetQ>,
    /// Charge du Golem : durée restante et adversaires déjà touchés.
    pub charge_t: f32,
    pub charge_hit: u32,
    /// Forme spectrale (intouchable).
    pub ghost_t: f32,
    /// Nuée du Vampire (vol de vie).
    pub bat_t: f32,
    pub fx_t: f32,
    /// Couleur choisie par un joueur en ligne (visible par les autres).
    pub skin: String,
}

impl Fighter {
    pub fn new(name: &str, ch: Ch, team: i32, local: bool, spawn_idx: usize) -> Self {
        let mut f = Fighter {
            name: name.into(), ch, abil: ch, ultk: ch, team, local, bot: !local, pos: Vec3::ZERO, vel: Vec3::ZERO, yaw: 0.0, pitch: 0.0,
            hp: 100.0, max_hp: 100.0, on_ground: false, jumps: 0, dash_t: 0.0, dash_cd: 0.0, dash_dir: Vec3::ZERO,
            abil_cd: 0.0, shield_t: 0.0, shield_cd: 0.0, melee_cd: 0.0, shoot_cd: 0.0, ammo: 12, reload_t: 0.0,
            weapon: W::Pistol, special: None, s_ammo: 0, s_mag: 0, s_reload: false, shell_t: 0.0, s_empty: false,
            ult: 0.0, bliz_t: 0.0, bliz_tick: 0.0, invis_t: 0.0, slow_t: 0.0, dead: false, dead_t: 0.0,
            respawn_t: 0.0, pad: false, last_hurt: -99.0, last_attacker: None, last_attack_t: -99.0, flash: 0.0,
            jump_buf: 0.0, kills: 0, deaths: 0, dealt: 0.0, shots: 0, hits: 0, heads: 0, lava_t: 0.0,
            punch_t: 0.0, cast_t: 0.0, zoom: false, met_q: None, streak: 0, streak_t: -99.0, spawn_idx,
            ai: if local { None } else { Some(Ai::new()) },
            caps: 0,
            gun_lvl: -1,
            zone_t: 0.0,
            remote: false,
            slot: 0,
            net_tgt: Vec3::ZERO,
            gone: false,
            storm_q: None,
            charge_t: 0.0,
            charge_hit: 0,
            ghost_t: 0.0,
            bat_t: 0.0,
            fx_t: 0.0,
            skin: String::new(),
        };
        f.reset_state();
        f
    }

    pub fn reset_state(&mut self) {
        let c = self.ch.def();
        self.max_hp = c.hp;
        self.hp = c.hp;
        self.dead = false;
        self.dead_t = 0.0;
        self.dash_t = 0.0;
        self.dash_cd = 0.0;
        self.abil_cd = 0.0;
        self.shield_t = 0.0;
        self.shield_cd = 0.0;
        self.melee_cd = 0.0;
        self.shoot_cd = 0.0;
        self.ammo = W::Pistol.def().mag;
        self.reload_t = 0.0;
        self.weapon = W::Pistol;
        self.special = None;
        self.s_ammo = 0;
        self.s_mag = 0;
        self.s_reload = false;
        self.shell_t = 0.0;
        self.bliz_t = 0.0;
        self.invis_t = 0.0;
        self.slow_t = 0.0;
        self.pad = false;
        self.last_hurt = -99.0;
        self.last_attacker = None;
        self.flash = 0.0;
        self.jump_buf = 0.0;
        self.on_ground = true;
        self.jumps = 0;
        self.lava_t = 0.0;
        self.zoom = false;
        self.met_q = None;
        self.storm_q = None;
        self.charge_t = 0.0;
        self.ghost_t = 0.0;
        self.bat_t = 0.0;
        self.punch_t = 0.0;
        self.vel = Vec3::ZERO;
    }

    pub fn place_at(&mut self, sp: [f32; 3]) {
        self.pos = Vec3::new(sp[0], sp[1], sp[2]);
        self.yaw = sp[0].atan2(sp[2]);
        self.pitch = 0.0;
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }
    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::Y * 1.55
    }
    pub fn look(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), -self.yaw.cos() * self.pitch.cos())
    }
}

pub struct Proj {
    pub id: u64,
    pub kind: PK,
    pub pos: Vec3,
    pub vel: Vec3,
    pub owner: Option<usize>,
    pub life: f32,
    pub trail: f32,
}

pub struct Pack {
    pub pos: Vec3,
    pub active: bool,
    pub t: f32,
}
pub struct WSpawn {
    pub w: W,
    pub pos: Vec3,
    pub active: bool,
    pub t: f32,
}

#[derive(Clone, PartialEq)]
pub enum Winner {
    None,
    Fighter(usize),
    Team(i32),
}

#[derive(Clone)]
pub enum Best {
    Multi(u32),
    Snipe(u32, String),
    Hit(u32, String, String),
}

pub struct Match {
    pub mode: String,
    pub map: String,
    pub teams: bool,
    pub rounds: bool,
    pub win: u32,
    pub round_wins: Vec<u32>,
    pub round: u32,
    pub round_t: f32,
    pub round_over: bool,
    pub round_timer: f32,
    pub freeze_t: f32,
    pub over: bool,
    pub over_t: f32,
    pub winner: Winner,
    pub best: Option<Best>,
    pub show_over: bool,
    // modes
    pub zone: bool,
    pub ctf: bool,
    pub koth: bool,
    pub gun: bool,
    pub training: bool,
    pub zone_r: f32,
    pub flags: Vec<Flag>,
    pub caps: [u32; 2],
    pub hill: Hill,
    pub kp: Vec<f32>,
    pub train: Train,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FlagState {
    Base,
    Carried(usize),
    Dropped,
}

pub struct Flag {
    pub team: i32,
    pub base: Vec3,
    pub pos: Vec3,
    pub state: FlagState,
    pub drop_t: f32,
}

#[derive(Default)]
pub struct Hill {
    pub idx: usize,
    pub t: f32,
    pub owner: Option<usize>,
    pub contested: bool,
}

pub struct Target {
    pub base: Vec3,
    pub c: Vec3,
    pub alive: bool,
    pub phase: f32,
    pub mv: f32,
    pub respawn: f32,
}

#[derive(Default)]
pub struct Train {
    pub score: u32,
    pub hits: u32,
    pub bulls: u32,
    pub t: f32,
    pub inf: bool,
    pub played: f32,
    pub targets: Vec<Target>,
}

/// Effets visuels demandés par la simulation, consommés par le module fx.
pub enum Fx {
    Tracer { a: Vec3, b: Vec3, color: u32, thick: f32, life: f32 },
    Burst { p: Vec3, color: u32, n: u32, speed: f32, life: f32, grav: f32 },
    Flash { p: Vec3, color: u32, intensity: f32, dur: f32, dist: f32 },
    Smoke { p: Vec3, n: u32, size: f32, color: u32 },
    Impact { p: Vec3, big: bool },
    Explosion { p: Vec3, r: f32, color: u32 },
    DmgNumber { p: Vec3, amt: i32, head: bool },
    Shell { w: W },
    Sound(&'static str, f32),
}

#[derive(Default)]
pub struct FeedItem {
    pub k: Option<(String, i32)>,
    pub how: String,
    pub v: Option<(String, i32)>,
    pub text: Option<String>,
    pub t: f32,
}

#[derive(Default)]
pub struct HudState {
    pub banner: (String, String, f32, u8), // 0 neutre, 1 victoire, 2 défaite, 3 or
    pub toast: (String, f32),
    pub feed: Vec<FeedItem>,
    pub vign: f32,
    pub dmg_dir: (f32, f32),
    pub hitmark: (f32, bool),
}

/// Animation de la vue subjective (armes, mains), pilotée par la simulation.
#[derive(Default)]
pub struct ViewState {
    pub recoil: f32,
    pub swap_t: f32,
    pub punch_anim: f32,
    pub cast_anim: f32,
    pub flash_t: f32,
    pub shake: f32,
    pub eye_off: f32,
    pub roll: f32,
    pub fov: f32,
    pub slide: f32,
    pub pump: f32,
    pub bolt: f32,
    pub drum: f32,
    pub drum_t: f32,
    pub drum_v: f32,
    pub drum_step: u32,
    pub ejected: bool,
}

#[derive(Default, Resource)]
pub struct Input {
    pub fwd: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub dash: bool,
    pub abil: bool,
    pub shield: bool,
    pub melee: bool,
    pub ult: bool,
    pub reload: bool,
    pub w1: bool,
    pub w2: bool,
    pub swap: bool,
    pub mouse_down: bool,
    pub right_down: bool,
}

#[derive(Resource)]
pub struct Game {
    pub world: World,
    pub f: Vec<Fighter>,
    pub projs: Vec<Proj>,
    pub m: Match,
    pub packs: Vec<Pack>,
    pub wsp: Vec<WSpawn>,
    pub now: f32,
    pub next_id: u64,
    pub fx: Vec<Fx>,
    pub hud: HudState,
    pub view: ViewState,
    pub diff: DiffDef,
    pub gravity: f32,
    /// Cosmétiques du joueur local (couleur et traînée).
    pub skin: String,
    pub trail: String,
    /// Partie en ligne : hors ligne, hôte ou invité.
    pub net: NetSide,
    /// Messages à envoyer aux autres joueurs.
    pub out: Vec<crate::net::Msg>,
    /// Vrai pendant qu'on applique un message reçu.
    pub net_in: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum NetSide {
    #[default]
    Off,
    Host,
    Guest,
}

pub const P: usize = 0;

fn v3(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

fn cfg() -> &'static crate::data::Cfg {
    &rules().cfg
}

// ---------------------------------------------------------------- partie

pub struct MatchCfg {
    pub mode: String,
    pub map: String,
    pub ch: Ch,
    pub diff: String,
    pub nick: String,
    pub abil: Option<Ch>,
    pub ult: Option<Ch>,
    pub train_inf: bool,
    /// Partie en ligne : joueurs par place, et notre place.
    pub online: Option<(Vec<crate::net::LP>, u8, NetSide)>,
}

impl Game {
    pub fn new(c: &MatchCfg) -> Self {
        let mm = meta().map(&c.map);
        let mo = &rules().modes[&c.mode];
        let mut f = vec![Fighter::new(if c.nick.is_empty() { "Toi" } else { &c.nick }, c.ch, if mo.teams { 0 } else { -1 }, true, 0)];
        f[0].abil = c.abil.unwrap_or(c.ch);
        f[0].ultk = c.ult.unwrap_or(c.ch);
        let mut names = rules().botnames.clone();
        fastrand::shuffle(&mut names);
        let nbots = if c.online.is_some() { 0 } else { mo.bots as usize };
        if let Some((pl, me, _)) = &c.online {
            f.clear();
            for lp in pl {
                let ch = Ch::from_id(&lp.ch);
                let team = if mo.teams { (lp.slot % 2) as i32 } else { -1 };
                let idx = if mo.teams { [0, 1, 3, 2][lp.slot as usize % 4] } else { lp.slot as usize };
                let mut fi = Fighter::new(&lp.name, ch, team, lp.slot == *me, idx);
                fi.abil = Ch::from_id(&lp.abil);
                fi.ultk = Ch::from_id(&lp.ult);
                fi.slot = lp.slot;
                fi.skin = lp.skin.clone();
                if lp.slot != *me {
                    fi.remote = true;
                    fi.bot = false;
                    fi.ai = None;
                }
                f.push(fi);
            }
            // le joueur de ce PC est toujours à l'indice 0
            if let Some(k) = f.iter().position(|x| x.slot == *me) {
                f.swap(0, k);
            }
        }
        for i in 0..nbots {
            let ch = Ch::ALL[fastrand::usize(0..Ch::ALL.len())];
            let team = if mo.teams { if i == 0 { 0 } else { 1 } } else { -1 };
            let idx = if mo.teams { [3, 1, 2][i % 3] } else { i + 1 };
            f.push(Fighter::new(&format!("Bot {}", names[i % names.len()]), ch, team, false, idx));
        }
        let n = f.len();
        let mut g = Game {
            world: World::new(mm),
            f,
            projs: vec![],
            m: Match {
                mode: c.mode.clone(), map: c.map.clone(), teams: mo.teams, rounds: mo.rounds, win: mo.win, round_wins: vec![0; n],
                round: 0, round_t: 0.0, round_over: false, round_timer: 0.0, freeze_t: 0.0, over: false, over_t: 0.0,
                winner: Winner::None, best: None, show_over: false,
                zone: mo.zone, ctf: mo.ctf, koth: mo.koth, gun: mo.gun, training: mo.training, zone_r: 46.0,
                flags: vec![], caps: [0, 0], hill: Hill { t: 40.0, ..default() }, kp: vec![0.0; n],
                train: Train { t: 60.0, inf: c.train_inf, ..default() },
            },
            packs: mm.packs.iter().map(|p| Pack { pos: Vec3::from(*p), active: true, t: 0.0 }).collect(),
            wsp: mm.wspawns.iter().map(|(w, x, y, z)| WSpawn { w: W::from_id(w), pos: Vec3::new(*x, *y, *z), active: true, t: 0.0 }).collect(),
            now: 0.0,
            next_id: 1,
            fx: vec![],
            hud: HudState::default(),
            view: ViewState { eye_off: cfg().eye, fov: 78.0, pump: -1.0, bolt: -1.0, ..default() },
            diff: rules().diff[&c.diff],
            gravity: mm.gravity,
            skin: "default".into(),
            trail: "default".into(),
            net: c.online.as_ref().map(|o| o.2).unwrap_or_default(),
            out: vec![],
            net_in: false,
        };
        for i in 0..g.f.len() {
            g.f[i].net_tgt = g.f[i].pos;
        }
        // mode test : personnages imposés aux bots (BRASIER_BOTCHARS=golem,spectre,…)
        if let Ok(v) = std::env::var("BRASIER_BOTCHARS") {
            for (k, id) in v.split(',').enumerate() {
                if let Some(f) = g.f.get_mut(k + 1) {
                    let ch = Ch::from_id(id);
                    f.ch = ch;
                    f.abil = ch;
                    f.ultk = ch;
                    f.reset_state();
                }
            }
        }
        if let Some(w) = std::env::var("BRASIER_TESTWIN").ok().and_then(|v| v.parse().ok()) {
            g.m.win = w;
        }
        g.add_extra_weapons();
        g.setup_objectives();
        if g.m.rounds {
            g.start_round(1);
        } else {
            for i in 0..g.f.len() {
                g.f[i].reset_state();
                let sp = mm.spawns[g.f[i].spawn_idx % mm.spawns.len()];
                g.f[i].place_at(sp);
            }
            g.m.freeze_t = 1.4;
            g.reset_pickups();
            let goal = if mo.ctf {
                "première équipe à 3 captures".to_string()
            } else if mo.koth {
                "premier à 60 points".into()
            } else if mo.gun {
                "termine la série de 6 armes".into()
            } else {
                format!("{}{} éliminations", if mo.teams { "première équipe à " } else { "premier à " }, g.m.win)
            };
            if g.m.training {
                g.spawn_targets();
                let sub = if g.m.train.inf { "Temps illimité : Échap puis « Terminer » pour voir ton score" } else { "Touche un maximum de cibles en 60 secondes" };
                g.banner("ENTRAÎNEMENT", sub, 1.6, 0);
            } else {
                let sub = format!("{} · {}", mm.name, goal);
                g.banner(&mo.name.to_uppercase(), &sub, 1.6, 0);
            }
            if g.m.gun {
                for w in &mut g.wsp {
                    w.active = false;
                    w.t = 1e9;
                }
            }
        }
        g
    }

    /// Emplacements des armes propres à la version PC, choisis loin des
    /// armes, soins et points d'apparition existants.
    fn add_extra_weapons(&mut self) {
        let mm = self.mm();
        let mut taken: Vec<Vec3> = self.wsp.iter().map(|w| w.pos).chain(self.packs.iter().map(|p| p.pos)).chain(mm.spawns.iter().map(|s| Vec3::from(*s))).collect();
        for w in [W::Smg, W::Crossbow, W::Flamer] {
            let mut best = None;
            let mut bd = -1.0f32;
            for n in &self.world.nav {
                let p = Vec3::new(n.x, 0.0, n.z);
                if self.world.over_void(p.x, p.z) || self.world.blocked_at(p.x, p.z, 1.0) {
                    continue;
                }
                let d = taken.iter().map(|t| t.distance(p)).fold(f32::MAX, f32::min);
                if d > bd {
                    bd = d;
                    best = Some(p);
                }
            }
            if let Some(p) = best {
                taken.push(p);
                self.wsp.push(WSpawn { w, pos: p, active: true, t: 0.0 });
            }
        }
    }

    fn mm(&self) -> &'static crate::data::MapMeta {
        meta().map(&self.m.map)
    }

    pub fn banner(&mut self, a: &str, b: &str, dur: f32, cls: u8) {
        self.hud.banner = (a.into(), b.into(), dur, cls);
    }
    pub fn toast(&mut self, t: &str) {
        self.hud.toast = (t.into(), 1.4);
    }
    fn feed(&mut self, k: Option<usize>, v: usize, how: &str) {
        let tag = |g: &Game, i: usize| (g.f[i].name.clone(), if i == P { 1 } else if g.same_team(i, P) { 2 } else { 0 });
        let item = FeedItem {
            k: k.filter(|&k| k != v).map(|k| tag(self, k)),
            how: rules().how.get(how).cloned().unwrap_or_else(|| how.to_string()),
            v: Some(tag(self, v)),
            text: None,
            t: 5.0,
        };
        self.hud.feed.push(item);
        while self.hud.feed.len() > 5 {
            self.hud.feed.remove(0);
        }
    }
    pub fn feed_text(&mut self, t: String) {
        self.hud.feed.push(FeedItem { text: Some(t), t: 5.0, ..default() });
        while self.hud.feed.len() > 5 {
            self.hud.feed.remove(0);
        }
    }

    pub fn same_team(&self, a: usize, b: usize) -> bool {
        self.m.teams && a != b && self.f[a].team == self.f[b].team && self.f[a].team >= 0
    }
    pub fn is_enemy(&self, a: usize, b: usize) -> bool {
        a != b && !self.same_team(a, b)
    }
    pub fn match_live(&self) -> bool {
        !self.m.over && !self.m.round_over
    }
    pub fn team_score(&self, t: i32) -> u32 {
        self.f.iter().filter(|f| f.team == t).map(|f| f.kills).sum()
    }
    pub fn score_of(&self, i: usize) -> u32 {
        if self.m.koth {
            return self.hill_points(i);
        }
        if self.m.rounds {
            self.m.round_wins[i]
        } else {
            self.f[i].kills
        }
    }
    pub fn frozen(&self) -> bool {
        self.m.freeze_t > 0.0 || self.m.round_over || self.m.over
    }

    fn reset_pickups(&mut self) {
        for p in &mut self.packs {
            p.active = true;
        }
        for w in &mut self.wsp {
            w.active = true;
        }
    }
    fn restore_crates(&mut self) {
        for o in &mut self.world.obs {
            if o.brk.is_some() {
                o.off = false;
                o.hp = 50.0;
            }
        }
    }

    pub fn start_round(&mut self, n: u32) {
        if self.net == NetSide::Host {
            self.out.push(crate::net::Msg::RoundStart { n });
        }
        self.m.round = n;
        self.m.round_over = false;
        self.m.freeze_t = 1.4;
        self.m.round_t = 0.0;
        self.m.zone_r = 46.0;
        self.projs.clear();
        self.restore_crates();
        self.reset_pickups();
        let mm = self.mm();
        for f in &mut self.f {
            let ult = f.ult;
            f.reset_state();
            f.ult = ult;
            f.place_at(mm.spawns[f.spawn_idx % mm.spawns.len()]);
            if f.ai.is_some() {
                f.ai = Some(Ai { strafe: 1.0, decide_t: 0.8, seen_ago: 99.0, mode_t: rand(1.0, 3.0), ..default() });
            }
        }
        self.view.eye_off = cfg().eye;
        self.view.roll = 0.0;
        let sub = format!("{} · {}", mm.name, if self.m.zone { "reste dans la zone".to_string() } else { format!("premier à {} manches", self.m.win) });
        self.banner(&format!("MANCHE {n}"), &sub, 1.4, 0);
    }

    // ------------------------------------------------------------ dégâts

    pub fn add_ult(&mut self, i: usize, v: f32) {
        self.f[i].ult = (self.f[i].ult + v).min(100.0);
    }

    pub fn damage(&mut self, t: usize, amt: f32, src: Option<usize>, kind: &str, from: Option<Vec3>, weapon: Option<&str>) -> f32 {
        if self.f[t].dead || !self.match_live() || self.f[t].ghost_t > 0.0 {
            return 0.0;
        }
        if let Some(s) = src {
            if s != t && self.same_team(s, t) {
                return 0.0;
            }
        }
        if self.f[t].remote {
            // seul le tireur décide ; la victime applique les dégâts chez elle
            if src != Some(P) {
                return 0.0;
            }
            let est = (amt * if self.f[t].shield_t > 0.0 { 0.25 } else { 1.0 }).round().max(1.0);
            let real = est.min(self.f[t].hp.ceil());
            self.out.push(crate::net::Msg::Hurt { t: self.f[t].slot, amt, kind: kind.into(), w: weapon.map(|w| w.into()), from: from.map(v3) });
            self.f[P].dealt += real;
            self.add_ult(P, real * 0.9);
            self.lifesteal(P, real);
            let head = kind == "head";
            let p = self.f[t].pos + Vec3::Y * if head { 2.1 } else { 1.6 };
            self.fx.push(Fx::DmgNumber { p, amt: est as i32, head });
            let how = weapon.unwrap_or(kind).to_string();
            self.track_best(est as u32, &how, head, t);
            self.f[t].flash = 0.12;
            return real;
        }
        if src.is_some_and(|s| self.f[s].remote) && !self.net_in {
            return 0.0;
        }
        let mut amt = amt;
        if self.f[t].shield_t > 0.0 {
            amt *= 0.25;
        }
        let amt = amt.round().max(1.0);
        let real = amt.min(self.f[t].hp.ceil());
        self.f[t].hp = (self.f[t].hp - amt).max(0.0);
        self.f[t].last_hurt = self.now;
        let src_other = src.filter(|&s| s != t);
        if let Some(s) = src_other {
            self.f[t].last_attacker = Some(s);
            self.f[t].last_attack_t = self.now;
        }
        let how = weapon.unwrap_or(kind).to_string();
        if let Some(s) = src_other {
            self.f[s].dealt += real;
            self.add_ult(s, real * 0.9);
            self.lifesteal(s, real);
            if s == P {
                let head = kind == "head";
                let p = self.f[t].pos + Vec3::Y * if head { 2.1 } else { 1.6 };
                self.fx.push(Fx::DmgNumber { p, amt: amt as i32, head });
                self.track_best(amt as u32, &how, head, t);
            }
        }
        if t == P {
            self.hud.vign = (self.hud.vign + amt / 35.0).min(1.0);
            self.view.shake = self.view.shake.max(0.12);
            self.fx.push(Fx::Sound("hurt", 1.0));
            let fp = from.or(src.map(|s| self.f[s].pos)).unwrap_or(self.f[t].pos);
            let (dx, dz) = (fp.x - self.f[t].pos.x, fp.z - self.f[t].pos.z);
            let (sy, cy) = (self.f[t].yaw.sin(), self.f[t].yaw.cos());
            if (dx * dx + dz * dz).sqrt() > 0.3 {
                self.hud.dmg_dir = ((dx * cy - dz * sy).atan2(-dx * sy - dz * cy), 0.9);
            }
        } else {
            self.f[t].flash = 0.12;
        }
        if self.f[t].hp <= 0.0 {
            let mut killer = src_other;
            if killer.is_none() {
                if let Some(la) = self.f[t].last_attacker {
                    if self.now - self.f[t].last_attack_t < 5.0 {
                        killer = Some(la);
                    }
                }
            }
            self.kill(t, killer, &how);
        }
        real
    }

    pub fn kill(&mut self, v: usize, killer: Option<usize>, how: &str) {
        if v == P && self.net != NetSide::Off {
            self.out.push(crate::net::Msg::Died { by: killer.map(|k| self.f[k].slot), how: how.into() });
        }
        {
            let f = &mut self.f[v];
            f.dead = true;
            f.dead_t = 0.0;
            f.shield_t = 0.0;
            f.bliz_t = 0.0;
            f.invis_t = 0.0;
            f.zoom = false;
            f.met_q = None;
            f.deaths += 1;
        }
        if let Some(k) = killer.filter(|&k| k != v) {
            self.f[k].kills += 1;
        }
        self.feed(killer, v, how);
        let c = self.f[v].pos + Vec3::Y;
        self.fx.push(Fx::Burst { p: c, color: if v == P { 0x3fe0ff } else { 0xff3d6a }, n: 26, speed: 9.0, life: 1.0, grav: 9.0 });
        if v == P {
            self.fx.push(Fx::Sound("lose", 1.0));
            let how_s = rules().how.get(how).cloned().unwrap_or_else(|| how.to_string());
            let sub = match killer {
                Some(k) => format!("Éliminé par {} · {}", self.f[k].name, how_s),
                None => match how {
                    "void" => "Tu es tombé dans le vide".into(),
                    "lava" => "La lave t’a eu".into(),
                    _ => String::new(),
                },
            };
            self.banner("TU ES TOMBÉ", &sub, 2.2, 2);
        }
        if killer == Some(P) && v != P {
            self.on_local_kill(v, how);
        }
        if !self.m.rounds {
            self.f[v].respawn_t = 3.0;
        }
    }

    fn on_local_kill(&mut self, v: usize, how: &str) {
        self.fx.push(Fx::Sound("kill", 1.0));
        let now = self.now;
        let p = &mut self.f[P];
        if now - p.streak_t < 4.0 {
            p.streak += 1;
        } else {
            p.streak = 1;
        }
        p.streak_t = now;
        let st = p.streak;
        if st >= 2 && !matches!(self.m.best, Some(Best::Multi(n)) if n >= st) {
            self.m.best = Some(Best::Multi(st));
        }
        let title = if st >= 3 { "TRIPLE ÉLIMINATION" } else if st == 2 { "DOUBLE ÉLIMINATION" } else { "" };
        if !self.m.rounds || !title.is_empty() {
            let how_s = rules().how.get(how).cloned().unwrap_or_else(|| how.to_string());
            let sub = format!("{} · {}", self.f[v].name, how_s);
            self.banner(if title.is_empty() { "ÉLIMINÉ" } else { title }, &sub, 1.6, 1);
        }
    }

    fn track_best(&mut self, amt: u32, how: &str, head: bool, victim: usize) {
        let d = self.f[P].pos.distance(self.f[victim].pos).round() as u32;
        let name = self.f[victim].name.clone();
        match &self.m.best {
            Some(Best::Multi(_)) => {}
            b => {
                if how == "sniper" && head {
                    if !matches!(b, Some(Best::Snipe(bd, _)) if *bd >= d) {
                        self.m.best = Some(Best::Snipe(d, name));
                    }
                    return;
                }
                if matches!(b, Some(Best::Snipe(..))) {
                    return;
                }
                if !matches!(b, Some(Best::Hit(a, _, _)) if *a >= amt) {
                    self.m.best = Some(Best::Hit(amt, how.into(), name));
                }
            }
        }
    }

    pub fn hit_crate(&mut self, oi: usize, dmg: f32) {
        let o = &mut self.world.obs[oi];
        if o.brk.is_none() || o.off {
            return;
        }
        o.hp -= dmg;
        if o.hp <= 0.0 {
            if self.net != NetSide::Off && !self.net_in {
                self.out.push(crate::net::Msg::Brk { i: oi as u16 });
            }
            let o = &mut self.world.obs[oi];
            o.off = true;
            o.t = 30.0;
            let c = (o.min + o.max) * 0.5;
            self.fx.push(Fx::Burst { p: c, color: 0x8a6440, n: 16, speed: 6.0, life: 0.8, grav: 9.0 });
            self.fx.push(Fx::Burst { p: c, color: 0xffc46b, n: 6, speed: 4.0, life: 0.4, grav: 5.0 });
            self.fx.push(Fx::Sound("crack", 1.0));
        }
    }

    // ------------------------------------------------------------ tirs

    /// Position de la caméra du joueur local.
    pub fn cam_pos(&self) -> Vec3 {
        self.f[P].pos + Vec3::Y * self.view.eye_off
    }
    fn cam_rot(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.f[P].yaw, self.f[P].pitch, self.view.roll)
    }

    pub fn muzzle(&self, e: usize) -> Vec3 {
        let f = &self.f[e];
        if e == P {
            let vm = meta().vm(f.weapon.id());
            let local = Vec3::new(vm.base[0] * 0.85, (vm.base[1] + vm.my) * 0.85, (vm.base[2] + vm.mz) * 0.85);
            return self.cam_pos() + self.cam_rot() * local;
        }
        let fw = f.forward();
        let right = Vec3::new(-fw.z, 0.0, fw.x);
        f.pos + Vec3::Y * 1.35 + fw * 0.9 + right * 0.38
    }

    fn boxes(f: &Fighter) -> ((Vec3, Vec3), (Vec3, Vec3)) {
        let p = f.pos;
        (
            (Vec3::new(p.x - 0.42, p.y, p.z - 0.42), Vec3::new(p.x + 0.42, p.y + 1.45, p.z + 0.42)),
            (Vec3::new(p.x - 0.27, p.y + 1.45, p.z - 0.27), Vec3::new(p.x + 0.27, p.y + 1.93, p.z + 0.27)),
        )
    }

    pub fn fire_weapon(&mut self, e: usize, dir: Vec3, extra: f32) -> bool {
        let wid = self.f[e].weapon;
        let wd = wid.def();
        {
            let f = &mut self.f[e];
            match wid {
                W::Pistol => {
                    if f.ammo == 0 {
                        return false;
                    }
                    f.ammo -= 1;
                }
                W::Shotgun => {
                    if f.s_mag == 0 {
                        return false;
                    }
                    f.s_mag -= 1;
                    f.s_reload = false;
                }
                _ => {
                    if f.s_ammo == 0 {
                        return false;
                    }
                    f.s_ammo -= 1;
                }
            }
            f.shoot_cd = if f.bot { if wid == W::Pistol { self.diff.fire * rand(0.85, 1.2) } else { wd.rate * 1.3 } } else { wd.rate };
            f.shots += 1;
        }
        let mz = self.muzzle(e);
        if wd.proj {
            let (kind, d) = if wid == W::Crossbow { (PK::Bolt, (dir + Vec3::Y * 0.01).normalize()) } else { (PK::Gren, (dir + Vec3::Y * 0.06).normalize()) };
            self.spawn_proj(kind, mz, d, Some(e));
            if e == P {
                self.view.recoil = wd.kick;
                self.view.flash_t = 0.05;
                self.vm_fire(wid);
            }
            self.fx.push(Fx::Smoke { p: mz, n: 2, size: 0.3, color: 0xb8b0a8 });
            if self.f[e].s_ammo == 0 {
                self.drop_special(e);
            }
            return true;
        }
        let o = if e == P { self.cam_pos() } else { self.f[e].eye() };
        // tirs instantanés (un ou plusieurs plombs)
        let sh = &self.f[e];
        let zoomed = wid == W::Sniper && sh.zoom;
        let hv = Vec2::new(sh.vel.x, sh.vel.z).length();
        let sp = (if zoomed { 0.0 } else { wd.spread }) + extra + if sh.on_ground { 0.0 } else { 0.02 } + hv * if zoomed { 0.0004 } else { 0.0011 };
        let mut ends = vec![];
        let mut hits: Vec<(usize, f32, bool)> = vec![];
        let mut any = false;
        let mut any_head = false;
        let mut target_hits: Vec<(usize, bool)> = vec![];
        for _ in 0..wd.pellets.max(1) {
            let mut d = dir;
            if wd.pellets > 1 {
                let a = rand(0.0, 7.0);
                let r = fastrand::f32().sqrt() * sp;
                let up = if d.y.abs() < 0.95 { Vec3::Y } else { Vec3::X };
                let u = d.cross(up).normalize();
                let v = u.cross(d).normalize();
                d += u * a.cos() * r + v * a.sin() * r;
            } else {
                d += Vec3::new(rand(-sp, sp), rand(-sp, sp), rand(-sp, sp));
            }
            let d = d.normalize();
            let max_r = if wd.range > 0.0 { wd.range } else { 250.0 };
            let (wt, wob) = self.world.cast_hit(o, d, max_r);
            let mut best = wt;
            let mut tgt = None;
            let mut head = false;
            for (i, f) in self.f.iter().enumerate() {
                if i == e || f.dead || f.ghost_t > 0.0 || !self.is_enemy(i, e) {
                    continue;
                }
                let (body, hd) = Self::boxes(f);
                let th = World::ray_box(o, d, hd.0, hd.1);
                let tb = World::ray_box(o, d, body.0, body.1);
                if th < best {
                    best = th;
                    tgt = Some(i);
                    head = true;
                }
                if tb < best {
                    best = tb;
                    tgt = Some(i);
                    head = false;
                }
            }
            let mut tg = None;
            if self.m.training {
                for (k, t) in self.m.train.targets.iter().enumerate() {
                    if !t.alive {
                        continue;
                    }
                    let h = World::ray_box(o, d, t.c - Vec3::splat(0.6), t.c + Vec3::splat(0.6));
                    if h < best {
                        best = h;
                        tgt = None;
                        tg = Some(k);
                    }
                }
            }
            let end = o + d * best.min(250.0);
            ends.push(end);
            if let Some(k) = tg {
                let bull = end.distance(self.m.train.targets[k].c) < 0.22;
                target_hits.push((k, bull));
                any = true;
            } else if let Some(t) = tgt {
                let mut dm = wd.dmg * if head { wd.head } else { 1.0 };
                if wd.falloff > 0.0 && best > wd.falloff {
                    dm *= (1.0 - (best - wd.falloff) / 20.0).max(0.35);
                }
                if let Some(h) = hits.iter_mut().find(|h| h.0 == t) {
                    h.1 += dm;
                    h.2 |= head;
                } else {
                    hits.push((t, dm, head));
                }
                any = true;
                any_head |= head;
                self.fx.push(Fx::Burst { p: end, color: 0xff3d6a, n: 4, speed: 4.0, life: 0.3, grav: 9.0 });
            } else if best < max_r && wid != W::Flamer {
                self.fx.push(Fx::Impact { p: end, big: wid == W::Sniper });
                if let Some(oi) = wob {
                    if best >= wt - 0.01 {
                        self.hit_crate(oi, wd.dmg.max(10.0) * 0.8);
                    }
                }
            }
        }
        let sniper = wid == W::Sniper;
        if e == P && self.net != NetSide::Off {
            self.out.push(crate::net::Msg::Shot { w: wid.id().into(), a: v3(mz), b: ends.iter().map(|x| v3(*x)).collect() });
        }
        if wid == W::Flamer {
            // jet de flammes : des braises le long du tir au lieu d'une traînée
            for end in &ends {
                for k in 1..=4 {
                    let p = mz + (*end - mz) * (k as f32 / 4.0) + Vec3::new(rand(-0.15, 0.15), rand(-0.1, 0.2), rand(-0.15, 0.15));
                    self.fx.push(Fx::Burst { p, color: if k % 2 == 0 { 0xffb347 } else { 0xff5a20 }, n: 2, speed: 1.5, life: 0.35, grav: -3.0 });
                }
            }
            ends.clear();
        }
        for end in &ends {
            let trail = if e == P { crate::progress::cos_color(&crate::progress::TRAILS, &self.trail, self.now) } else { None };
            let color = trail.unwrap_or(if sniper { 0xff6a8a } else if e == P { 0x7ff0ff } else { 0xff5577 });
            self.fx.push(Fx::Tracer { a: mz, b: *end, color, thick: if sniper { 2.2 } else { 1.0 }, life: if sniper { 0.25 } else { 0.09 } });
        }
        self.fx.push(Fx::Flash { p: mz, color: 0xffb060, intensity: 2.5, dur: 0.06, dist: 8.0 });
        self.fx.push(Fx::Smoke { p: mz, n: if wid == W::Shotgun { 4 } else { 2 }, size: if wid == W::Shotgun { 0.35 } else { 0.22 }, color: 0xb8b0a8 });
        self.fx.push(Fx::Sound(wid.id(), if e == P { 1.0 } else { 0.6 }));
        if any {
            self.f[e].hits += 1;
        }
        if any_head {
            self.f[e].heads += 1;
        }
        for (t, d, head) in hits {
            self.damage(t, d, Some(e), if head { "head" } else { "body" }, Some(o), Some(wid.id()));
        }
        for (k, bull) in target_hits {
            self.hit_target(k, bull, Some(e));
        }
        if e == P {
            self.vm_fire(wid);
            self.view.recoil = wd.kick;
            self.view.flash_t = 0.05;
            self.f[P].pitch = (self.f[P].pitch + 0.012 * wd.kick).min(1.5);
            if any {
                self.hud.hitmark = (0.22, any_head);
                self.fx.push(Fx::Sound(if any_head { "head" } else { "hit" }, 1.0));
            }
        }
        let f = &self.f[e];
        if wid != W::Pistol && f.s_ammo == 0 && (wid != W::Shotgun || f.s_mag == 0) {
            self.drop_special(e);
        }
        true
    }

    fn vm_fire(&mut self, w: W) {
        match w {
            W::Pistol => {
                self.view.slide = 0.1;
                self.fx.push(Fx::Shell { w });
            }
            W::Shotgun => {
                self.view.pump = 0.0;
                self.view.ejected = false;
            }
            W::Sniper => {
                self.view.bolt = 0.0;
                self.view.ejected = false;
            }
            W::Grenade => {
                self.view.drum_t += std::f32::consts::PI / 3.0;
                self.view.drum_step += 1;
                self.fx.push(Fx::Sound("drum", 1.0));
            }
            _ => {}
        }
    }

    fn drop_special(&mut self, e: usize) {
        if self.m.gun {
            let f = &mut self.f[e];
            let w = f.weapon;
            if w != W::Pistol {
                f.s_ammo = w.def().ammo;
                if w == W::Shotgun {
                    f.s_mag = W::Shotgun.def().tube;
                }
            }
            return;
        }
        let f = &mut self.f[e];
        f.special = None;
        f.s_ammo = 0;
        f.s_mag = 0;
        f.s_reload = false;
        f.weapon = W::Pistol;
        f.zoom = false;
        if e == P {
            self.view.swap_t = 0.25;
            self.toast("Arme vide : retour au pistolet");
        }
    }

    pub fn melee_attack(&mut self, e: usize) {
        let c = cfg();
        {
            let f = &mut self.f[e];
            f.s_reload = false;
            if f.reload_t > 0.0 {
                f.reload_t = 0.0;
            }
            f.melee_cd = c.melee_cd * if f.bot { 1.35 } else { 1.0 };
            f.punch_t = 0.3;
        }
        if e == P {
            self.view.punch_anim = 0.28;
        }
        let fw = self.f[e].forward();
        let ep = self.f[e].pos;
        let mut best = None;
        let mut bd = c.melee_range;
        for (i, t) in self.f.iter().enumerate() {
            if i == e || t.dead || t.ghost_t > 0.0 || !self.is_enemy(i, e) {
                continue;
            }
            let (dx, dz) = (t.pos.x - ep.x, t.pos.z - ep.z);
            let d = (dx * dx + dz * dz).sqrt();
            if d < bd && (t.pos.y - ep.y).abs() < 1.6 && (d < 0.6 || (dx * fw.x + dz * fw.z) / d > 0.45) {
                bd = d;
                best = Some(i);
            }
        }
        let front = ep + fw * 1.2 + Vec3::Y * 0.8;
        let mut crate_hit = false;
        for oi in 0..self.world.obs.len() {
            let o = &self.world.obs[oi];
            if o.brk.is_some() && !o.off && ((o.min + o.max) * 0.5).distance(front) < 1.4 {
                self.hit_crate(oi, 35.0);
                crate_hit = true;
            }
        }
        if let Some(b) = best {
            self.fx.push(Fx::Sound("punch", 1.0));
            self.fx.push(Fx::Burst { p: self.f[b].pos + Vec3::Y * 1.2, color: 0xffffff, n: 8, speed: 4.0, life: 0.3, grav: 9.0 });
            if e == P {
                self.hud.hitmark = (0.22, false);
                self.view.shake = self.view.shake.max(0.12);
            }
            let (dx, dz) = ((fw.x * 11.0 * 100.0).round() / 100.0, (fw.z * 11.0 * 100.0).round() / 100.0);
            self.kick(b, dx, dz, 4.5, false);
            let dmg = c.melee_dmg * if self.f[e].bot { 0.85 } else { 1.0 };
            self.damage(b, dmg, Some(e), "melee", Some(ep), Some("melee"));
        } else {
            self.fx.push(Fx::Sound(if crate_hit { "punch" } else { "whiff" }, 0.7));
        }
    }

    pub fn use_ability(&mut self, e: usize, dir: Vec3) {
        let ch = self.f[e].abil;
        self.f[e].abil_cd = ch.def().abil_cd;
        self.f[e].cast_t = 0.35;
        let o = if e == P {
            self.view.cast_anim = 0.35;
            self.cam_pos() + self.cam_rot() * Vec3::new(-0.15, -0.12, -0.9)
        } else {
            self.f[e].eye() + self.f[e].forward() * 0.7
        };
        match ch {
            Ch::Pyro => self.spawn_proj(PK::Fb, o, dir, Some(e)),
            Ch::Givre => self.spawn_proj(PK::Ice, o, dir, Some(e)),
            Ch::Ninja => {
                for a in [-0.07f32, 0.0, 0.07] {
                    self.spawn_proj(PK::Shur, o, Quat::from_rotation_y(a) * dir, Some(e));
                }
            }
            Ch::Vampire => self.spawn_proj(PK::Blood, o, dir, Some(e)),
            Ch::Tempete => self.arc_lightning(e, o, dir),
            Ch::Golem => self.golem_charge(e, dir),
            Ch::Spectre => self.blink(e, dir),
        }
    }

    pub fn use_ult(&mut self, e: usize, aim: Vec3) {
        if self.f[e].ult < 100.0 {
            return;
        }
        self.f[e].ult = 0.0;
        self.fx.push(Fx::Sound("ult", 1.0));
        match self.f[e].ultk {
            Ch::Pyro => self.f[e].met_q = Some(MetQ { pt: aim, n: 7, t: 0.3 }),
            Ch::Givre => {
                self.f[e].bliz_t = 5.0;
                self.f[e].bliz_tick = 0.0;
            }
            Ch::Ninja => self.f[e].invis_t = 5.0,
            Ch::Tempete => self.f[e].storm_q = Some(MetQ { pt: aim, n: 6, t: 0.35 }),
            Ch::Golem => self.quake(e),
            Ch::Spectre => self.f[e].ghost_t = 5.0,
            Ch::Vampire => self.f[e].bat_t = 6.0,
        }
        let ult = self.f[e].ultk.def().ult.clone();
        if e == P && self.net != NetSide::Off {
            self.out.push(crate::net::Msg::Ult);
        }
        if e == P {
            self.banner("ULTIME", &ult, 1.2, 3);
        } else {
            let t = format!("{} lance son ultime : {}", self.f[e].name, ult);
            self.feed_text(t);
        }
    }

    pub fn do_dash(&mut self, e: usize, dir: Vec3) {
        let c = cfg();
        let f = &mut self.f[e];
        f.dash_t = c.dash_time;
        f.dash_cd = c.dash_cd;
        f.dash_dir = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
        f.pad = false;
        let col = if e == P { crate::progress::cos_color(&crate::progress::TRAILS, &self.trail, self.now).unwrap_or(f.ch.def().color) } else { f.ch.def().color };
        let p = f.pos + Vec3::Y * 0.9;
        self.fx.push(Fx::Burst { p, color: col, n: 14, speed: 3.0, life: 0.45, grav: 0.0 });
        self.fx.push(Fx::Sound("dash", if e == P { 1.0 } else { 0.6 }));
    }

    /// Recul : appliqué ici, ou envoyé au joueur distant concerné.
    pub fn kick(&mut self, t: usize, dx: f32, dz: f32, up: f32, add: bool) {
        if self.f[t].remote {
            self.out.push(crate::net::Msg::Kick { t: self.f[t].slot, dx, dz, up, add });
            return;
        }
        let f = &mut self.f[t];
        f.vel.x += dx;
        f.vel.z += dz;
        f.vel.y = if add { f.vel.y.max(0.0) + up } else { f.vel.y.max(up) };
        f.on_ground = false;
        f.pad = true;
    }

    pub fn do_shield(&mut self, e: usize) {
        let c = cfg();
        self.f[e].shield_t = c.shield_time;
        self.f[e].shield_cd = c.shield_cd;
        self.fx.push(Fx::Sound("shield", 1.0));
    }

    pub fn start_reload(&mut self, e: usize) {
        let f = &mut self.f[e];
        if f.weapon == W::Shotgun {
            if !f.s_reload && f.s_mag < W::Shotgun.def().tube && f.s_ammo > 0 {
                f.s_reload = true;
                f.shell_t = 0.62;
                f.s_empty = f.s_mag == 0;
            }
            return;
        }
        if f.reload_t > 0.0 || f.ammo >= W::Pistol.def().mag || f.weapon != W::Pistol {
            return;
        }
        f.reload_t = W::Pistol.def().reload * if f.bot { 1.15 } else { 1.0 };
        if e == P {
            self.fx.push(Fx::Sound("reload", 1.0));
        }
    }

    pub fn aim_point_local(&self) -> Vec3 {
        let o = self.cam_pos();
        let d = self.f[P].look();
        let t = self.world.cast(o, d, 70.0).min(70.0);
        o + d * (t - 0.3)
    }

    // ------------------------------------------------------- projectiles

    pub fn spawn_proj(&mut self, kind: PK, o: Vec3, d: Vec3, owner: Option<usize>) {
        let s = kind.def();
        let mut vel = d * s.speed;
        if kind == PK::Gren {
            vel.y += 4.0;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.projs.push(Proj { id, kind, pos: o, vel, owner, life: 0.0, trail: 0.0 });
        if owner == Some(P) && self.net != NetSide::Off {
            self.out.push(crate::net::Msg::Proj { k: kind.id().into(), o: v3(o), d: v3(d) });
        }
        let snd = match kind {
            PK::Ice => "ice",
            PK::Shur => "shur",
            PK::Gren => "launcher",
            PK::Blood => "bite",
            _ => "whoosh",
        };
        self.fx.push(Fx::Sound(snd, 0.8));
    }

    fn update_projs(&mut self, dt: f32) {
        let mut i = self.projs.len();
        while i > 0 {
            i -= 1;
            let s = self.projs[i].kind.def();
            let kind = self.projs[i].kind;
            let owner = self.projs[i].owner;
            self.projs[i].life += dt;
            let mut boom = self.projs[i].life > s.life;
            let mut hit_f = None;
            for _ in 0..3 {
                if boom || hit_f.is_some() {
                    break;
                }
                let h = dt / 3.0;
                let p = &mut self.projs[i];
                let prev = p.pos;
                p.vel.y -= s.grav * h;
                p.pos += p.vel * h;
                let pl = HALF - 0.15;
                for a in [0usize, 2] {
                    if p.pos[a].abs() > pl {
                        if s.bounce {
                            p.pos[a] = p.pos[a].signum() * pl;
                            p.vel[a] *= -0.55;
                        } else {
                            boom = true;
                        }
                    }
                }
                if p.pos.y < 0.15 && p.pos.y > -1.0 && !self.world.over_void(p.pos.x, p.pos.z) {
                    if s.bounce {
                        p.pos.y = 0.15;
                        p.vel.y = if p.vel.y.abs() > 1.5 { p.vel.y.abs() * 0.48 } else { 0.0 };
                        p.vel.x *= 0.72;
                        p.vel.z *= 0.72;
                    } else {
                        boom = true;
                    }
                }
                let pp = p.pos;
                let hit_ob = self.world.obs.iter().position(|o| {
                    !o.off && pp.x > o.min.x - 0.15 && pp.x < o.max.x + 0.15 && pp.y > o.min.y - 0.15 && pp.y < o.max.y + 0.15 && pp.z > o.min.z - 0.15 && pp.z < o.max.z + 0.15
                });
                if let Some(oi) = hit_ob {
                    if s.bounce {
                        let (omin, omax) = (self.world.obs[oi].min, self.world.obs[oi].max);
                        let p = &mut self.projs[i];
                        p.pos = prev;
                        if prev.y >= omax.y - 0.02 {
                            p.vel.y = if p.vel.y.abs() > 1.5 { p.vel.y.abs() * 0.48 } else { 0.0 };
                            p.vel.x *= 0.72;
                            p.vel.z *= 0.72;
                            p.pos.y = p.pos.y.max(omax.y + 0.15);
                        } else if prev.y <= omin.y + 0.02 {
                            p.vel.y = -p.vel.y.abs() * 0.5;
                        } else {
                            if prev.x <= omin.x - 0.14 || prev.x >= omax.x + 0.14 {
                                p.vel.x *= -0.55;
                            }
                            if prev.z <= omin.z - 0.14 || prev.z >= omax.z + 0.14 {
                                p.vel.z *= -0.55;
                            }
                        }
                    } else {
                        if s.hit.is_some() && !owner.is_some_and(|o| self.f[o].remote) {
                            self.hit_crate(oi, 20.0);
                        }
                        boom = true;
                    }
                }
                let pp = self.projs[i].pos;
                for (fi, f) in self.f.iter().enumerate() {
                    if Some(fi) == owner || f.dead || f.ghost_t > 0.0 || owner.is_some_and(|o| self.same_team(fi, o)) {
                        continue;
                    }
                    let hr = if kind == PK::Gren { 0.7 } else { 0.6 };
                    if pp.x > f.pos.x - hr && pp.x < f.pos.x + hr && pp.z > f.pos.z - hr && pp.z < f.pos.z + hr && pp.y > f.pos.y - 0.25 && pp.y < f.pos.y + 2.05 {
                        hit_f = Some(fi);
                        break;
                    }
                }
            }
            if self.m.training && !boom && hit_f.is_none() {
                let pp = self.projs[i].pos;
                if let Some(k) = self.m.train.targets.iter().position(|t| t.alive && t.c.distance(pp) < 0.75) {
                    if s.hit.is_some() {
                        self.hit_target(k, false, owner);
                    }
                    boom = true;
                }
            }
            self.projs[i].trail -= dt;
            if self.projs[i].trail <= 0.0 {
                self.projs[i].trail = 0.025;
                self.fx.push(Fx::Burst { p: self.projs[i].pos, color: s.color, n: 1, speed: 1.2, life: 0.35, grav: -2.0 });
            }
            let pos = self.projs[i].pos;
            if let (Some(t), Some(h)) = (hit_f, s.hit) {
                self.fx.push(Fx::Burst { p: pos, color: s.color, n: 8, speed: 4.0, life: 0.4, grav: 9.0 });
                let real = self.damage(t, h.dmg, owner, kind.id(), Some(pos), None);
                if kind == PK::Blood {
                    if let Some(o) = owner {
                        self.heal(o, real);
                    }
                }
                if h.slow > 0.0 {
                    self.f[t].slow_t = self.f[t].slow_t.max(h.slow);
                }
                if owner == Some(P) {
                    self.hud.hitmark = (0.22, false);
                }
                self.projs.remove(i);
                continue;
            }
            if hit_f.is_some() && s.boom.is_some() {
                boom = true;
            }
            if boom {
                if let Some(b) = s.boom {
                    self.explode(pos, owner, b, kind);
                } else {
                    self.fx.push(Fx::Burst { p: pos, color: s.color, n: 6, speed: 3.0, life: 0.3, grav: 9.0 });
                }
                self.projs.remove(i);
            }
        }
    }

    fn explode(&mut self, pos: Vec3, owner: Option<usize>, b: crate::data::Boom, kind: PK) {
        let color = match kind {
            PK::Met => 0xff5a20,
            PK::Gren => 0x9dff7a,
            _ => 0xff7a2e,
        };
        self.fx.push(Fx::Explosion { p: pos, r: b.r, color });
        self.fx.push(Fx::Sound("boom", 1.0));
        for fi in 0..self.f.len() {
            if self.f[fi].dead {
                continue;
            }
            if let Some(o) = owner {
                if fi != o && self.same_team(fi, o) {
                    continue;
                }
            }
            let f = &self.f[fi];
            let c = Vec3::new(pos.x.clamp(f.pos.x - 0.42, f.pos.x + 0.42), pos.y.clamp(f.pos.y, f.pos.y + 1.9), pos.z.clamp(f.pos.z - 0.42, f.pos.z + 0.42));
            let d = pos.distance(c);
            if d >= b.r {
                continue;
            }
            let fall = 1.0 - d / b.r;
            let mut dir = Vec3::new(f.pos.x - pos.x, 0.0, f.pos.z - pos.z);
            if dir.length_squared() < 1e-4 {
                dir = -f.forward();
            }
            let dir = dir.normalize();
            let kb = if Some(fi) == owner { 0.9 } else { 1.0 };
            let remote_owner = owner.is_some_and(|o| self.f[o].remote);
            if !remote_owner {
                let d = dir * b.kb * fall * kb;
                self.kick(fi, d.x, d.z, 8.5 * fall * kb, true);
            }
            if Some(fi) != owner {
                self.damage(fi, (b.dmg * fall).max(8.0), owner, kind.id(), Some(pos), None);
            }
            if fi == P {
                self.view.shake = self.view.shake.max(0.35 * fall + 0.1);
            }
        }
        for oi in 0..self.world.obs.len() {
            let o = &self.world.obs[oi];
            if o.brk.is_some() && !o.off && ((o.min + o.max) * 0.5).distance(pos) < b.r + 0.8 && !owner.is_some_and(|o| self.f[o].remote) {
                self.hit_crate(oi, 60.0);
            }
        }
        if self.m.training {
            let hit: Vec<usize> = self.m.train.targets.iter().enumerate().filter(|(_, t)| t.alive && t.c.distance(pos) < b.r).map(|(k, _)| k).collect();
            for k in hit {
                self.hit_target(k, false, owner);
            }
        }
        let dp = self.f[P].pos.distance(pos);
        if dp < 14.0 {
            self.view.shake = self.view.shake.max(0.25 * (1.0 - dp / 14.0));
        }
    }

    // ------------------------------------------------------- combattants

    pub fn tick_f(&mut self, e: usize, dt: f32) {
        let live = !self.m.round_over && self.m.freeze_t <= 0.0;
        let tr = if self.m.training { 3.0 } else { 1.0 };
        let ug = if self.m.training { 8.0 } else { 0.5 };
        let f = &mut self.f[e];
        f.dash_cd -= dt * tr;
        f.abil_cd -= dt * tr;
        f.shield_t -= dt;
        f.shield_cd -= dt * tr;
        f.melee_cd -= dt;
        f.shoot_cd -= dt;
        f.flash -= dt;
        f.jump_buf -= dt;
        f.slow_t -= dt;
        f.punch_t -= dt;
        f.cast_t -= dt;
        if f.bliz_t > 0.0 {
            f.bliz_t -= dt;
        }
        if f.invis_t > 0.0 {
            f.invis_t -= dt;
        }
        f.ghost_t -= dt;
        f.bat_t -= dt;
        f.charge_t -= dt;
        if f.reload_t > 0.0 {
            f.reload_t -= dt;
            if f.reload_t <= 0.0 {
                f.ammo = W::Pistol.def().mag;
                f.reload_t = 0.0;
            }
        }
        let mut pumped = false;
        if f.s_reload {
            if f.weapon != W::Shotgun || f.dead {
                f.s_reload = false;
            } else {
                f.shell_t -= dt;
                if f.shell_t <= 0.0 {
                    f.s_mag += 1;
                    f.s_ammo = f.s_ammo.saturating_sub(1);
                    f.shell_t = 0.5;
                    if f.s_mag >= W::Shotgun.def().tube || f.s_ammo == 0 {
                        f.s_reload = false;
                        pumped = f.s_empty;
                    }
                }
            }
        }
        if !f.dead && live {
            f.ult = (f.ult + dt * ug).min(100.0);
        }
        if pumped && e == P {
            self.view.pump = 0.0;
            self.view.ejected = true;
        }
        self.tick_powers(e, dt);
        if let Some(mut q) = self.f[e].met_q.take() {
            q.t -= dt;
            if q.t <= 0.0 {
                q.t = 0.18;
                q.n -= 1;
                let o = Vec3::new(q.pt.x + rand(-3.5, 3.5), q.pt.y + 26.0, q.pt.z + rand(-3.5, 3.5));
                let d = Vec3::new(rand(-0.08, 0.08), -1.0, rand(-0.08, 0.08)).normalize();
                self.spawn_proj(PK::Met, o, d, Some(e));
            }
            if q.n > 0 {
                self.f[e].met_q = Some(q);
            }
        }
    }

    pub fn move_toward(&mut self, e: usize, wx: f32, wz: f32, speed: f32, dt: f32) {
        let on_ice = self.world.on_ice(self.f[e].pos);
        let f = &mut self.f[e];
        if f.dash_t > 0.0 {
            return;
        }
        let sp = speed * if f.slow_t > 0.0 { 0.55 } else { 1.0 } * if f.invis_t > 0.0 || f.ghost_t > 0.0 { 1.3 } else { 1.0 };
        let accel = if f.on_ground { if on_ice { 1.7 } else { 14.0 } } else if f.pad { 0.6 } else { 3.0 };
        let k = (accel * dt).min(1.0);
        f.vel.x += (wx * sp - f.vel.x) * k;
        f.vel.z += (wz * sp - f.vel.z) * k;
    }

    pub fn physics(&mut self, e: usize, dt: f32) {
        let c = cfg();
        let g = self.gravity;
        let fell = {
            let f = &mut self.f[e];
            if f.dash_t > 0.0 {
                f.dash_t -= dt;
                f.vel.x = f.dash_dir.x * c.dash_speed;
                f.vel.z = f.dash_dir.z * c.dash_speed;
                f.vel.y = f.vel.y.max(0.0);
            } else {
                f.vel.y -= g * dt;
            }
            let fell = self.world.step(&mut Body { pos: &mut f.pos, vel: &mut f.vel, on_ground: &mut f.on_ground }, dt);
            if f.on_ground {
                f.pad = false;
                f.jumps = 0;
            }
            fell
        };
        if fell && !self.f[e].dead {
            let p = self.f[e].pos;
            self.damage(e, 9999.0, None, "void", Some(p), None);
        }
    }

    fn separate_all(&mut self) {
        let n = self.f.len();
        for i in 0..n {
            for j in i + 1..n {
                if self.f[i].dead || self.f[j].dead {
                    continue;
                }
                let (a, b) = (self.f[i].pos, self.f[j].pos);
                let (dx, dz) = (b.x - a.x, b.z - a.z);
                let d = (dx * dx + dz * dz).sqrt();
                if d < 0.8 && d > 1e-4 && (a.y - b.y).abs() < 1.7 {
                    let p = (0.8 - d) / 2.0;
                    self.f[i].pos.x -= dx / d * p;
                    self.f[i].pos.z -= dz / d * p;
                    self.f[j].pos.x += dx / d * p;
                    self.f[j].pos.z += dz / d * p;
                }
            }
        }
    }

    // ------------------------------------------------------- joueur local

    pub fn update_local(&mut self, dt: f32, inp: &mut Input) {
        self.tick_f(P, dt);
        if self.f[P].dead {
            self.f[P].dead_t += dt;
            inp.dash = false;
            inp.abil = false;
            inp.shield = false;
            inp.melee = false;
            inp.ult = false;
            inp.reload = false;
            inp.w1 = false;
            inp.w2 = false;
            inp.swap = false;
            return;
        }
        let frozen = self.frozen();
        let (mut fz, mut rx) = (0.0f32, 0.0f32);
        if inp.fwd {
            fz += 1.0;
        }
        if inp.back {
            fz -= 1.0;
        }
        if inp.right {
            rx += 1.0;
        }
        if inp.left {
            rx -= 1.0;
        }
        if inp.jump {
            self.f[P].jump_buf = 0.15;
            inp.jump = false;
        }
        let (sy, cy) = (self.f[P].yaw.sin(), self.f[P].yaw.cos());
        let (mut wx, mut wz) = (-sy * fz + cy * rx, -cy * fz - sy * rx);
        let wl = (wx * wx + wz * wz).sqrt();
        if wl > 0.0 {
            wx /= wl;
            wz /= wl;
        }
        if frozen {
            wx = 0.0;
            wz = 0.0;
        }
        let speed = self.f[P].ch.def().speed * if self.f[P].zoom { 0.6 } else { 1.0 };
        self.move_toward(P, wx, wz, speed, dt);
        let c = cfg();
        if !frozen && self.f[P].jump_buf > 0.0 {
            let f = &mut self.f[P];
            if f.on_ground {
                f.vel.y = c.jump;
                f.on_ground = false;
                f.jumps = 1;
                f.jump_buf = 0.0;
                self.fx.push(Fx::Sound("jump", 1.0));
            } else if f.ch == Ch::Ninja && f.jumps < 2 {
                f.vel.y = c.jump * 0.92;
                f.jumps = 2;
                f.jump_buf = 0.0;
                f.pad = false;
                let p = f.pos;
                self.fx.push(Fx::Burst { p, color: 0xb48cff, n: 8, speed: 3.0, life: 0.3, grav: 0.0 });
                self.fx.push(Fx::Sound("jump", 1.0));
            }
        }
        self.f[P].zoom = inp.right_down && self.f[P].weapon == W::Sniper && !frozen;
        if !frozen {
            if inp.dash && self.f[P].dash_cd <= 0.0 {
                let d = if wl > 0.0 { Vec3::new(wx, 0.0, wz) } else { self.f[P].forward() };
                self.do_dash(P, d);
            }
            if inp.shield && self.f[P].shield_cd <= 0.0 {
                self.do_shield(P);
            }
            if inp.abil && self.f[P].abil_cd <= 0.0 {
                let d = self.f[P].look();
                self.use_ability(P, d);
            }
            if inp.ult {
                if self.f[P].ult >= 100.0 {
                    let a = self.aim_point_local();
                    self.use_ult(P, a);
                } else {
                    let t = format!("Ultime pas encore prêt ({} %)", self.f[P].ult.floor());
                    self.toast(&t);
                }
            }
            if inp.melee && self.f[P].melee_cd <= 0.0 {
                self.melee_attack(P);
            }
            if inp.reload {
                self.start_reload(P);
            }
            if self.m.gun {
                inp.w1 = false;
                inp.w2 = false;
                inp.swap = false;
            }
            let f = &mut self.f[P];
            if inp.w1 && f.weapon != W::Pistol {
                f.weapon = W::Pistol;
                self.view.swap_t = 0.25;
                f.shoot_cd = f.shoot_cd.max(0.2);
            }
            if inp.w2 {
                if let Some(s) = f.special.filter(|&s| s != f.weapon) {
                    f.weapon = s;
                    f.reload_t = 0.0;
                    self.view.swap_t = 0.25;
                    f.shoot_cd = f.shoot_cd.max(0.25);
                }
            }
            if inp.swap {
                if f.weapon != W::Pistol {
                    f.weapon = W::Pistol;
                    self.view.swap_t = 0.25;
                } else if let Some(s) = f.special {
                    f.weapon = s;
                    f.reload_t = 0.0;
                    self.view.swap_t = 0.25;
                    f.shoot_cd = f.shoot_cd.max(0.25);
                }
            }
            if inp.mouse_down && self.f[P].shoot_cd <= 0.0 && self.f[P].reload_t <= 0.0 && self.view.swap_t <= 0.05 {
                let d = self.f[P].look();
                let w = self.f[P].weapon;
                if !self.fire_weapon(P, d, 0.0) && (w == W::Pistol || w == W::Shotgun) {
                    self.start_reload(P);
                }
            }
            let f = &self.f[P];
            if f.weapon == W::Pistol && f.ammo == 0 && f.reload_t <= 0.0 {
                self.start_reload(P);
            }
            let f = &self.f[P];
            if f.weapon == W::Shotgun && f.s_mag == 0 && f.s_ammo > 0 && f.shoot_cd <= 0.1 {
                self.start_reload(P);
            }
        }
        inp.dash = false;
        inp.abil = false;
        inp.shield = false;
        inp.melee = false;
        inp.ult = false;
        inp.reload = false;
        inp.w1 = false;
        inp.w2 = false;
        inp.swap = false;
    }

    // ------------------------------------------------------- monde

    fn update_world(&mut self, dt: f32) {
        let mm = self.mm();
        for pd in &mm.pads {
            let (x, y, z, tx, tz, th) = (pd[0], pd[1], pd[2], pd[3], pd[4], pd[5]);
            for i in 0..self.f.len() {
                let e = &self.f[i];
                if e.dead || e.remote || (e.pos.y - y).abs() > 0.3 || e.vel.y > 0.5 {
                    continue;
                }
                if ((e.pos.x - x).powi(2) + (e.pos.z - z).powi(2)).sqrt() > 1.15 {
                    continue;
                }
                let g = self.gravity;
                let vy = (2.0 * g * (th - y + 1.5)).sqrt();
                let t = (vy + (vy * vy - 2.0 * g * (th - y)).max(0.0).sqrt()) / g;
                let e = &mut self.f[i];
                e.vel = Vec3::new((tx - e.pos.x) / t, vy, (tz - e.pos.z) / t);
                e.pos.y = y + 0.05;
                e.on_ground = false;
                e.pad = true;
                e.dash_t = 0.0;
                self.fx.push(Fx::Sound("pad", if i == P { 1.0 } else { 0.5 }));
                self.fx.push(Fx::Burst { p: Vec3::new(x, y + 0.3, z), color: 0x3fe0ff, n: 12, speed: 5.0, life: 0.5, grav: 2.0 });
            }
        }
        for k in 0..self.packs.len() {
            if !self.packs[k].active {
                self.packs[k].t -= dt;
                if self.packs[k].t <= 0.0 {
                    self.packs[k].active = true;
                }
                continue;
            }
            let pp = self.packs[k].pos;
            for i in 0..self.f.len() {
                let e = &self.f[i];
                if e.dead || e.remote || e.hp >= e.max_hp {
                    continue;
                }
                if ((e.pos.x - pp.x).powi(2) + (e.pos.z - pp.z).powi(2)).sqrt() < 1.2 && (e.pos.y - pp.y).abs() < 1.2 {
                    let gain = 40.0f32.min(e.max_hp - e.hp);
                    self.f[i].hp += gain;
                    self.packs[k].active = false;
                    self.packs[k].t = 15.0;
                    if self.net != NetSide::Off {
                        self.out.push(crate::net::Msg::Pick { k: 0, i: k as u16 });
                    }
                    self.fx.push(Fx::Burst { p: pp + Vec3::Y * 0.8, color: 0x5dff9a, n: 14, speed: 4.0, life: 0.6, grav: 2.0 });
                    if i == P {
                        self.fx.push(Fx::Sound("pickup", 1.0));
                        self.toast(&format!("+{} PV", gain.round()));
                    }
                    break;
                }
            }
        }
        for k in 0..self.wsp.len() {
            if !self.wsp[k].active {
                self.wsp[k].t -= dt;
                if self.wsp[k].t <= 0.0 {
                    self.wsp[k].active = true;
                }
                continue;
            }
            let (wp, w) = (self.wsp[k].pos, self.wsp[k].w);
            for i in 0..self.f.len() {
                let e = &self.f[i];
                if e.dead || e.remote {
                    continue;
                }
                if ((e.pos.x - wp.x).powi(2) + (e.pos.z - wp.z).powi(2)).sqrt() < 1.3 && (e.pos.y - wp.y).abs() < 1.4 {
                    let wd = w.def();
                    let e = &mut self.f[i];
                    e.special = Some(w);
                    e.s_ammo = wd.ammo;
                    e.s_mag = 0;
                    e.s_reload = false;
                    if w == W::Shotgun {
                        e.s_mag = wd.tube;
                        e.s_ammo -= e.s_mag;
                    }
                    e.weapon = w;
                    e.reload_t = 0.0;
                    self.wsp[k].active = false;
                    self.wsp[k].t = 20.0;
                    if self.net != NetSide::Off {
                        self.out.push(crate::net::Msg::Pick { k: 1, i: k as u16 });
                    }
                    self.fx.push(Fx::Burst { p: wp + Vec3::Y, color: wd.color, n: 14, speed: 4.0, life: 0.6, grav: 2.0 });
                    if i == P {
                        if w == W::Grenade {
                            self.view.drum = 0.0;
                            self.view.drum_t = 0.0;
                            self.view.drum_v = 0.0;
                            self.view.drum_step = 0;
                        }
                        self.fx.push(Fx::Sound("weapon", 1.0));
                        self.view.swap_t = 0.3;
                        self.toast(&format!("{} : {} tirs", wd.name, wd.ammo));
                    }
                    break;
                }
            }
        }
        if !self.m.rounds {
            for oi in 0..self.world.obs.len() {
                if self.world.obs[oi].off {
                    self.world.obs[oi].t -= dt;
                    if self.world.obs[oi].t <= 0.0 && !self.f.iter().any(|f| !f.dead && self.world.overlaps_any(f.pos, oi) || false) {
                        let o = &mut self.world.obs[oi];
                        let free = true;
                        if free {
                            o.off = false;
                            o.hp = 50.0;
                        }
                    }
                }
            }
        }
        for i in 0..self.f.len() {
            if self.f[i].dead || !self.match_live() {
                continue;
            }
            if self.world.in_lava(self.f[i].pos) {
                self.f[i].lava_t -= dt;
                if self.f[i].lava_t <= 0.0 {
                    self.f[i].lava_t = 0.25;
                    let p = self.f[i].pos;
                    self.fx.push(Fx::Burst { p: Vec3::new(p.x, 0.3, p.z), color: 0xff8a2e, n: 4, speed: 3.0, life: 0.4, grav: -1.0 });
                    self.damage(i, 5.0, None, "lava", Some(p), None);
                }
            } else {
                self.f[i].lava_t = 0.0;
            }
            let p = self.f[i].pos;
            if self.m.zone && (p.x * p.x + p.z * p.z).sqrt() > self.m.zone_r {
                self.f[i].zone_t -= dt;
                if self.f[i].zone_t <= 0.0 {
                    self.f[i].zone_t = 0.5;
                    self.damage(i, 4.0, None, "zone", Some(p), None);
                }
            } else {
                self.f[i].zone_t = 0.0;
            }
        }
        if self.m.zone {
            self.m.zone_r = 46.0 - ((self.m.round_t - 6.0) / 65.0).clamp(0.0, 1.0) * 40.0;
        }
        for c in 0..self.f.len() {
            if self.f[c].dead || self.f[c].bliz_t <= 0.0 {
                continue;
            }
            for v in 0..self.f.len() {
                if self.f[v].dead || !self.is_enemy(v, c) || self.f[v].pos.distance(self.f[c].pos) > 10.0 {
                    continue;
                }
                self.f[v].slow_t = self.f[v].slow_t.max(0.4);
                self.f[v].bliz_tick -= dt;
                if self.f[v].bliz_tick <= 0.0 {
                    self.f[v].bliz_tick = 0.5;
                    let cp = self.f[c].pos;
                    self.damage(v, 6.0, Some(c), "blizzard", Some(cp), None);
                }
            }
        }
    }

    fn respawn(&mut self, dt: f32) {
        if self.m.rounds || self.m.over {
            return;
        }
        let mm = self.mm();
        for i in 0..self.f.len() {
            if !self.f[i].dead || self.f[i].remote {
                continue;
            }
            self.f[i].respawn_t -= dt;
            if self.f[i].respawn_t <= 0.0 {
                let mut best = mm.spawns[0];
                let mut bs = -1.0;
                for sp in &mm.spawns {
                    let mut md = 1e9f32;
                    for j in 0..self.f.len() {
                        if j == i || self.f[j].dead || !self.is_enemy(j, i) {
                            continue;
                        }
                        md = md.min(((self.f[j].pos.x - sp[0]).powi(2) + (self.f[j].pos.z - sp[2]).powi(2)).sqrt());
                    }
                    if md > bs {
                        bs = md;
                        best = *sp;
                    }
                }
                let f = &mut self.f[i];
                let ult = f.ult;
                f.reset_state();
                f.ult = ult;
                f.place_at(best);
                f.shield_t = 1.2;
                if i == P && self.net != NetSide::Off {
                    self.out.push(crate::net::Msg::Resp { p: best });
                }
                if i == P {
                    self.view.eye_off = cfg().eye;
                    self.view.roll = 0.0;
                }
            }
        }
    }

    fn check_round_end(&mut self) {
        if !self.m.rounds || self.m.round_over || self.m.over {
            return;
        }
        let alive: Vec<usize> = (0..self.f.len()).filter(|&i| !self.f[i].dead && !self.f[i].gone).collect();
        if alive.len() > 1 {
            return;
        }
        let w = alive.first().copied();
        if self.net == NetSide::Host {
            self.out.push(crate::net::Msg::RoundEnd { w: w.map(|w| self.f[w].slot) });
        }
        self.round_end(w);
    }

    pub fn round_end(&mut self, w: Option<usize>) {
        if self.m.round_over || self.m.over {
            return;
        }
        self.m.round_over = true;
        self.m.round_timer = 3.0;
        if let Some(w) = w {
            self.m.round_wins[w] += 1;
        }
        let last = w.is_some_and(|w| self.m.round_wins[w] >= self.m.win);
        match w {
            None => self.banner("MANCHE NULLE", "Personne ne reste debout", 2.2, 0),
            Some(P) => {
                self.banner(if last { "VICTOIRE" } else { "MANCHE GAGNÉE" }, if last { "Tu remportes la partie" } else { "Bien joué" }, 2.4, 1);
                self.fx.push(Fx::Sound("kill", 1.0));
            }
            Some(o) => {
                let sub = format!("{}{}", self.f[o].name, if last { " remporte la partie" } else { " gagne la manche" });
                self.banner(if last { "DÉFAITE" } else { "MANCHE PERDUE" }, &sub, 2.4, 2);
            }
        }
    }

    fn check_match_end(&mut self) {
        if self.m.over || self.m.rounds || self.m.training {
            return;
        }
        if self.m.ctf {
            for t in [0, 1] {
                if self.m.caps[t as usize] >= self.m.win {
                    self.end_match(Winner::Team(t));
                    return;
                }
            }
            return;
        }
        if self.m.koth {
            if let Some(i) = (0..self.f.len()).find(|&i| self.m.kp[i] >= self.m.win as f32) {
                self.end_match(Winner::Fighter(i));
            }
            return;
        }
        if self.m.teams {
            for t in [0, 1] {
                if self.team_score(t) >= self.m.win {
                    self.end_match(Winner::Team(t));
                    return;
                }
            }
        } else if let Some(w) = (0..self.f.len()).find(|&i| self.f[i].kills >= self.m.win) {
            self.end_match(Winner::Fighter(w));
        }
    }

    pub fn i_won(&self) -> bool {
        match self.m.winner {
            Winner::Fighter(i) => i == P,
            Winner::Team(t) => t == self.f[P].team,
            Winner::None => false,
        }
    }

    pub fn end_match(&mut self, w: Winner) {
        if self.m.over {
            return;
        }
        if self.net == NetSide::Host {
            let (kind, v) = match w {
                Winner::None => (0, 0),
                Winner::Fighter(i) => (1, self.f[i].slot as i32),
                Winner::Team(t) => (2, t),
            };
            self.out.push(crate::net::Msg::End { kind, v });
        }
        self.m.over = true;
        self.m.over_t = 2.6;
        self.m.winner = w.clone();
        let iw = self.i_won();
        if self.m.training {
            let s = format!("{} points", self.m.train.score);
            self.banner(if self.m.train.inf { "ENTRAÎNEMENT TERMINÉ" } else { "TEMPS ÉCOULÉ" }, &s, 2.4, 3);
            return;
        }
        if !self.m.rounds {
            let sub = if iw {
                "Tu remportes la partie".to_string()
            } else {
                match w {
                    Winner::Fighter(i) => format!("{} remporte la partie", self.f[i].name),
                    Winner::Team(_) => "L’équipe adverse gagne".into(),
                    Winner::None => "Partie terminée".into(),
                }
            };
            self.banner(if iw { "VICTOIRE" } else { "DÉFAITE" }, &sub, 2.4, if iw { 1 } else { 2 });
            self.fx.push(Fx::Sound(if iw { "kill" } else { "lose" }, 1.0));
        }
    }

    /// Une image de jeu (updateMatch du jeu web).
    pub fn update(&mut self, dt: f32, inp: &mut Input) {
        self.now += dt;
        if self.m.freeze_t > 0.0 {
            self.m.freeze_t -= dt;
            if self.m.freeze_t <= 0.0 && !self.m.round_over && !self.m.over {
                self.banner("COMBAT !", "", 0.8, 3);
                if self.m.training {
                    self.banner("C’EST PARTI", "", 0.8, 3);
                }
                self.fx.push(Fx::Sound("go", 1.0));
            }
        }
        if !self.m.round_over && self.m.freeze_t <= 0.0 {
            self.m.round_t += dt;
        }
        if self.m.training && self.m.freeze_t <= 0.0 && !self.m.over {
            self.m.train.played += dt;
            if !self.m.train.inf {
                self.m.train.t -= dt;
                if self.m.train.t <= 0.0 {
                    self.end_match(Winner::Fighter(P));
                }
            }
        }
        if !self.f[P].bot {
            self.update_local(dt, inp);
        }
        for i in 0..self.f.len() {
            if self.f[i].bot {
                crate::bots::update_bot(self, i, dt);
                self.physics(i, dt);
            } else if self.f[i].remote {
                self.tick_f(i, dt);
                let f = &mut self.f[i];
                f.net_tgt += f.vel * dt;
                if f.net_tgt.distance(f.pos) > 6.0 {
                    f.pos = f.net_tgt;
                } else {
                    f.pos += (f.net_tgt - f.pos) * (dt * 14.0).min(1.0);
                }
            }
        }
        if !self.f[P].bot {
            self.physics(P, dt);
        }
        self.separate_all();
        self.update_gun_game();
        self.update_world(dt);
        self.update_projs(dt);
        let auth = self.net != NetSide::Guest;
        if auth {
            self.update_objectives(dt);
        }
        if self.m.training {
            self.update_targets();
        }
        self.respawn(dt);
        if self.m.rounds && auth {
            self.check_round_end();
        }
        if auth {
            self.check_match_end();
        }
        if self.m.round_over && !self.m.over && auth {
            self.m.round_timer -= dt;
            if self.m.round_timer <= 0.0 {
                if let Some(top) = (0..self.f.len()).find(|&i| self.m.round_wins[i] >= self.m.win) {
                    self.end_match(Winner::Fighter(top));
                } else {
                    let n = self.m.round + 1;
                    self.start_round(n);
                }
            }
        }
        if self.m.over {
            self.m.over_t -= dt;
            if self.m.over_t <= 0.0 {
                self.m.show_over = true;
            }
        }
        // minuteries d'interface
        let h = &mut self.hud;
        h.banner.2 -= dt;
        h.toast.1 -= dt;
        h.vign = (h.vign - dt * 1.2).max(0.0);
        h.dmg_dir.1 -= dt;
        h.hitmark.0 -= dt;
        for it in &mut h.feed {
            it.t -= dt;
        }
        h.feed.retain(|it| it.t > 0.0);
    }
}
