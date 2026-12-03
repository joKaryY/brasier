//! Pouvoirs et ultimes des personnages de la version PC : Tempête, Golem,
//! Spectre et Vampire.

use crate::game::{rand, Fx, Game, NetSide, P};
use bevy::prelude::*;

/// Effets visuels partagés en ligne (Msg::Zap).
pub const ZAP_ARC: u8 = 0;
pub const ZAP_STRIKE: u8 = 1;
pub const ZAP_QUAKE: u8 = 2;
pub const ZAP_BLINK: u8 = 3;

impl Game {
    pub fn heal(&mut self, e: usize, amt: f32) {
        let f = &mut self.f[e];
        if amt > 0.0 && !f.dead {
            f.hp = (f.hp + amt).min(f.max_hp);
        }
    }

    /// Nuée du Vampire : la moitié des dégâts infligés le soigne.
    pub fn lifesteal(&mut self, s: usize, real: f32) {
        if self.f[s].bat_t > 0.0 {
            self.heal(s, real * 0.5);
        }
    }

    /// Effet visuel d'un pouvoir (aussi envoyé aux autres joueurs).
    fn fx_net(&mut self, e: usize, k: u8, a: Vec3, b: Vec3) {
        self.zap_visual(k, a, b);
        if e == P && self.net != NetSide::Off {
            self.out.push(crate::net::Msg::Zap { k, a: [a.x, a.y, a.z], b: [b.x, b.y, b.z] });
        }
    }

    pub fn zap_visual(&mut self, k: u8, a: Vec3, b: Vec3) {
        match k {
            ZAP_ARC | ZAP_STRIKE => {
                // éclair en zigzag
                let n = if k == ZAP_ARC { 6 } else { 8 };
                let mut prev = a;
                let side = (b - a).cross(Vec3::Y).normalize_or_zero();
                for i in 1..=n {
                    let t = i as f32 / n as f32;
                    let j = if i == n { 0.0 } else { (a.distance(b) * 0.06).min(0.9) };
                    let p = a.lerp(b, t) + side * rand(-j, j) + Vec3::Y * rand(-j, j) * 0.6;
                    self.fx.push(Fx::Tracer { a: prev, b: p, color: 0xfff27a, thick: if k == ZAP_STRIKE { 2.6 } else { 1.6 }, life: 0.16 });
                    prev = p;
                }
                self.fx.push(Fx::Flash { p: b, color: 0xffe14a, intensity: 3.0, dur: 0.12, dist: 10.0 });
                self.fx.push(Fx::Burst { p: b, color: 0xffe14a, n: 10, speed: 5.0, life: 0.35, grav: 6.0 });
                if k == ZAP_STRIKE {
                    self.fx.push(Fx::Explosion { p: b, r: 2.6, color: 0xffe14a });
                }
                self.fx.push(Fx::Sound("zap", 0.8));
            }
            ZAP_QUAKE => {
                self.fx.push(Fx::Explosion { p: a, r: 9.0, color: 0x9c8a62 });
                for i in 0..14 {
                    let ang = i as f32 / 14.0 * std::f32::consts::TAU;
                    let p = a + Vec3::new(ang.cos() * 4.0, 0.2, ang.sin() * 4.0);
                    self.fx.push(Fx::Burst { p, color: if i % 2 == 0 { 0x7a6a50 } else { 0x5dff9a }, n: 5, speed: 5.0, life: 0.7, grav: 12.0 });
                }
                self.fx.push(Fx::Sound("quake", 1.0));
                let d = self.f[P].pos.distance(a);
                if d < 16.0 {
                    self.view.shake = self.view.shake.max(0.5 * (1.0 - d / 16.0));
                }
            }
            _ => {
                for p in [a, b] {
                    self.fx.push(Fx::Burst { p, color: 0x9dffe6, n: 16, speed: 3.5, life: 0.5, grav: -1.0 });
                    self.fx.push(Fx::Smoke { p, n: 3, size: 0.4, color: 0x3a4a5a });
                }
                self.fx.push(Fx::Sound("blink", 0.8));
            }
        }
    }

    fn enemies_of(&self, e: usize) -> Vec<usize> {
        (0..self.f.len()).filter(|&i| i != e && !self.f[i].dead && !self.f[i].gone && self.f[i].ghost_t <= 0.0 && self.is_enemy(i, e)).collect()
    }

    /// Tempête (E) : un éclair frappe l'ennemi visé puis rebondit sur un voisin.
    pub fn arc_lightning(&mut self, e: usize, o: Vec3, dir: Vec3) {
        let mut best = None;
        let mut bd = 24.0;
        for i in self.enemies_of(e) {
            let c = self.f[i].pos + Vec3::Y * 1.2;
            let v = c - o;
            let d = v.length();
            if d < bd && v.normalize_or_zero().dot(dir) > 0.9 && self.world.seg_clear(o, c) {
                bd = d;
                best = Some(i);
            }
        }
        let Some(t) = best else {
            let end = o + dir * self.world.cast(o, dir, 18.0).min(18.0);
            self.fx_net(e, ZAP_ARC, o, end);
            return;
        };
        let c = self.f[t].pos + Vec3::Y * 1.2;
        self.fx_net(e, ZAP_ARC, o, c);
        self.damage(t, 28.0, Some(e), "arc", Some(o), Some("arc"));
        // rebond
        let mut b2 = None;
        let mut bd2 = 9.0;
        for j in self.enemies_of(e) {
            if j == t {
                continue;
            }
            let c2 = self.f[j].pos + Vec3::Y * 1.2;
            let d = c2.distance(c);
            if d < bd2 && self.world.seg_clear(c, c2) {
                bd2 = d;
                b2 = Some(j);
            }
        }
        if let Some(j) = b2 {
            let c2 = self.f[j].pos + Vec3::Y * 1.2;
            self.fx_net(e, ZAP_ARC, c, c2);
            self.damage(j, 18.0, Some(e), "arc", Some(c), Some("arc"));
        }
    }

