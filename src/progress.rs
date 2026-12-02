//! Progression : expérience, niveaux, couleurs et traînées à débloquer
//! (mêmes règles que le jeu web). Sauvegardée sur le PC.

use serde::{Deserialize, Serialize};

pub struct Cosmetic {
    pub id: &'static str,
    pub name: &'static str,
    pub lvl: u32,
    pub c: Option<u32>,
    pub rainbow: bool,
}

pub const SKINS: [Cosmetic; 7] = [
    Cosmetic { id: "default", name: "Couleur du personnage", lvl: 1, c: None, rainbow: false },
    Cosmetic { id: "or", name: "Or", lvl: 2, c: Some(0xffc23a), rainbow: false },
    Cosmetic { id: "sang", name: "Rouge sang", lvl: 3, c: Some(0xff2a3a), rainbow: false },
    Cosmetic { id: "emeraude", name: "Émeraude", lvl: 4, c: Some(0x3dffa0), rainbow: false },
    Cosmetic { id: "royal", name: "Violet royal", lvl: 6, c: Some(0x9b5bff), rainbow: false },
    Cosmetic { id: "nacre", name: "Blanc nacré", lvl: 8, c: Some(0xf2f6ff), rainbow: false },
    Cosmetic { id: "arc", name: "Arc-en-ciel", lvl: 10, c: None, rainbow: true },
];

pub const TRAILS: [Cosmetic; 6] = [
    Cosmetic { id: "default", name: "Classique", lvl: 1, c: None, rainbow: false },
    Cosmetic { id: "braise", name: "Braise", lvl: 3, c: Some(0xff7a2e), rainbow: false },
    Cosmetic { id: "givre", name: "Givre", lvl: 5, c: Some(0x9feaff), rainbow: false },
    Cosmetic { id: "plasma", name: "Plasma", lvl: 7, c: Some(0xff4fd8), rainbow: false },
    Cosmetic { id: "or", name: "Or", lvl: 9, c: Some(0xffd34a), rainbow: false },
    Cosmetic { id: "arc", name: "Arc-en-ciel", lvl: 10, c: None, rainbow: true },
];

#[derive(Serialize, Deserialize, Clone, bevy::prelude::Resource)]
pub struct Profile {
    pub xp: u32,
    pub skin: String,
    pub trail: String,
}

impl Default for Profile {
    fn default() -> Self {
        Profile { xp: 0, skin: "default".into(), trail: "default".into() }
    }
}

pub struct Level {
    pub lvl: u32,
    pub rem: u32,
    pub need: u32,
}

pub fn level_info(xp: u32) -> Level {
    let need = |n: u32| 150 + n * 100;
    let (mut l, mut r) = (1, xp);
    while r >= need(l) && l < 99 {
        r -= need(l);
        l += 1;
    }
    Level { lvl: l, rem: r, need: need(l) }
}

/// Couleur de l'arc-en-ciel à l'instant `t` (teinte qui tourne).
pub fn rainbow(t: f32) -> u32 {
    let c = bevy::color::Color::hsl((t * 0.15).fract() * 360.0, 0.9, 0.55).to_srgba();
    ((c.red * 255.0) as u32) << 16 | ((c.green * 255.0) as u32) << 8 | (c.blue * 255.0) as u32
}

/// Couleur d'un cosmétique (None = couleur normale).
pub fn cos_color(list: &[Cosmetic], id: &str, t: f32) -> Option<u32> {
    let it = list.iter().find(|x| x.id == id)?;
    if it.rainbow {
        Some(rainbow(t))
    } else {
        it.c
    }
}

fn path() -> Option<std::path::PathBuf> {
    let dir = crate::update::install_dir().or_else(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())))?;
    Some(dir.join("profil.json"))
}

impl Profile {
    pub fn load() -> Profile {
        path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        if let Some(p) = path() {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if let Ok(t) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(p, t);
            }
        }
    }
    pub fn level(&self) -> u32 {
        level_info(self.xp).lvl
    }
}

pub struct XpGain {
    pub xp: u32,
    pub before: u32,
    pub after: Level,
    pub unlocked: Vec<String>,
}

/// Expérience de fin de partie (awardXP du jeu web).
pub fn award(prof: &mut Profile, g: &crate::game::Game) -> XpGain {
    use crate::game::P;
    let p = &g.f[P];
    let won = g.i_won();
    let mut xp = if g.m.training { (g.m.train.score / 4) + 20 } else { 40 + p.kills * 25 + if won { 120 } else { 0 } };
    if g.m.rounds {
        xp += g.m.round_wins[P] * 20;
    }
    xp += g.caps_of(P) * 60;
    xp += g.hill_points(P);
    let xp = xp.min(800);
    let before = level_info(prof.xp).lvl;
    prof.xp += xp;
    prof.save();
    let after = level_info(prof.xp);
    let mut unlocked = vec![];
    if after.lvl > before {
        for it in SKINS.iter().filter(|it| it.lvl > before && it.lvl <= after.lvl) {
            unlocked.push(format!("Couleur « {} »", it.name));
        }
        for it in TRAILS.iter().filter(|it| it.lvl > before && it.lvl <= after.lvl) {
            unlocked.push(format!("Traînée « {} »", it.name));
        }
    }
    XpGain { xp, before, after, unlocked }
}

#[cfg(test)]
mod tests {
    #[test]
    fn niveaux() {
        let l = super::level_info(0);
        assert_eq!((l.lvl, l.rem, l.need), (1, 0, 250));
        let l = super::level_info(535);
        assert_eq!((l.lvl, l.rem, l.need), (2, 285, 350));
    }
}
