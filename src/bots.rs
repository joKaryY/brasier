//! Intelligence des bots : portage de updateBot() du jeu web.

use crate::game::{rand, Ch, Game, PK, W};
use crate::data::rules;
use bevy::prelude::*;

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut d = b - a;
    while d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    while d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    a + d * t
}

fn nav_to(g: &mut Game, b: usize, x: f32, z: f32, dt: f32) -> Vec3 {
    let p = g.f[b].pos;
    if g.world.seg_free(p.x, p.z, x, z, 0.45) {
        g.f[b].ai.as_mut().unwrap().path.clear();
        return Vec3::new(x - p.x, 0.0, z - p.z);
    }
    let need = {
        let ai = g.f[b].ai.as_mut().unwrap();
        ai.repath_t -= dt;
        ai.repath_t <= 0.0 || ai.path.is_empty()
    };
    if need {
        let path = g.world.a_star(g.world.nearest_node(p.x, p.z), g.world.nearest_node(x, z));
        let ai = g.f[b].ai.as_mut().unwrap();
        ai.repath_t = 0.6;
        ai.path = path;
        ai.pi = 0;
    }
    let ai = g.f[b].ai.as_ref().unwrap();
    let mut pi = ai.pi;
    let path = ai.path.clone();
    while pi < path.len() {
        let n = path[pi];
        if ((n.0 - p.x).powi(2) + (n.1 - p.z).powi(2)).sqrt() < 1.0 {
            pi += 1;
        } else {
            break;
        }
    }
    if pi + 1 < path.len() {
        let n = path[pi + 1];
        if g.world.seg_free(p.x, p.z, n.0, n.1, 0.45) {
            pi += 1;
        }
    }
    g.f[b].ai.as_mut().unwrap().pi = pi;
    if pi < path.len() {
        let n = path[pi];
        return Vec3::new(n.0 - p.x, 0.0, n.1 - p.z);
    }
    Vec3::new(x - p.x, 0.0, z - p.z)
}

fn choose_target(g: &Game, b: usize) -> Option<usize> {
    let eye = g.f[b].eye();
    let mut best = None;
    let mut bs = 1e9f32;
    for (i, f) in g.f.iter().enumerate() {
        if i == b || f.dead || f.gone || f.ghost_t > 0.0 || !g.is_enemy(i, b) {
            continue;
        }
        let d = g.f[b].pos.distance(f.pos);
        if f.invis_t > 0.0 && d > 6.0 {
            continue;
        }
        let vis = g.world.seg_clear(eye, f.pos + Vec3::Y * 1.2);
        let s = d + if vis { 0.0 } else { 15.0 } + if f.local { -2.0 } else { 0.0 };
        if s < bs {
            bs = s;
            best = Some(i);
        }
    }
    best
}

fn lead_dir(g: &Game, b: usize, t: usize, speed: f32, y_off: Option<f32>) -> Vec3 {
    let o = g.f[b].eye();
    let tg = &g.f[t];
    let d = o.distance(tg.pos);
    let tt = d / speed;
    let mut aim = tg.pos + tg.vel * tt * 0.8;
    aim.y = tg.pos.y + y_off.unwrap_or(if tg.on_ground { 0.4 } else { 1.0 });
    (aim - o).normalize()
}

