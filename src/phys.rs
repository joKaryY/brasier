//! Monde physique d'une carte : boîtes, sol, vide, lave, glace, rayons et
//! navigation des bots. Portage fidèle des fonctions du jeu web.

use crate::data::{MapMeta, HALF};
use bevy::math::Vec3;

pub const R: f32 = 0.4;
pub const HGT: f32 = 1.8;

#[derive(Clone)]
pub struct Ob {
    pub min: Vec3,
    pub max: Vec3,
    pub walk: bool,
    pub brk: Option<usize>,
    pub off: bool,
    pub hp: f32,
    pub t: f32,
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub minx: f32,
    pub minz: f32,
    pub maxx: f32,
    pub maxz: f32,
}

impl Rect {
    fn from(a: &[f32; 4]) -> Self {
        Rect { minx: a[0], minz: a[1], maxx: a[2], maxz: a[3] }
    }
    pub fn has(&self, x: f32, z: f32, pad: f32) -> bool {
        x > self.minx - pad && x < self.maxx + pad && z > self.minz - pad && z < self.maxz + pad
    }
}

pub struct NavNode {
    pub x: f32,
    pub z: f32,
    pub n: Vec<usize>,
}

pub struct World {
    pub obs: Vec<Ob>,
    pub lavas: Vec<Rect>,
    pub voids: Vec<Rect>,
    pub bridges: Vec<Rect>,
    pub ices: Vec<(f32, f32, f32)>,
    pub nav: Vec<NavNode>,
    pub gravity: f32,
}

/// Corps physique minimal (pieds en `pos`).
pub struct Body<'a> {
    pub pos: &'a mut Vec3,
    pub vel: &'a mut Vec3,
    pub on_ground: &'a mut bool,
}

impl World {
    pub fn new(m: &MapMeta) -> Self {
        World {
            obs: m
                .obstacles
                .iter()
                .map(|o| Ob {
                    min: Vec3::new(o[0], o[1], o[2]),
                    max: Vec3::new(o[3], o[4], o[5]),
                    walk: o[6] > 0.5,
                    brk: if o[7] >= 0.0 { Some(o[7] as usize) } else { None },
                    off: false,
                    hp: 50.0,
                    t: 0.0,
                })
                .collect(),
            lavas: m.lavas.iter().map(Rect::from).collect(),
            voids: m.voids.iter().map(Rect::from).collect(),
            bridges: m.bridges.iter().map(Rect::from).collect(),
            ices: m.ices.iter().map(|c| (c[0], c[1], c[2])).collect(),
            nav: m.nav.iter().map(|(x, z, n)| NavNode { x: *x, z: *z, n: n.clone() }).collect(),
            gravity: m.gravity,
        }
    }

    pub fn over_void(&self, x: f32, z: f32) -> bool {
        self.voids.iter().any(|v| v.has(x, z, 0.0))
    }
    pub fn on_ice(&self, p: Vec3) -> bool {
        p.y <= 0.05 && self.ices.iter().any(|&(x, z, r)| ((p.x - x).powi(2) + (p.z - z).powi(2)).sqrt() < r)
    }
    pub fn in_lava(&self, p: Vec3) -> bool {
        p.y <= 0.1 && self.lavas.iter().any(|l| l.has(p.x, p.z, 0.0))
    }

    fn overlaps(p: Vec3, o: &Ob) -> bool {
        !o.off && p.x + R > o.min.x && p.x - R < o.max.x && p.z + R > o.min.z && p.z - R < o.max.z && p.y + HGT > o.min.y + 1e-4 && p.y < o.max.y - 1e-4
    }

    pub fn overlaps_any(&self, p: Vec3, i: usize) -> bool {
        Self::overlaps(p, &self.obs[i])
    }

    fn resolve_h(&self, b: &mut Body, axis: usize, was_g: bool) {
        for o in &self.obs {
            if !Self::overlaps(*b.pos, o) {
                continue;
            }
            let step = o.max.y - b.pos.y;
            if was_g && step > 0.0 && step <= 0.55 {
                b.pos.y = o.max.y;
                continue;
            }
            let v = b.vel[axis];
            if v > 0.0 {
                b.pos[axis] = o.min[axis] - R - 1e-3;
            } else if v < 0.0 {
                b.pos[axis] = o.max[axis] + R + 1e-3;
            } else {
                let a = b.pos[axis] + R - o.min[axis];
                let c = o.max[axis] - (b.pos[axis] - R);
                b.pos[axis] = if a < c { o.min[axis] - R - 1e-3 } else { o.max[axis] + R + 1e-3 };
            }
            b.vel[axis] = 0.0;
        }
    }