    /// Golem (E) : charge en avant qui renverse et blesse.
    pub fn golem_charge(&mut self, e: usize, dir: Vec3) {
        let mut d = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
        if d == Vec3::ZERO {
            d = self.f[e].forward();
        }
        let f = &mut self.f[e];
        f.dash_t = 0.42;
        f.dash_dir = d;
        f.charge_t = 0.42;
        f.charge_hit = 0;
        f.pad = false;
        let p = f.pos + Vec3::Y * 0.9;
        self.fx.push(Fx::Burst { p, color: 0x5dff9a, n: 16, speed: 3.0, life: 0.45, grav: 0.0 });
        self.fx.push(Fx::Sound("dash", if e == P { 1.0 } else { 0.6 }));
    }

    /// Golem (X) : coup au sol qui blesse, repousse et ralentit autour de lui.
    pub fn quake(&mut self, e: usize) {
        let c = self.f[e].pos;
        self.fx_net(e, ZAP_QUAKE, c, c);
        for i in self.enemies_of(e) {
            let p = self.f[i].pos;
            let d = Vec2::new(p.x - c.x, p.z - c.z).length();
            if d > 9.0 || (p.y - c.y).abs() > 3.0 {
                continue;
            }
            let fall = 1.0 - d / 9.0;
            let mut dir = Vec3::new(p.x - c.x, 0.0, p.z - c.z).normalize_or_zero();
            if dir == Vec3::ZERO {
                dir = self.f[e].forward();
            }
            self.damage(i, 18.0 + 30.0 * fall, Some(e), "quake", Some(c), Some("quake"));
            let k = 6.0 + 8.0 * fall;
            self.kick(i, dir.x * k, dir.z * k, 7.0 + 5.0 * fall, false);
            if !self.f[i].remote {
                self.f[i].slow_t = self.f[i].slow_t.max(2.0);
            }
        }
    }

    /// Spectre (E) : se téléporte quelques mètres en avant (s'arrête avant un mur).
    pub fn blink(&mut self, e: usize, dir: Vec3) {
        let mut d = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
        if d == Vec3::ZERO {
            d = self.f[e].forward();
        }
        let from = self.f[e].pos;
        let eye = from + Vec3::Y * 1.0;
        let dist = (self.world.cast(eye, d, 9.0).min(9.0) - 0.7).max(0.0);
        let to = from + d * dist;
        self.fx_net(e, ZAP_BLINK, from + Vec3::Y, to + Vec3::Y);
        let f = &mut self.f[e];
        f.pos = to;
        f.net_tgt = to;
        f.vel.x *= 0.3;
        f.vel.z *= 0.3;
    }

    /// Minuteries des nouveaux pouvoirs (appelé par tick_f).
    pub fn tick_powers(&mut self, e: usize, dt: f32) {
        // orage : un éclair toutes les 0,45 s autour du point visé
        if let Some(mut q) = self.f[e].storm_q.take() {
            q.t -= dt;
            if q.t <= 0.0 {
                q.t = 0.45;
                q.n -= 1;
                let a = rand(0.0, std::f32::consts::TAU);
                let r = rand(0.0, 3.5);
                let p = Vec3::new(q.pt.x + a.cos() * r, q.pt.y, q.pt.z + a.sin() * r);
                self.fx_net(e, ZAP_STRIKE, p + Vec3::Y * 24.0, p);
                for i in self.enemies_of(e) {
                    let fp = self.f[i].pos;
                    if Vec2::new(fp.x - p.x, fp.z - p.z).length() < 2.8 && (fp.y - p.y).abs() < 3.0 {
                        self.damage(i, 34.0, Some(e), "storm", Some(p), Some("storm"));
                    }
                }
            }
            if q.n > 0 && !self.f[e].dead {
                self.f[e].storm_q = Some(q);
            }
        }
        // charge du Golem
        if self.f[e].charge_t > 0.0 && !self.f[e].dead && !self.f[e].remote {
            let (c, d) = (self.f[e].pos, self.f[e].dash_dir);
            for i in self.enemies_of(e) {
                if i >= 32 || self.f[e].charge_hit & (1 << i) != 0 {
                    continue;
                }
                let p = self.f[i].pos;
                if Vec2::new(p.x - c.x, p.z - c.z).length() < 1.5 && (p.y - c.y).abs() < 1.7 {
                    self.f[e].charge_hit |= 1 << i;
                    self.damage(i, 30.0, Some(e), "charge", Some(c), Some("charge"));
                    self.kick(i, d.x * 13.0, d.z * 13.0, 6.5, false);
                    self.fx.push(Fx::Sound("punch", 1.0));
                    if e == P {
                        self.hud.hitmark = (0.22, false);
                        self.view.shake = self.view.shake.max(0.2);
                    }
                }
            }
        }
        // chauves-souris autour du Vampire
        let f = &mut self.f[e];
        if f.bat_t > 0.0 && !f.dead {
            f.fx_t -= dt;
            if f.fx_t <= 0.0 {
                f.fx_t = 0.1;
                let p = f.pos + Vec3::new(rand(-0.8, 0.8), rand(0.6, 2.0), rand(-0.8, 0.8));
                self.fx.push(Fx::Burst { p, color: if fastrand::bool() { 0x1a0a10 } else { 0xff2a4a }, n: 3, speed: 2.5, life: 0.5, grav: -1.5 });
            }
        }
    }
}
