//! Données exportées du jeu web (assets/web/meta.json) : cartes, règles, modèles.

use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub sky: [u32; 3],
    pub fog: (u32, f32, f32),
    pub hemi: (u32, u32, f32),
    pub sun: (u32, f32),
    pub stars: f32,
    pub sun_pos: [f32; 3],
}

#[derive(Deserialize, Clone)]
pub struct SpriteMeta {
    pub p: [f32; 3],
    pub s: [f32; 2],
    pub c: u32,
    pub o: f32,
    pub tex: String,
    pub add: bool,
    pub kind: String,
    pub parent: Option<String>,
}

#[derive(Deserialize, Clone)]
pub struct AmbientMeta {
    pub color: u32,
    pub size: f32,
    pub vy: f32,
    pub count: usize,
    pub add: bool,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MapMeta {
    pub name: String,
    pub gravity: f32,
    pub spawns: Vec<[f32; 3]>,
    pub bases: Vec<[f32; 3]>,
    pub hills: Vec<[f32; 3]>,
    pub menu_bot: [f32; 3],
    pub theme: Theme,
    pub obstacles: Vec<[f32; 8]>,
    pub pads: Vec<[f32; 6]>,
    pub packs: Vec<[f32; 3]>,
    pub wspawns: Vec<(String, f32, f32, f32)>,
    pub lavas: Vec<[f32; 4]>,
    pub ices: Vec<[f32; 3]>,
    pub voids: Vec<[f32; 4]>,
    pub bridges: Vec<[f32; 4]>,
    pub nav: Vec<(f32, f32, Vec<usize>)>,
    pub sprites: Vec<SpriteMeta>,
    pub ambient: Option<AmbientMeta>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Cfg {
    pub gravity: f32,
    pub jump: f32,
    pub dash_speed: f32,
    pub dash_time: f32,
    pub dash_cd: f32,
    pub shield_time: f32,
    pub shield_cd: f32,
    pub melee_cd: f32,
    pub melee_dmg: f32,
    pub melee_range: f32,
    pub eye: f32,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CharDef {
    pub name: String,
    pub color: u32,
    pub hp: f32,
    pub speed: f32,
    pub abil: String,
    pub abil_cd: f32,
    pub ult: String,
}

#[derive(Deserialize, Clone, Default)]
pub struct WeaponDef {
    pub name: String,
    #[serde(default)]
    pub dmg: f32,
    #[serde(default = "one")]
    pub head: f32,
    pub rate: f32,
    #[serde(default)]
    pub spread: f32,
    #[serde(default)]
    pub mag: u32,
    #[serde(default)]
    pub reload: f32,
    #[serde(default)]
    pub ammo: u32,
    #[serde(default)]
    pub tube: u32,
    #[serde(default = "one_u")]
    pub pellets: u32,
    pub color: u32,
    #[serde(default)]
    pub falloff: f32,
    #[serde(default)]
    pub kick: f32,
    #[serde(default)]
    pub proj: bool,
    /// Portée maximale (lance-flammes) ; 0 = illimitée.
    #[serde(default)]
    pub range: f32,
}
fn one() -> f32 {
    1.0
}
fn one_u() -> u32 {
    1
}

#[derive(Deserialize, Clone)]
pub struct ModeDef {
    pub name: String,
    pub desc: String,
    #[serde(default)]
    pub rounds: bool,
    #[serde(default)]
    pub win: u32,
    #[serde(default)]
    pub teams: bool,
    #[serde(default)]
    pub bots: u32,
    #[serde(default)]
    pub zone: bool,
    #[serde(default)]
    pub training: bool,
    #[serde(default)]
    pub ctf: bool,
    #[serde(default)]
    pub koth: bool,
    #[serde(default)]
    pub gun: bool,
}

#[derive(Deserialize, Clone, Copy)]
pub struct DiffDef {
    pub spread: f32,
    pub react: f32,
    pub fire: f32,
    pub aggr: f32,
    pub abil: f32,
    pub dodge: f32,
    pub jump: f32,
    pub pref: f32,
}

#[derive(Deserialize, Clone, Copy)]
pub struct Boom {
    pub r: f32,
    pub dmg: f32,
    pub kb: f32,
}
#[derive(Deserialize, Clone, Copy)]
pub struct Hit {
    pub dmg: f32,
    #[serde(default)]
    pub slow: f32,
}
#[derive(Deserialize, Clone, Copy)]
pub struct ProjDef {
    pub speed: f32,
    pub grav: f32,
    pub life: f32,
    pub size: f32,
    pub color: u32,
    #[serde(default)]
    pub bounce: bool,
    pub boom: Option<Boom>,
    pub hit: Option<Hit>,
}

#[derive(Deserialize, Clone, Copy)]
pub struct StyleDef {
    pub main: u32,
    pub sec: u32,
    pub acc: u32,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Rules {
    pub cfg: Cfg,
    pub chars: HashMap<String, CharDef>,
    pub weapons: HashMap<String, WeaponDef>,
    pub modes: HashMap<String, ModeDef>,
    pub diff: HashMap<String, DiffDef>,
    pub proj: HashMap<String, ProjDef>,
    pub how: HashMap<String, String>,
    pub botnames: Vec<String>,
    pub style: HashMap<String, StyleDef>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VmMeta {
    pub hidden: Vec<String>,
    pub base: [f32; 3],
    pub mz: f32,
    pub my: f32,
    pub ej: Option<[f32; 3]>,
    pub rh_rest: Option<[f32; 6]>,
    pub mag_rest: Option<[f32; 3]>,
    pub pump_rest: Option<[f32; 3]>,
}

#[derive(Deserialize, Clone)]
pub struct CharMeta {
    pub hidden: Vec<String>,
    pub embers: Vec<[f32; 3]>,
    pub guns: HashMap<String, f32>,
}

#[derive(Deserialize)]
pub struct Meta {
    pub cratere: MapMeta,
    pub glacier: MapMeta,
    pub station: MapMeta,
    pub desert: MapMeta,
    pub jungle: MapMeta,
    pub neon: MapMeta,
    pub rules: Rules,
    pub vm_pistol: VmMeta,
    pub vm_shotgun: VmMeta,
    pub vm_sniper: VmMeta,
    pub vm_grenade: VmMeta,
    pub vm_smg: VmMeta,
    pub vm_crossbow: VmMeta,
    pub vm_flamer: VmMeta,
    pub char_pyro: CharMeta,
    pub char_givre: CharMeta,
    pub char_ninja: CharMeta,
    pub char_tempete: CharMeta,
    pub char_golem: CharMeta,
    pub char_spectre: CharMeta,
    pub char_vampire: CharMeta,
}

impl Meta {
    pub fn map(&self, id: &str) -> &MapMeta {
        match id {
            "glacier" => &self.glacier,
            "station" => &self.station,
            "desert" => &self.desert,
            "jungle" => &self.jungle,
            "neon" => &self.neon,
            _ => &self.cratere,
        }
    }
    pub fn vm(&self, wid: &str) -> &VmMeta {
        match wid {
            "shotgun" => &self.vm_shotgun,
            "sniper" => &self.vm_sniper,
            "grenade" => &self.vm_grenade,
            "smg" => &self.vm_smg,
            "crossbow" => &self.vm_crossbow,
            "flamer" => &self.vm_flamer,
            _ => &self.vm_pistol,
        }
    }
    pub fn char_meta(&self, ch: &str) -> &CharMeta {
        match ch {
            "givre" => &self.char_givre,
            "ninja" => &self.char_ninja,
            "tempete" => &self.char_tempete,
            "golem" => &self.char_golem,
            "spectre" => &self.char_spectre,
            "vampire" => &self.char_vampire,
            _ => &self.char_pyro,
        }
    }
}

pub fn meta() -> &'static Meta {
    static META: OnceLock<Meta> = OnceLock::new();
    META.get_or_init(|| {
        let mut m: Meta = serde_json::from_str(include_str!("../assets/web/meta.json")).expect("meta.json");
        // armes propres à la version PC
        let w = |name: &str, dmg: f32, head: f32, rate: f32, spread: f32, ammo: u32, pellets: u32, color: u32, falloff: f32, kick: f32, proj: bool, range: f32| WeaponDef {
            name: name.into(), dmg, head, rate, spread, mag: 0, reload: 0.0, ammo, tube: 0, pellets, color, falloff, kick, proj, range,
        };
        m.rules.weapons.insert("smg".into(), w("Mitraillette", 9.0, 1.5, 0.085, 0.022, 75, 1, 0xffd34a, 18.0, 0.55, false, 0.0));
        m.rules.weapons.insert("crossbow".into(), w("Arbalète", 0.0, 1.0, 1.0, 0.0, 6, 1, 0x7fd4ff, 0.0, 1.6, true, 0.0));
        m.rules.weapons.insert("flamer".into(), w("Lance-flammes", 4.0, 1.0, 0.06, 0.1, 140, 2, 0xff7a2e, 0.0, 0.2, false, 9.0));
        m.rules.proj.insert("bolt".into(), ProjDef { speed: 75.0, grav: 5.0, life: 2.5, size: 0.08, color: 0x7fd4ff, bounce: false, boom: None, hit: Some(Hit { dmg: 70.0, slow: 0.0 }) });
        m.rules.proj.insert("blood".into(), ProjDef { speed: 52.0, grav: 0.0, life: 1.4, size: 0.16, color: 0xff2a4a, bounce: false, boom: None, hit: Some(Hit { dmg: 32.0, slow: 0.0 }) });
        for (k, v) in [("smg", "Mitraillette"), ("crossbow", "Arbalète"), ("flamer", "Lance-flammes"), ("bolt", "Arbalète"), ("blood", "Morsure"), ("arc", "Arc électrique"), ("storm", "Orage"), ("charge", "Charge"), ("quake", "Séisme"), ("bats", "Nuée")] {
            m.rules.how.insert(k.into(), v.into());
        }
        m
    })
}

pub fn rules() -> &'static Rules {
    &meta().rules
}

pub const MAP_IDS: [&str; 6] = ["cratere", "glacier", "station", "desert", "jungle", "neon"];
pub const CHAR_IDS: [&str; 3] = ["pyro", "givre", "ninja"];
pub const WEAPON_IDS: [&str; 7] = ["pistol", "shotgun", "sniper", "grenade", "smg", "crossbow", "flamer"];

/// Couleur hexadécimale du jeu web. Le rendu web travaille « en gamma » : on
/// interprète donc les valeurs telles quelles comme du sRGB.
pub fn hex(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub fn hexa(c: u32, a: f32) -> Color {
    hex(c).with_alpha(a)
}
/// Même couleur multipliée par une intensité (lumières), en linéaire.
pub fn hex_lin(c: u32, k: f32) -> LinearRgba {
    let s = hex(c).to_srgba();
    let f = |v: f32| (v * k).max(0.0).powf(2.2);
    LinearRgba::rgb(f(s.red), f(s.green), f(s.blue))
}

pub const HALF: f32 = 32.0;

#[cfg(test)]
mod tests {
    #[test]
    fn meta_se_lit() {
        let m = super::meta();
        assert_eq!(m.cratere.name, "Le Cratère");
        assert!(m.rules.weapons["shotgun"].pellets == 8);
        assert!(m.rules.modes["duel"].rounds);
        assert!(m.cratere.nav.len() > 100);
    }
}
