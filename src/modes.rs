//! Modes de jeu : Capture du drapeau, Roi de la colline, Course aux armes,
//! Entraînement (Dernier debout est géré par les manches et la zone).
//! Portage des fonctions « Objectifs » et « Entraînement » du jeu web.

use crate::data::meta;
use crate::game::{rand, Flag, FlagState, Fx, Game, Target, Winner, P, W};
use bevy::prelude::*;

pub const GUNSEQ: [W; 6] = [W::Pistol, W::Shotgun, W::Sniper, W::Grenade, W::Shotgun, W::Pistol];

impl Game {
    pub fn caps_of(&self, i: usize) -> u32 {
        self.f[i].caps
    }
    pub fn hill_points(&self, i: usize) -> u32 {
        self.m.kp.get(i).map(|v| v.floor() as u32).unwrap_or(0)
    }

    pub fn hill_pos(&self) -> Vec3 {
        let h = &meta().map(&self.m.map).hills;
        Vec3::from(h[self.m.hill.idx % h.len()])
    }

    fn in_hill(&self, i: usize) -> bool {
        let h = self.hill_pos();
        let f = &self.f[i];
        !f.dead && ((f.pos.x - h.x).powi(2) + (f.pos.z - h.z).powi(2)).sqrt() < 4.0 && (f.pos.y - h.y).abs() < 2.0
    }

    pub fn setup_objectives(&mut self) {
        let mm = meta().map(&self.m.map);
        if self.m.ctf {
            self.m.caps = [0, 0];
            self.m.flags = (0..2)
                .map(|t| {
                    let b = Vec3::from(mm.bases[t]);
                    Flag { team: t as i32, base: b, pos: b, state: FlagState::Base, drop_t: 0.0 }
                })
                .collect();
        }
        if self.m.koth {
            self.m.hill = crate::game::Hill { idx: 0, t: 40.0, owner: None, contested: false };
        }
    }

    pub fn flag_event(&mut self, fi: usize, kind: &str, who: Option<usize>) {
        let mine = self.m.flags[fi].team == self.f[P].team;
        let wn = who.map(|w| self.f[w].name.clone()).unwrap_or_default();
        let (a, b, cls): (String, String, u8) = match kind {
            "take" => {
                if mine {
                    ("DRAPEAU VOLÉ".into(), format!("{wn} a pris votre drapeau"), 2)
                } else if who == Some(P) {
                    ("TU AS LE DRAPEAU".into(), "Ramène-le à ta base !".into(), 1)
                } else {
                    ("DRAPEAU PRIS".into(), format!("{wn} porte le drapeau adverse"), 1)
                }
            }
            "drop" => (
                if mine { "DRAPEAU TOMBÉ" } else { "DRAPEAU LÂCHÉ" }.into(),
                if mine { "Votre drapeau est au sol : touche-le pour le ramener" } else { "Le drapeau adverse est au sol" }.into(),
                0,
            ),
            "ret" => ("DRAPEAU RENDU".into(), if mine { "Votre drapeau est de retour à la base" } else { "Le drapeau adverse est revenu à sa base" }.into(), 0),
            _ => {
                if mine {
                    ("CAPTURE ADVERSE".into(), "L’équipe adverse marque un point".into(), 2)
                } else if who == Some(P) {
                    ("CAPTURE !".into(), "Tu as marqué un point pour ton équipe".into(), 1)
                } else {
                    ("CAPTURE !".into(), format!("{wn} a marqué un point"), 1)
                }
            }
        };
        if self.net == crate::game::NetSide::Host {
            self.out.push(crate::net::Msg::FlagEv { fi: fi as u8, kind: kind.into(), who: who.map(|w| self.f[w].slot) });
        }
        self.banner(&a, &b, 1.8, cls);
        let snd = if kind == "cap" { if mine { "lose" } else { "kill" } } else { "pickup" };
        self.fx.push(Fx::Sound(snd, 1.0));
    }