    /// physics() du jeu web, sans la partie ruée (gérée par l'appelant).
    /// Renvoie vrai si le corps est tombé dans le vide.
    pub fn step(&self, b: &mut Body, dt: f32) -> bool {
        let was_g = *b.on_ground;
        let hs = ((b.vel.x.abs().max(b.vel.z.abs()) * dt / 0.25).ceil() as usize).max(1);
        for _ in 0..hs {
            b.pos.x += b.vel.x * dt / hs as f32;
            self.resolve_h(b, 0, was_g);
            b.pos.z += b.vel.z * dt / hs as f32;
            self.resolve_h(b, 2, was_g);
        }
        *b.on_ground = false;
        let vs = (((b.vel.y * dt).abs() / 0.2).ceil() as usize).max(1);
        let dy = b.vel.y * dt / vs as f32;
        for _ in 0..vs {
            let py = b.pos.y;
            b.pos.y += dy;
            let mut hit = false;
            for o in &self.obs {
                if !Self::overlaps(*b.pos, o) {
                    continue;
                }
                if b.vel.y <= 0.0 {
                    b.pos.y = o.max.y;
                    *b.on_ground = true;
                } else {
                    b.pos.y = o.min.y - HGT - 1e-3;
                }
                b.vel.y = 0.0;
                hit = true;
            }
            if b.pos.y <= 0.0 && py >= -0.05 && !self.over_void(b.pos.x, b.pos.z) {
                b.pos.y = 0.0;
                if b.vel.y < 0.0 {
                    b.vel.y = 0.0;
                }
                *b.on_ground = true;
                hit = true;
            }
            if hit {
                break;
            }
        }
        let lim = HALF - R - 0.01;
        for a in [0usize, 2] {
            if b.pos[a] > lim {
                b.pos[a] = lim;
                if b.vel[a] > 0.0 {
                    b.vel[a] = 0.0;
                }
            } else if b.pos[a] < -lim {
                b.pos[a] = -lim;
                if b.vel[a] < 0.0 {
                    b.vel[a] = 0.0;
                }
            }
        }
        if b.pos.y > 40.0 {
            b.pos.y = 40.0;
            if b.vel.y > 0.0 {
                b.vel.y = 0.0;
            }
        }
        b.pos.y < -9.0
    }

    // ------------------------------------------------------------ rayons