pub fn update_bot(g: &mut Game, b: usize, dt: f32) {
    let d = g.diff;
    let cfg = rules().cfg;
    g.tick_f(b, dt);
    if g.f[b].dead {
        g.f[b].dead_t += dt;
        return;
    }
    let frozen = g.frozen();
    {
        let need = {
            let ai = g.f[b].ai.as_mut().unwrap();
            ai.tgt_t -= dt;
            ai.tgt_t <= 0.0 || ai.tgt.is_none()
        };
        let cur_dead = g.f[b].ai.as_ref().unwrap().tgt.is_some_and(|t| g.f[t].dead);
        if need || cur_dead {
            let t = choose_target(g, b);
            let ai = g.f[b].ai.as_mut().unwrap();
            ai.tgt_t = 0.6;
            ai.tgt = t;
        }
    }
    let tg = g.f[b].ai.as_ref().unwrap().tgt;
    let eye = g.f[b].eye();
    let mut los = false;
    let mut dist = 99.0;
    let mut to_p = Vec3::ZERO;
    if let Some(t) = tg {
        let visible = !(g.f[t].invis_t > 0.0 && g.f[b].pos.distance(g.f[t].pos) > 6.0);
        los = visible && g.world.seg_clear(eye, g.f[t].pos + Vec3::Y * 1.2);
        to_p = Vec3::new(g.f[t].pos.x - g.f[b].pos.x, 0.0, g.f[t].pos.z - g.f[b].pos.z);
        dist = to_p.length();
        if dist > 1e-3 {
            to_p /= dist;
        }
    }
    {
        let tpos = tg.map(|t| g.f[t].pos);
        let (bhp, thp) = (g.f[b].hp, tg.map(|t| g.f[t].hp));
        let ai = g.f[b].ai.as_mut().unwrap();
        if los {
            ai.last_seen = tpos.unwrap();
            ai.seen_ago = 0.0;
            ai.react += dt;
        } else {
            ai.seen_ago += dt;
            ai.react = 0.0;
        }
        ai.mode_t -= dt;
        if ai.mode_t <= 0.0 {
            ai.mode_t = rand(2.0, 4.5);
            let k = if thp.is_some_and(|h| bhp >= h) { 1.25 } else { 0.7 };
            ai.rush = fastrand::f32() < d.aggr * k;
        }
    }
    let mut mv = Vec3::ZERO;
    let bp = g.f[b].pos;
    let mut pack = None;
    if g.f[b].hp < g.f[b].max_hp * 0.45 {
        let mut bd = 1e9;
        for p in &g.packs {
            if !p.active || p.pos.y > 0.1 {
                continue;
            }
            let dd = p.pos.distance(bp);
            if dd < bd {
                bd = dd;
                pack = Some(p.pos);
            }
        }
    }
    let mut wpn = None;
    if g.f[b].special.is_none() {
        let mut bd = 18.0;
        for w in &g.wsp {
            if !w.active || w.pos.y > 0.1 {
                continue;
            }
            let dd = w.pos.distance(bp);
            if dd < bd {
                bd = dd;
                wpn = Some(w.pos);
            }
        }
    }
    let zone_out = g.m.zone && (bp.x * bp.x + bp.z * bp.z).sqrt() > g.m.zone_r - 4.0;
    if frozen {
    } else if zone_out {
        mv = nav_to(g, b, 0.0, 0.0, dt);
    } else if let Some(p) = pack.filter(|_| !(los && dist < 5.0)) {
        mv = nav_to(g, b, p.x, p.z, dt);
    } else if let Some(w) = wpn.filter(|_| !los || dist > 20.0) {
        mv = nav_to(g, b, w.x, w.z, dt);
    } else if los {
        let rush = g.f[b].ai.as_ref().unwrap().rush;
        let pref = if rush {
            1.4
        } else {
            match g.f[b].weapon {
                W::Shotgun => 4.0,
                W::Flamer => 5.0,
                W::Sniper | W::Crossbow => 18.0,
                W::Smg => 8.0,
                _ => d.pref,
            }
        };
        let ai = g.f[b].ai.as_mut().unwrap();
        ai.strafe_t -= dt;
        if ai.strafe_t <= 0.0 {
            ai.strafe *= -1.0;
            ai.strafe_t = rand(0.6, 1.8);
        }
        let radial = ((dist - pref) / 3.0).clamp(-1.0, 1.0);
        let sa = if rush { 0.35 } else { 1.0 };
        mv = Vec3::new(to_p.x * radial - to_p.z * ai.strafe * sa, 0.0, to_p.z * radial + to_p.x * ai.strafe * sa);
    } else if let Some(t) = tg {
        let ai = g.f[b].ai.as_ref().unwrap();
        let tp = if ai.seen_ago < 2.5 { ai.last_seen } else { g.f[t].pos };
        mv = nav_to(g, b, tp.x, tp.z, dt);
    }
    if let Some(obj) = g.bot_objective(b) {
        if !frozen && pack.is_none() && !zone_out && !(los && dist < 9.0) {
            mv = nav_to(g, b, obj.x, obj.z, dt);
            if ((obj.x - g.f[b].pos.x).powi(2) + (obj.z - g.f[b].pos.z).powi(2)).sqrt() < 1.2 {
                mv = Vec3::ZERO;
            }
        }
    }
    let ml = mv.length();
    if ml > 1e-3 {
        mv /= ml;
    }
    if ml > 0.1 && !g.world.voids.is_empty() && g.f[b].on_ground {
        let (ax, az) = (bp.x + mv.x * 1.3, bp.z + mv.z * 1.3);
        if g.world.over_void(ax, az) && !g.world.bridges.iter().any(|br| br.has(ax, az, 0.0)) {
            mv = -mv;
            let ai = g.f[b].ai.as_mut().unwrap();
            ai.strafe *= -1.0;
        }
    }
    let speed = g.f[b].ch.def().speed * 0.86;
    g.move_toward(b, mv.x, mv.z, speed, dt);
    {
        let pos = g.f[b].pos;
        let on_ground = g.f[b].on_ground;
        let ai = g.f[b].ai.as_mut().unwrap();
        ai.stuck_t += dt;
        let mut jump = false;
        if ai.stuck_t > 0.7 {
            let moved = ((pos.x - ai.last_pos.x).powi(2) + (pos.z - ai.last_pos.z).powi(2)).sqrt();
            if ml > 0.1 && moved < 0.45 && !frozen {
                ai.strafe *= -1.0;
                ai.repath_t = 0.0;
                jump = on_ground;
            }
            ai.stuck_t = 0.0;
            ai.last_pos = pos;
        }
        if jump {
            g.f[b].vel.y = cfg.jump;
        }
    }
    let face = if los { Some(to_p) } else if ml > 0.1 { Some(mv) } else { None };
    if let Some(fc) = face {
        let y = g.f[b].yaw;
        g.f[b].yaw = lerp_angle(y, (-fc.x).atan2(-fc.z), 1.0 - (-12.0 * dt).exp());
    }
    let Some(t) = tg else { return };
    if frozen {
        return;
    }
    if let Some(s) = g.f[b].special.filter(|_| !g.m.gun) {
        let want = (s == W::Shotgun && dist < 12.0)
            || (s == W::Sniper && dist > 10.0)
            || (s == W::Grenade && dist > 6.0 && dist < 26.0)
            || (s == W::Smg && dist < 22.0)
            || (s == W::Crossbow && dist > 8.0)
            || (s == W::Flamer && dist < 8.0);
        g.f[b].weapon = if want { s } else { W::Pistol };
    }
    // vise un peu la tête quand la cible est au loin
    let tpos = g.f[t].pos;
    g.f[b].pitch = ((tpos.y + 1.2 - eye.y) / dist.max(0.5)).atan();
    if los {
        let react = g.f[b].ai.as_ref().unwrap().react;
        if dist < 2.3 && (tpos.y - g.f[b].pos.y).abs() < 1.5 && g.f[b].melee_cd <= 0.0 {
            g.melee_attack(b);
        } else if react > d.react && g.f[b].shoot_cd <= 0.0 && g.f[b].reload_t <= 0.0 {
            let dir = if g.f[b].weapon == W::Grenade {
                let mut dd = lead_dir(g, b, t, 24.0, Some(0.3));
                dd.y += dist * 0.012;
                dd.normalize()
            } else {
                let mut tgp = tpos;
                tgp.y += rand(1.0, 1.7);
                (tgp - eye).normalize()
            };
            let tf = &g.f[t];
            let extra = d.spread + Vec2::new(tf.vel.x, tf.vel.z).length() * 0.0032 + if tf.dash_t > 0.0 { 0.05 } else { 0.0 } + if tf.invis_t > 0.0 { 0.05 } else { 0.0 };
            let w = g.f[b].weapon;
            if !g.fire_weapon(b, dir, if w == W::Sniper { extra * 0.6 } else { extra }) && w == W::Pistol {
                g.start_reload(b);
            }
        }
    }
    let f = &g.f[b];
    if f.weapon == W::Pistol && (f.ammo == 0 || (!los && f.ammo < 6)) {
        g.start_reload(b);
    }
    let f = &g.f[b];
    if f.weapon == W::Shotgun && (f.s_mag == 0 || (!los && f.s_mag < 3)) {
        g.start_reload(b);
    }
    let decide = {
        let ai = g.f[b].ai.as_mut().unwrap();
        ai.decide_t -= dt;
        if ai.decide_t <= 0.0 {
            ai.decide_t = 0.4;
            true
        } else {
            false
        }
    };
    if !decide {
        return;
    }
    let ch = g.f[b].abil;
    let ultk = g.f[b].ultk;
    if los && g.f[b].abil_cd <= 0.0 && dist > 2.5 && dist < 34.0 && fastrand::f32() < d.abil {
        let chest = (g.f[t].pos + Vec3::Y * 1.2 - g.f[b].eye()).normalize_or_zero();
        let pk = match ch {
            Ch::Pyro => Some(PK::Fb),
            Ch::Givre => Some(PK::Ice),
            Ch::Ninja => Some(PK::Shur),
            Ch::Vampire => Some(PK::Blood),
            _ => None,
        };
        if let Some(pk) = pk {
            if dist > 4.0 {
                let dir = lead_dir(g, b, t, pk.def().speed, if ch == Ch::Pyro { None } else { Some(1.1) });
                g.use_ability(b, dir);
            }
        } else {
            match ch {
                Ch::Tempete if dist < 22.0 => g.use_ability(b, chest),
                Ch::Golem if dist < 9.0 => g.use_ability(b, chest),
                // le Spectre se rapproche, ou fuit quand il a peu de vie
                Ch::Spectre if dist > 12.0 => g.use_ability(b, chest),
                Ch::Spectre if g.f[b].hp < g.f[b].max_hp * 0.35 => g.use_ability(b, -chest),
                _ => {}
            }
        }
    }
    if g.f[b].ult >= 100.0 && los {
        let rush = g.f[b].ai.as_ref().unwrap().rush;
        match ultk {
            Ch::Pyro => g.use_ult(b, tpos),
            Ch::Givre if dist < 9.0 => g.use_ult(b, tpos),
            Ch::Ninja if g.f[b].hp < g.f[b].max_hp * 0.6 || rush => g.use_ult(b, tpos),
            Ch::Tempete => g.use_ult(b, tpos),
            Ch::Golem if dist < 7.0 => g.use_ult(b, tpos),
            Ch::Spectre if g.f[b].hp < g.f[b].max_hp * 0.5 => g.use_ult(b, tpos),
            Ch::Vampire if dist < 15.0 => g.use_ult(b, tpos),
            _ => {}
        }
    }
    if g.f[b].shield_cd <= 0.0 && g.now - g.f[b].last_hurt < 0.6 && g.f[b].hp < g.f[b].max_hp * 0.7 && fastrand::f32() < d.abil {
        g.do_shield(b);
    }
    if g.f[b].dash_cd <= 0.0 {
        let mut dodge = None;
        for p in &g.projs {
            let Some(o) = p.owner else { continue };
            if !g.is_enemy(o, b) {
                continue;
            }
            let rel = g.f[b].pos - p.pos;
            if rel.length() < 10.0 && rel.dot(p.vel) > 0.0 {
                let mut dd = Vec3::new(-p.vel.z, 0.0, p.vel.x);
                if fastrand::bool() {
                    dd = -dd;
                }
                dodge = Some(dd);
            }
        }
        let rush = g.f[b].ai.as_ref().unwrap().rush;
        let strafe = g.f[b].ai.as_ref().unwrap().strafe;
        if let Some(dd) = dodge.filter(|_| fastrand::f32() < d.dodge) {
            g.do_dash(b, dd);
        } else if g.now - g.f[b].last_hurt < 0.5 && fastrand::f32() < d.dodge * 0.6 {
            g.do_dash(b, Vec3::new(-to_p.z * strafe, 0.0, to_p.x * strafe));
        } else if rush && los && dist > 6.0 && dist < 16.0 && fastrand::f32() < 0.35 {
            g.do_dash(b, to_p);
        }
    }
    if los && g.f[b].on_ground && fastrand::f32() < d.jump {
        g.f[b].vel.y = cfg.jump;
    }
    let f = &mut g.f[b];
    if f.ch == Ch::Ninja && !f.on_ground && f.jumps < 2 && f.vel.y < 2.0 && fastrand::f32() < 0.3 {
        f.vel.y = cfg.jump * 0.92;
        f.jumps = 2;
    }
}