    pub fn update_objectives(&mut self, dt: f32) {
        if self.m.over || self.m.freeze_t > 0.0 {
            return;
        }
        if self.m.ctf {
            for fi in 0..self.m.flags.len() {
                match self.m.flags[fi].state {
                    FlagState::Carried(c) => {
                        if self.f[c].dead {
                            let p = self.f[c].pos;
                            let y = self.world.support_y(p.x, p.z, p.y).max(0.0);
                            let fl = &mut self.m.flags[fi];
                            fl.pos = Vec3::new(p.x, y, p.z);
                            fl.state = FlagState::Dropped;
                            fl.drop_t = 20.0;
                            self.flag_event(fi, "drop", None);
                            continue;
                        }
                        self.m.flags[fi].pos = self.f[c].pos;
                        let home = &self.m.flags[self.f[c].team as usize];
                        let cp = self.f[c].pos;
                        if home.state == FlagState::Base && ((cp.x - home.base.x).powi(2) + (cp.z - home.base.z).powi(2)).sqrt() < 2.2 && (cp.y - home.base.y).abs() < 2.0 {
                            self.m.caps[self.f[c].team as usize] += 1;
                            self.f[c].caps += 1;
                            let fl = &mut self.m.flags[fi];
                            fl.state = FlagState::Base;
                            fl.pos = fl.base;
                            self.flag_event(fi, "cap", Some(c));
                        }
                    }
                    st => {
                        if st == FlagState::Dropped {
                            self.m.flags[fi].drop_t -= dt;
                            if self.m.flags[fi].drop_t <= 0.0 {
                                let fl = &mut self.m.flags[fi];
                                fl.state = FlagState::Base;
                                fl.pos = fl.base;
                                self.flag_event(fi, "ret", None);
                                continue;
                            }
                        }
                        let fp = self.m.flags[fi].pos;
                        for i in 0..self.f.len() {
                            let f = &self.f[i];
                            if f.dead || ((f.pos.x - fp.x).powi(2) + (f.pos.z - fp.z).powi(2)).sqrt() > 1.4 || (f.pos.y - fp.y).abs() > 2.0 {
                                continue;
                            }
                            if f.team != self.m.flags[fi].team {
                                if !self.m.flags.iter().any(|o| o.state == FlagState::Carried(i)) {
                                    self.m.flags[fi].state = FlagState::Carried(i);
                                    self.flag_event(fi, "take", Some(i));
                                }
                                break;
                            } else if st == FlagState::Dropped {
                                let fl = &mut self.m.flags[fi];
                                fl.state = FlagState::Base;
                                fl.pos = fl.base;
                                self.flag_event(fi, "ret", Some(i));
                                break;
                            }
                        }
                    }
                }
            }
        }
        if self.m.koth {
            self.m.hill.t -= dt;
            if self.m.hill.t <= 0.0 {
                let n = meta().map(&self.m.map).hills.len();
                self.m.hill.idx = (self.m.hill.idx + 1) % n;
                self.m.hill.t = 40.0;
                self.banner("LA COLLINE BOUGE", "Nouvelle zone : suis le marqueur doré", 1.6, 3);
                self.fx.push(Fx::Sound("go", 1.0));
            }
            let ins: Vec<usize> = (0..self.f.len()).filter(|&i| self.in_hill(i)).collect();
            self.m.hill.contested = ins.len() > 1;
            self.m.hill.owner = if ins.len() == 1 { Some(ins[0]) } else { None };
            if let Some(o) = self.m.hill.owner {
                self.m.kp[o] += dt;
            }
        }
    }

    pub fn update_gun_game(&mut self) {
        if !self.m.gun {
            return;
        }
        for i in 0..self.f.len() {
            if self.f[i].dead {
                continue;
            }
            let lvl = (self.f[i].kills as usize).min(GUNSEQ.len() - 1);
            let w = GUNSEQ[lvl];
            if self.f[i].gun_lvl != lvl as i32 {
                let f = &mut self.f[i];
                f.gun_lvl = lvl as i32;
                f.weapon = w;
                f.zoom = false;
                f.reload_t = 0.0;
                f.s_reload = false;
                if w == W::Pistol {
                    f.special = None;
                    f.ammo = W::Pistol.def().mag;
                } else {
                    f.special = Some(w);
                    f.s_ammo = w.def().ammo;
                    f.s_mag = if w == W::Shotgun { W::Shotgun.def().tube } else { 0 };
                }
                if i == P && lvl > 0 {
                    self.view.swap_t = 0.3;
                    self.fx.push(Fx::Sound("weapon", 1.0));
                    let t = format!("Arme {}/{} : {}{}", lvl + 1, GUNSEQ.len(), w.def().name, if lvl == GUNSEQ.len() - 1 { " · dernière élimination !" } else { "" });
                    self.toast(&t);
                }
            }
            let f = &mut self.f[i];
            if f.weapon != w {
                f.weapon = w;
            }
            if w != W::Pistol && f.s_ammo == 0 && (w != W::Shotgun || f.s_mag == 0) {
                f.s_ammo = w.def().ammo;
                if w == W::Shotgun {
                    f.s_mag = W::Shotgun.def().tube;
                }
            }
        }
        // la série terminée : le premier à 6 éliminations gagne
        if !self.m.over && self.net != crate::game::NetSide::Guest {
            if let Some(i) = (0..self.f.len()).find(|&i| self.f[i].kills >= GUNSEQ.len() as u32) {
                self.end_match(Winner::Fighter(i));
            }
        }
    }