    pub fn ray_box(o: Vec3, d: Vec3, min: Vec3, max: Vec3) -> f32 {
        let mut tmin = f32::NEG_INFINITY;
        let mut tmax = f32::INFINITY;
        for a in 0..3 {
            if d[a].abs() < 1e-9 {
                if o[a] < min[a] || o[a] > max[a] {
                    return f32::INFINITY;
                }
                continue;
            }
            let mut t1 = (min[a] - o[a]) / d[a];
            let mut t2 = (max[a] - o[a]) / d[a];
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return f32::INFINITY;
            }
        }
        if tmax < 0.0 {
            return f32::INFINITY;
        }
        tmin.max(0.0)
    }

    /// Premier obstacle touché (ou le sol) : distance et indice de la boîte.
    pub fn cast_hit(&self, o: Vec3, d: Vec3, max_t: f32) -> (f32, Option<usize>) {
        let mut t = max_t;
        let mut ob = None;
        for (i, b) in self.obs.iter().enumerate() {
            if b.off {
                continue;
            }
            let h = Self::ray_box(o, d, b.min, b.max);
            if h < t {
                t = h;
                ob = Some(i);
            }
        }
        if d.y < 0.0 {
            let tf = -o.y / d.y;
            if tf < t && !self.over_void(o.x + d.x * tf, o.z + d.z * tf) {
                t = tf;
                ob = None;
            }
        }
        (t, ob)
    }

    pub fn cast(&self, o: Vec3, d: Vec3, max_t: f32) -> f32 {
        self.cast_hit(o, d, max_t).0
    }

    pub fn seg_clear(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let l = d.length();
        if l < 1e-4 {
            return true;
        }
        self.cast(a, d / l, l) >= l - 0.05
    }

    /// Hauteur du sol ou de la boîte la plus haute sous un point (≤ maxY).
    pub fn support_y(&self, x: f32, z: f32, max_y: f32) -> f32 {
        let mut y = if self.over_void(x, z) { -99.0 } else { 0.0 };
        for o in &self.obs {
            if o.off {
                continue;
            }
            if x > o.min.x - R && x < o.max.x + R && z > o.min.z - R && z < o.max.z + R && o.max.y <= max_y + 0.05 && o.max.y > y {
                y = o.max.y;
            }
        }
        y
    }

    // ------------------------------------------------------- navigation

    pub fn blocked_at(&self, x: f32, z: f32, pad: f32) -> bool {
        if x.abs() > HALF - pad || z.abs() > HALF - pad {
            return true;
        }
        for o in &self.obs {
            if o.min.y > 1.0 || o.walk {
                continue;
            }
            if x > o.min.x - pad && x < o.max.x + pad && z > o.min.z - pad && z < o.max.z + pad {
                return true;
            }
        }
        if self.lavas.iter().any(|l| l.has(x, z, pad)) {
            return true;
        }
        self.voids.iter().any(|v| v.has(x, z, pad)) && !self.bridges.iter().any(|b| b.has(x, z, 0.0))
    }

    pub fn seg_free(&self, ax: f32, az: f32, bx: f32, bz: f32, pad: f32) -> bool {
        let (dx, dz) = (bx - ax, bz - az);
        let l = (dx * dx + dz * dz).sqrt();
        let n = ((l / 0.35).ceil() as usize).max(1);
        (0..=n).all(|i| {
            let t = i as f32 / n as f32;
            !self.blocked_at(ax + dx * t, az + dz * t, pad)
        })
    }

    pub fn nearest_node(&self, x: f32, z: f32) -> Option<usize> {
        let (mut best, mut bd, mut any, mut ad) = (None, 1e9f32, None, 1e9f32);
        for (i, n) in self.nav.iter().enumerate() {
            let d = (n.x - x).powi(2) + (n.z - z).powi(2);
            if d < ad {
                ad = d;
                any = Some(i);
            }
            if d < bd && d < 144.0 && self.seg_free(x, z, n.x, n.z, 0.3) {
                bd = d;
                best = Some(i);
            }
        }
        best.or(any)
    }

    pub fn a_star(&self, s: Option<usize>, g: Option<usize>) -> Vec<(f32, f32)> {
        let (Some(s), Some(g)) = (s, g) else { return vec![] };
        let n = self.nav.len();
        let mut gs = vec![1e9f32; n];
        let mut fs = vec![1e9f32; n];
        let mut came = vec![usize::MAX; n];
        let mut closed = vec![false; n];
        let h = |i: usize| ((self.nav[i].x - self.nav[g].x).powi(2) + (self.nav[i].z - self.nav[g].z).powi(2)).sqrt();
        gs[s] = 0.0;
        fs[s] = h(s);
        let mut open = vec![s];
        while !open.is_empty() {
            let mut bi = 0;
            for i in 1..open.len() {
                if fs[open[i]] < fs[open[bi]] {
                    bi = i;
                }
            }
            let c = open.remove(bi);
            if c == g {
                let mut p = vec![];
                let mut k = g;
                while k != usize::MAX {
                    p.push((self.nav[k].x, self.nav[k].z));
                    k = came[k];
                }
                p.reverse();
                return p;
            }
            closed[c] = true;
            for &nb in &self.nav[c].n {
                if closed[nb] {
                    continue;
                }
                let t = gs[c] + ((self.nav[c].x - self.nav[nb].x).powi(2) + (self.nav[c].z - self.nav[nb].z).powi(2)).sqrt();
                if t < gs[nb] {
                    came[nb] = c;
                    gs[nb] = t;
                    fs[nb] = t + h(nb);
                    if !open.contains(&nb) {
                        open.push(nb);
                    }
                }
            }
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::meta;

    #[test]
    fn chute_et_sol() {
        let w = World::new(meta().map("cratere"));
        let (mut p, mut v, mut g) = (Vec3::new(5.0, 3.0, 22.0), Vec3::ZERO, false);
        for _ in 0..100 {
            v.y -= w.gravity * 0.05;
            w.step(&mut Body { pos: &mut p, vel: &mut v, on_ground: &mut g }, 0.05);
        }
        assert!(g && p.y.abs() < 1e-3, "{p:?}");
    }

    #[test]
    fn vide_de_la_station() {
        let w = World::new(meta().map("station"));
        let (mut p, mut v, mut g) = (Vec3::new(22.5, 0.5, 2.5), Vec3::ZERO, false);
        let mut fell = false;
        for _ in 0..200 {
            v.y -= w.gravity * 0.05;
            fell |= w.step(&mut Body { pos: &mut p, vel: &mut v, on_ground: &mut g }, 0.05);
        }
        assert!(fell, "{p:?}");
    }

    #[test]
    fn navigation() {
        let w = World::new(meta().map("cratere"));
        let path = w.a_star(w.nearest_node(0.0, 27.0), w.nearest_node(0.0, -27.0));
        assert!(path.len() > 5);
    }
}