#[cfg(test)]
mod tests {
    use crate::game::*;
    use bevy::math::{Vec2, Vec3};

    /// Partie simulée sans écran : le joueur local est aussi piloté comme un bot.
    fn simulate(mode: &str, map: &str, secs: f32) -> Game {
        let mut g = Game::new(&MatchCfg { mode: mode.into(), map: map.into(), ch: Ch::Pyro, diff: "normal".into(), nick: String::new(), abil: None, ult: None, train_inf: false, online: None });
        g.f[P].bot = true;
        g.f[P].ai = Some(Ai::new());
        let mut inp = Input::default();
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        while t < secs && !g.m.over {
            g.update(dt, &mut inp);
            g.fx.clear();
            t += dt;
            for f in &g.f {
                assert!(f.pos.is_finite(), "position invalide");
            }
        }
        g
    }

    #[test]
    fn chacun_pour_soi_sur_les_trois_cartes() {
        for map in crate::data::MAP_IDS {
            let g = simulate("ffa", map, 240.0);
            let kills: u32 = g.f.iter().map(|f| f.kills).sum();
            let deaths: u32 = g.f.iter().map(|f| f.deaths).sum();
            println!("{map}: éliminations {kills}, morts {deaths}, fini {}", g.m.over);
            assert!(kills >= 3, "{map}: les bots ne se battent pas ({kills})");
        }
    }