    /// Où un bot doit aller dans les modes à objectif (botObjective du web).
    pub fn bot_objective(&self, b: usize) -> Option<Vec3> {
        if self.m.koth {
            return Some(self.hill_pos());
        }
        if !self.m.ctf {
            return None;
        }
        let team = self.f[b].team as usize;
        let (mine, theirs) = (&self.m.flags[team], &self.m.flags[1 - team]);
        if theirs.state == FlagState::Carried(b) {
            return Some(mine.base);
        }
        let attacker = b % 2 == 1 || (self.f[b].team == self.f[P].team && self.f.iter().filter(|f| f.team == self.f[b].team).count() <= 2);
        if attacker {
            if let FlagState::Carried(c) = theirs.state {
                return Some(self.f[c].pos);
            }
            return Some(theirs.pos);
        }
        match mine.state {
            FlagState::Carried(c) => Some(self.f[c].pos),
            FlagState::Dropped => Some(mine.pos),
            FlagState::Base => {
                let s = (self.now * 0.3 + self.f[b].spawn_idx as f32).sin() * 4.0;
                Some(mine.base + Vec3::new(s, 0.0, if team == 0 { -4.0 } else { 4.0 }))
            }
        }
    }

    // ---------------------------------------------------------- entraînement

    pub fn spawn_targets(&mut self) {
        self.m.train.targets.clear();
        for i in 0..7 {
            let mut t = Target { base: Vec3::ZERO, c: Vec3::ZERO, alive: true, phase: rand(0.0, 6.0), mv: if i % 3 == 0 { rand(2.0, 4.0) } else { 0.0 }, respawn: 0.0 };
            self.place_target(&mut t);
            self.m.train.targets.push(t);
        }
    }

    fn place_target(&self, t: &mut Target) {
        let nav = &self.world.nav;
        let p = self.f[P].pos;
        let mut n = (0.0, 0.0);
        for _ in 0..30 {
            let k = &nav[fastrand::usize(0..nav.len())];
            n = (k.x, k.z);
            if ((n.0 - p.x).powi(2) + (n.1 - p.z).powi(2)).sqrt() > 7.0 {
                break;
            }
        }
        t.base = Vec3::new(n.0, 0.0, n.1);
        t.alive = true;
        t.c = t.base + Vec3::Y * 1.5;
    }

    pub fn update_targets(&mut self) {
        let now = self.now;
        for k in 0..self.m.train.targets.len() {
            if !self.m.train.targets[k].alive {
                self.m.train.targets[k].respawn -= 1.0 / 60.0;
                if self.m.train.targets[k].respawn <= 0.0 {
                    let mut t = std::mem::replace(&mut self.m.train.targets[k], Target { base: Vec3::ZERO, c: Vec3::ZERO, alive: false, phase: 0.0, mv: 0.0, respawn: 0.0 });
                    self.place_target(&mut t);
                    self.m.train.targets[k] = t;
                }
                continue;
            }
            let t = &mut self.m.train.targets[k];
            let mut x = t.base.x;
            if t.mv > 0.0 {
                x = (t.base.x + (now * 1.3 + t.phase).sin() * t.mv).clamp(-30.0, 30.0);
            }
            t.c = Vec3::new(x, 1.5, t.base.z);
        }
    }

    /// Cible touchée (le centre jaune rapporte 25 points, le reste 10).
    pub fn hit_target(&mut self, k: usize, bull: bool, by: Option<usize>) {
        if self.m.over || !self.m.train.targets[k].alive {
            return;
        }
        let t = &mut self.m.train.targets[k];
        t.alive = false;
        t.respawn = 0.6;
        let c = t.c;
        self.fx.push(Fx::Burst { p: c, color: 0xffc46b, n: 14, speed: 5.0, life: 0.5, grav: 9.0 });
        if by == Some(P) {
            let pts = if bull { 25 } else { 10 };
            self.m.train.score += pts;
            self.m.train.hits += 1;
            if bull {
                self.m.train.bulls += 1;
            }
            self.fx.push(Fx::DmgNumber { p: c, amt: pts as i32, head: bull });
            self.fx.push(Fx::Sound("pickup", 1.0));
            self.hud.hitmark = (0.22, bull);
        }
    }
}