    #[test]
    fn duel_en_manches() {
        let g = simulate("duel", "cratere", 400.0);
        println!("duel: manches {:?} manche {} fini {}", g.m.round_wins, g.m.round, g.m.over);
        assert!(g.m.round >= 2);
    }

    #[test]
    fn deux_contre_deux() {
        let g = simulate("teams", "glacier", 300.0);
        println!("2v2: {} - {} fini {}", g.team_score(0), g.team_score(1), g.m.over);
        assert!(g.team_score(0) + g.team_score(1) >= 3);
    }

    #[test]
    fn pouvoirs_au_choix() {
        let mut g = Game::new(&MatchCfg { mode: "ffa".into(), map: "cratere".into(), ch: Ch::Pyro, diff: "normal".into(), nick: String::new(), abil: Some(Ch::Givre), ult: Some(Ch::Ninja), train_inf: false, online: None });
        g.m.freeze_t = 0.0;
        let d = g.f[P].look();
        g.use_ability(P, d);
        assert_eq!(g.projs.last().map(|p| p.kind), Some(PK::Ice));
        assert_eq!(g.f[P].abil_cd, Ch::Givre.def().abil_cd);
        g.f[P].ult = 100.0;
        g.use_ult(P, Vec3::ZERO);
        assert!(g.f[P].invis_t > 0.0 && g.f[P].met_q.is_none());
        assert_eq!(g.f[P].max_hp, 100.0);
    }

    #[test]
    fn modes_a_objectif() {
        let g = simulate("ctf", "cratere", 400.0);
        println!("ctf: captures {:?} fini {}", g.m.caps, g.m.over);
        assert!(g.m.caps[0] + g.m.caps[1] >= 1, "aucune capture");
        let g = simulate("koth", "glacier", 300.0);
        println!("koth: points {:?} fini {}", g.m.kp.iter().map(|v| v.round()).collect::<Vec<_>>(), g.m.over);
        assert!(g.m.kp.iter().cloned().fold(0.0, f32::max) > 20.0);
        let g = simulate("gun", "station", 400.0);
        println!("gun: éliminations {:?} fini {}", g.f.iter().map(|f| f.kills).collect::<Vec<_>>(), g.m.over);
        assert!(g.f.iter().any(|f| f.gun_lvl >= 1));
        let g = simulate("zone", "cratere", 300.0);
        println!("zone: manches {:?} rayon {:.0} fini {}", g.m.round_wins, g.m.zone_r, g.m.over);
        assert!(g.m.round >= 2);
    }

    #[test]
    fn entrainement() {
        let mut g = Game::new(&MatchCfg { mode: "training".into(), map: "cratere".into(), ch: Ch::Pyro, diff: "normal".into(), nick: String::new(), abil: None, ult: None, train_inf: false, online: None });
        assert_eq!(g.f.len(), 1);
        assert_eq!(g.m.train.targets.len(), 7);
        g.m.freeze_t = 0.0;
        // vise chaque cible et tire
        let mut inp = Input::default();
        for _ in 0..600 {
            let cam = g.cam_pos();
            let vis = g.m.train.targets.iter().find(|t| t.alive && g.world.seg_clear(cam, t.c)).map(|t| t.c);
            let tc = match vis {
                Some(c) => Some(c),
                None => g.m.train.targets.iter().find(|t| t.alive).map(|t| t.c),
            };
            if vis.is_none() {
                if let Some(c) = tc {
                    g.f[P].pos = Vec3::new(c.x, 0.0, c.z + 3.0);
                }
            }
            if let Some(c) = tc {
                let d = c - g.cam_pos();
                g.f[P].yaw = (-d.x).atan2(-d.z);
                g.f[P].pitch = (d.y / Vec3::new(d.x, 0.0, d.z).length()).atan();
            }
            inp.mouse_down = true;
            g.update(1.0 / 60.0, &mut inp);
            g.fx.clear();
            inp.mouse_down = false;
            g.update(1.0 / 60.0, &mut inp);
            g.fx.clear();
        }
        println!("entraînement: {} points, {} cibles", g.m.train.score, g.m.train.hits);
        assert!(g.m.train.hits >= 3);
    }

    #[test]
    fn nouvelles_armes() {
        let mut g = Game::new(&MatchCfg { mode: "ffa".into(), map: "cratere".into(), ch: Ch::Pyro, diff: "normal".into(), nick: String::new(), abil: None, ult: None, train_inf: false, online: None });
        g.m.freeze_t = 0.0;
        assert_eq!(g.wsp.iter().filter(|w| matches!(w.w, W::Smg | W::Crossbow | W::Flamer)).count(), 3);
        // un bot juste devant, à 5 m
        g.f[P].pos = Vec3::new(0.0, 0.0, 26.0);
        g.f[P].yaw = 0.0;
        g.f[P].pitch = 0.0;
        g.f[1].pos = Vec3::new(0.0, 0.0, 21.0);
        g.f[1].bot = false;
        for w in [W::Smg, W::Flamer] {
            g.f[1].hp = 100.0;
            g.f[P].special = Some(w);
            g.f[P].weapon = w;
            g.f[P].s_ammo = w.def().ammo;
            let d = (g.f[1].pos + Vec3::Y * 1.0 - g.cam_pos()).normalize();
            for _ in 0..5 {
                g.fire_weapon(P, d, 0.0);
            }
            assert!(g.f[1].hp < 100.0, "{:?} ne blesse pas", w);
        }
        // le lance-flammes ne porte pas à 20 m
        g.f[1].hp = 100.0;
        g.f[1].pos = Vec3::new(0.0, 0.0, 6.0);
        g.f[P].s_ammo = 50;
        let d = (g.f[1].pos + Vec3::Y - g.cam_pos()).normalize();
        for _ in 0..5 {
            g.fire_weapon(P, d, 0.0);
        }
        assert_eq!(g.f[1].hp, 100.0);
        g.f[P].special = Some(W::Crossbow);
        g.f[P].weapon = W::Crossbow;
        g.f[P].s_ammo = 6;
        g.fire_weapon(P, d, 0.0);
        assert_eq!(g.projs.last().map(|p| p.kind), Some(PK::Bolt));
    }

    /// Place le joueur et un bot face à face, à `d` mètres, sur un terrain dégagé.
    fn face_to_face(g: &mut Game, d: f32) -> usize {
        let t = 1;
        let nodes: Vec<(f32, f32)> = g.world.nav.iter().map(|n| (n.x, n.z)).collect();
        for (nx, nz) in nodes {
            let n = Vec2::new(nx, nz);
            let a = Vec3::new(n.x, g.world.support_y(n.x, n.y, 5.0), n.y);
            let b = a + Vec3::X * d;
            let bg = g.world.support_y(b.x, b.z, 5.0);
            if (bg - a.y).abs() > 0.05 || g.world.over_void(b.x, b.z) || g.world.in_lava(a) || g.world.in_lava(Vec3::new(b.x, bg, b.z)) {
                continue;
            }
            if g.world.blocked_at(a.x, a.z, 0.6) || g.world.blocked_at(b.x, b.z, 0.6) || !g.world.seg_clear(a + Vec3::Y * 1.2, b + Vec3::Y * 1.2) {
                continue;
            }
            g.f[P].pos = a;
            g.f[P].yaw = -std::f32::consts::FRAC_PI_2; // regarde vers +x
            g.f[P].pitch = 0.0;
            g.f[t].pos = Vec3::new(b.x, bg, b.z);
            g.f[t].bot = false;
            g.f[t].ai = None;
            return t;
        }
        panic!("pas d’emplacement dégagé");
    }

    fn power_game(ch: Ch) -> Game {
        let mut g = Game::new(&MatchCfg { mode: "duel".into(), map: "desert".into(), ch, diff: "normal".into(), nick: String::new(), abil: None, ult: None, train_inf: false, online: None });
        g.m.freeze_t = 0.0;
        g
    }

    fn run(g: &mut Game, secs: f32) {
        let mut inp = Input::default();
        for _ in 0..(secs * 60.0) as usize {
            g.update(1.0 / 60.0, &mut inp);
        }
    }

    #[test]
    fn nouveaux_personnages() {
        // Tempête : l'éclair touche la cible visée
        let mut g = power_game(Ch::Tempete);
        let t = face_to_face(&mut g, 8.0);
        let hp = g.f[t].hp;
        let o = g.cam_pos();
        let d = (g.f[t].pos + Vec3::Y * 1.2 - o).normalize();
        g.arc_lightning(P, o, d);
        assert!(g.f[t].hp <= hp - 27.0, "arc électrique : {} -> {}", hp, g.f[t].hp);
        // Orage : des éclairs autour du point visé
        let hp = g.f[t].hp;
        g.f[P].ult = 100.0;
        let aim = g.f[t].pos;
        g.use_ult(P, aim);
        run(&mut g, 3.0);
        assert!(g.f[t].hp < hp || g.f[t].dead, "orage sans effet");

        // Golem : la charge percute
        let mut g = power_game(Ch::Golem);
        assert_eq!(g.f[P].max_hp, 150.0);
        let t = face_to_face(&mut g, 4.0);
        let hp = g.f[t].hp;
        let fw = g.f[P].forward();
        g.use_ability(P, fw);
        run(&mut g, 0.6);
        assert!(g.f[t].hp <= hp - 29.0, "charge : {} -> {}", hp, g.f[t].hp);
        // Séisme
        let t = face_to_face(&mut g, 5.0);
        let hp = g.f[t].hp;
        g.f[P].ult = 100.0;
        let p = g.f[P].pos;
        g.use_ult(P, p);
        assert!(g.f[t].hp < hp && g.f[t].slow_t > 1.0, "séisme");

        // Spectre : téléportation, puis intouchable
        let mut g = power_game(Ch::Spectre);
        face_to_face(&mut g, 12.0);
        let p0 = g.f[P].pos;
        let fw = g.f[P].forward();
        g.use_ability(P, fw);
        assert!(g.f[P].pos.distance(p0) > 3.0, "passe-ombre");
        g.f[P].ult = 100.0;
        let p = g.f[P].pos;
        g.use_ult(P, p);
        let hp = g.f[P].hp;
        assert_eq!(g.damage(P, 50.0, Some(1), "body", None, None), 0.0);
        assert_eq!(g.f[P].hp, hp);

        // Vampire : la morsure blesse et soigne
        let mut g = power_game(Ch::Vampire);
        let t = face_to_face(&mut g, 6.0);
        g.f[P].hp = 40.0;
        let hp = g.f[t].hp;
        let o = g.f[P].eye();
        let d = (g.f[t].pos + Vec3::Y * 1.1 - o).normalize();
        g.use_ability(P, d);
        run(&mut g, 0.5);
        assert!(g.f[t].hp <= hp - 31.0, "morsure : {} -> {}", hp, g.f[t].hp);
        assert!(g.f[P].hp >= 71.0, "soin de la morsure : {}", g.f[P].hp);
        // Nuée : vol de vie
        g.f[P].ult = 100.0;
        let p = g.f[P].pos;
        g.use_ult(P, p);
        g.f[P].hp = 30.0;
        g.damage(t, 20.0, Some(P), "body", None, None);
        assert!(g.f[P].hp >= 39.0, "nuée : {}", g.f[P].hp);

        // les bots savent jouer les nouveaux personnages
        for ch in [Ch::Tempete, Ch::Golem, Ch::Spectre, Ch::Vampire] {
            let mut g = Game::new(&MatchCfg { mode: "ffa".into(), map: "cratere".into(), ch, diff: "difficile".into(), nick: String::new(), abil: None, ult: None, train_inf: false, online: None });
            for f in g.f.iter_mut() {
                f.ch = ch;
                f.abil = ch;
                f.ultk = ch;
                f.ult = 100.0;
            }
            g.f[P].bot = true;
            g.f[P].ai = Some(crate::game::Ai::new());
            run(&mut g, 40.0);
            let kills: u32 = g.f.iter().map(|f| f.kills).sum();
            assert!(kills > 0, "aucune élimination avec {:?}", ch);
        }
    }
}
