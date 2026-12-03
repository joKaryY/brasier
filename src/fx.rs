//! Effets visuels : traçantes, étincelles, fumée, explosions, éclairs de
//! lumière, projectiles, aura du blizzard (comme les effets du jeu web).

use crate::data::hex;
use crate::game::{Fx, Game, PK};
use crate::play::InMatch;
use crate::stage::{Billboard, Shared};
use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use std::collections::HashMap;

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, (consume, animate, sync_projs, auras).chain().run_if(resource_exists::<Game>));
    }
}

#[derive(Resource)]
struct FxRes {
    cube: Handle<Mesh>,
    tube: Handle<Mesh>,
    sphere: Handle<Mesh>,
    ring: Handle<Mesh>,
    unlit: HashMap<u32, Handle<StandardMaterial>>,
    add: HashMap<u32, Handle<StandardMaterial>>,
    gren: Handle<StandardMaterial>,
    lights: usize,
}

impl FxRes {
    fn unlit(&mut self, mats: &mut Assets<StandardMaterial>, c: u32) -> Handle<StandardMaterial> {
        self.unlit.entry(c).or_insert_with(|| mats.add(StandardMaterial { base_color: hex(c), unlit: true, ..default() })).clone()
    }
    fn add(&mut self, mats: &mut Assets<StandardMaterial>, c: u32) -> Handle<StandardMaterial> {
        self.add
            .entry(c)
            .or_insert_with(|| mats.add(StandardMaterial { base_color: hex(c).with_alpha(0.75), unlit: true, alpha_mode: AlphaMode::Add, cull_mode: None, ..default() }))
            .clone()
    }
}

#[derive(Component)]
struct Spark {
    v: Vec3,
    life: f32,
    max: f32,
    g: f32,
}

#[derive(Component)]
struct Tracer {
    life: f32,
    max: f32,
    thick: f32,
}

#[derive(Component)]
struct Puff {
    v: Vec3,
    life: f32,
    max: f32,
    size: f32,
    mat: Handle<StandardMaterial>,
    op: f32,
}

#[derive(Component)]
struct Boom {
    t: f32,
    dur: f32,
    s0: f32,
    s1: f32,
    op: f32,
    mat: Handle<StandardMaterial>,
}

#[derive(Component)]
struct FlashLight {
    t: f32,
    dur: f32,
    max: f32,
}

#[derive(Component)]
struct ProjVis(u64);

#[derive(Component)]
struct Aura(usize);

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let mut tube = Mesh::from(Cylinder::new(0.018, 1.0));
    tube.translate_by(Vec3::Y * 0.5);
    commands.insert_resource(FxRes {
        cube: meshes.add(Cuboid::new(0.07, 0.07, 0.07)),
        tube: meshes.add(tube),
        sphere: meshes.add(Sphere::new(1.0).mesh().uv(20, 14)),
        ring: meshes.add(Torus::new(9.5, 10.0)),
        unlit: HashMap::new(),
        add: HashMap::new(),
        gren: mats.add(StandardMaterial { base_color: hex(0x2a3a2a), perceptual_roughness: 0.5, ..default() }),
        lights: 0,
    });
}

#[allow(clippy::too_many_arguments)]
fn spawn_puff(commands: &mut Commands, shared: &Shared, mats: &mut Assets<StandardMaterial>, p: Vec3, size: f32, color: u32) {
    let op = if size > 0.5 { 0.42 } else { 0.22 };
    let mat = mats.add(StandardMaterial { base_color: hex(color).with_alpha(op), base_color_texture: Some(shared.glow.clone()), unlit: true, alpha_mode: AlphaMode::Blend, ..default() });
    let off = Vec3::new(fastrand::f32() * 0.4 - 0.2, fastrand::f32() * 0.3 - 0.1, fastrand::f32() * 0.4 - 0.2) * size;
    let life = 0.6 + fastrand::f32() * 0.5;
    commands.spawn((
        Mesh3d(shared.quad.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(p + off).with_scale(Vec3::splat(size)),
        Billboard { base: Vec2::splat(size), kind: 0, seed: 0.0 },
        Puff { v: Vec3::new(fastrand::f32() * 0.6 - 0.3, 0.3 + fastrand::f32() * 0.4, fastrand::f32() * 0.6 - 0.3), life, max: life, size, mat, op },
        NotShadowCaster,
        NotShadowReceiver,
        InMatch,
    ));
}

#[allow(clippy::too_many_arguments)]
fn consume(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut res: ResMut<FxRes>,
    shared: Res<Shared>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    lights: Query<Entity, With<FlashLight>>,
    sparks: Query<Entity, With<Spark>>,
) {
    let list = std::mem::take(&mut game.fx);
    let n_sparks = sparks.iter().count();
    let mut budget = 260usize.saturating_sub(n_sparks);
    let station = game.m.map == "station";
    let mut burst = |commands: &mut Commands, res: &mut FxRes, mats: &mut Assets<StandardMaterial>, p: Vec3, color: u32, n: u32, speed: f32, life: f32, grav: f32| {
        let mat = res.unlit(mats, color);
        for _ in 0..n {
            if budget == 0 {
                return;
            }
            budget -= 1;
            let v = Vec3::new(fastrand::f32() * 2.0 - 1.0, fastrand::f32() * 1.5 - 0.3, fastrand::f32() * 2.0 - 1.0).normalize_or_zero() * speed * (0.4 + fastrand::f32() * 0.6);
            let l = life * (0.6 + fastrand::f32() * 0.6);
            commands.spawn((Mesh3d(res.cube.clone()), MeshMaterial3d(mat.clone()), Transform::from_translation(p), Spark { v, life: l, max: l, g: grav }, NotShadowCaster, InMatch));
        }
    };
    let mut n_lights = lights.iter().count();
    for fx in list {
        match fx {
            Fx::Tracer { a, b, color, thick, life } => {
                let d = b - a;
                let l = d.length();
                if l < 0.01 {
                    continue;
                }
                let mat = res.add(&mut mats, color);
                commands.spawn((
                    Mesh3d(res.tube.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(a).with_rotation(Quat::from_rotation_arc(Vec3::Y, d / l)).with_scale(Vec3::new(thick, l, thick)),
                    Tracer { life, max: life, thick },
                    NotShadowCaster,
                    NotShadowReceiver,
                    InMatch,
                ));
            }
            Fx::Burst { p, color, n, speed, life, grav } => burst(&mut commands, &mut res, &mut mats, p, color, n, speed, life, grav),
            Fx::Smoke { p, n, size, color } => {
                for _ in 0..n {
                    spawn_puff(&mut commands, &shared, &mut mats, p, size, color);
                }
            }
            Fx::Flash { p, color, intensity, dur, dist } => {
                if n_lights >= 6 {
                    continue;
                }
                n_lights += 1;
                res.lights += 1;
                let max = intensity * 9000.0;
                commands.spawn((PointLight { color: hex(color), intensity: max, range: dist, shadows_enabled: false, ..default() }, Transform::from_translation(p), FlashLight { t: dur, dur, max }, InMatch));
            }
            Fx::Impact { p, big } => {
                let n = surface_normal(&game, p).unwrap_or(Vec3::Y);
                let out = p + n * 0.05;
                burst(&mut commands, &mut res, &mut mats, out, if station { 0xffd27a } else { 0xa89888 }, if station { 7 } else { 5 }, if station { 5.5 } else { 3.0 }, 0.35, if station { 9.0 } else { 7.0 });
                if !station {
                    spawn_puff(&mut commands, &shared, &mut mats, p + n * 0.12, 0.16, 0x8f857e);
                }
                if big && n_lights < 6 {
                    n_lights += 1;
                    commands.spawn((PointLight { color: hex(0xffc080), intensity: 1.5 * 9000.0, range: 5.0, ..default() }, Transform::from_translation(out), FlashLight { t: 0.08, dur: 0.08, max: 1.5 * 9000.0 }, InMatch));
                }
            }
            Fx::Explosion { p, r, color } => {
                for (col, op, dur, s0, s1) in [(0xffe2a8, 0.7, 0.2, 0.3, r * 0.4), (color, 0.45, 0.45, 0.5, r * 0.85)] {
                    let mat = mats.add(StandardMaterial { base_color: hex(col).with_alpha(op), unlit: true, alpha_mode: AlphaMode::Add, cull_mode: None, ..default() });
                    commands.spawn((Mesh3d(res.sphere.clone()), MeshMaterial3d(mat.clone()), Transform::from_translation(p).with_scale(Vec3::splat(s0)), Boom { t: 0.0, dur, s0, s1, op, mat }, NotShadowCaster, NotShadowReceiver, InMatch));
                }
                for _ in 0..7 {
                    spawn_puff(&mut commands, &shared, &mut mats, p, 0.9, 0x3a3330);
                }
                for _ in 0..4 {
                    spawn_puff(&mut commands, &shared, &mut mats, p + Vec3::Y * 0.6, 1.2, 0x55504c);
                }
                burst(&mut commands, &mut res, &mut mats, p, 0xffe0a0, 16, 14.0, 0.6, 5.0);
                burst(&mut commands, &mut res, &mut mats, p, color, 16, 9.0, 0.9, 3.0);
                burst(&mut commands, &mut res, &mut mats, p, 0x2a2220, 14, 10.0, 1.1, 16.0);
                if n_lights < 8 {
                    n_lights += 1;
                    commands.spawn((PointLight { color: hex(color), intensity: 10.0 * 9000.0, range: 20.0, ..default() }, Transform::from_translation(p), FlashLight { t: 0.5, dur: 0.5, max: 10.0 * 9000.0 }, InMatch));
                }
            }
            Fx::DmgNumber { p, amt, head } => {
                commands.spawn((crate::hud::DmgNum { pos: p + Vec3::new(fastrand::f32() * 0.6 - 0.3, 0.0, fastrand::f32() * 0.6 - 0.3), t: 0.0, amt, head }, InMatch));
            }
            Fx::Shell { .. } => {}
            Fx::Sound(name, vol) => crate::sound::play(name, vol),
        }
    }
}

fn surface_normal(g: &Game, p: Vec3) -> Option<Vec3> {
    if p.y < 0.04 && p.y > -0.05 && !g.world.over_void(p.x, p.z) {
        return Some(Vec3::Y);
    }
    let mut best = None;
    let mut bd = 0.07;
    for o in &g.world.obs {
        if o.off || p.x < o.min.x - 0.06 || p.x > o.max.x + 0.06 || p.y < o.min.y - 0.06 || p.y > o.max.y + 0.06 || p.z < o.min.z - 0.06 || p.z > o.max.z + 0.06 {
            continue;
        }
        for (d, n) in [
            ((p.x - o.min.x).abs(), -Vec3::X),
            ((p.x - o.max.x).abs(), Vec3::X),
            ((p.y - o.min.y).abs(), -Vec3::Y),
            ((p.y - o.max.y).abs(), Vec3::Y),
            ((p.z - o.min.z).abs(), -Vec3::Z),
            ((p.z - o.max.z).abs(), Vec3::Z),
        ] {
            if d < bd {
                bd = d;
                best = Some(n);
            }
        }
    }
    best
}

#[allow(clippy::type_complexity)]
fn animate(
    mut commands: Commands,
    time: Res<Time>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut sparks: Query<(Entity, &mut Spark, &mut Transform), (Without<Tracer>, Without<Puff>, Without<Boom>)>,
    mut tracers: Query<(Entity, &mut Tracer, &mut Transform), (Without<Spark>, Without<Puff>, Without<Boom>)>,
    mut puffs: Query<(Entity, &mut Puff, &mut Transform, &mut Billboard), (Without<Spark>, Without<Tracer>, Without<Boom>)>,
    mut booms: Query<(Entity, &mut Boom, &mut Transform), (Without<Spark>, Without<Tracer>, Without<Puff>)>,
    mut lights: Query<(Entity, &mut FlashLight, &mut PointLight)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut s, mut t) in &mut sparks {
        s.life -= dt;
        if s.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        s.v.y -= s.g * dt;
        t.translation += s.v * dt;
        t.scale = Vec3::splat(0.4 + s.life / s.max);
    }
    for (e, mut tr, mut t) in &mut tracers {
        tr.life -= dt;
        if tr.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = tr.life / tr.max;
        t.scale.x = tr.thick * k;
        t.scale.z = tr.thick * k;
    }
    for (e, mut p, mut t, mut b) in &mut puffs {
        p.life -= dt;
        if p.life <= 0.0 {
            mats.remove(&p.mat);
            commands.entity(e).despawn();
            continue;
        }
        let k = p.life / p.max;
        t.translation += p.v * dt;
        b.base = Vec2::splat(p.size * (1.0 + (1.0 - k) * 3.0));
        if let Some(m) = mats.get_mut(&p.mat) {
            m.base_color.set_alpha(p.op * k);
        }
    }
    for (e, mut b, mut t) in &mut booms {
        b.t += dt;
        let k = (b.t / b.dur).min(1.0);
        let ease = 1.0 - (1.0 - k).powi(3);
        t.scale = Vec3::splat(b.s0 + (b.s1 - b.s0) * ease);
        if let Some(m) = mats.get_mut(&b.mat) {
            m.base_color.set_alpha((b.op * (1.0 - k * k)).max(0.0));
        }
        if k >= 1.0 {
            mats.remove(&b.mat);
            commands.entity(e).despawn();
        }
    }
    for (e, mut f, mut l) in &mut lights {
        f.t -= dt;
        if f.t <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        l.intensity = f.max * (f.t / f.dur).max(0.0);
    }
}

/// Projectiles : un objet visible par projectile de la simulation.
#[allow(clippy::too_many_arguments)]
fn sync_projs(
    mut commands: Commands,
    game: Res<Game>,
    mut res: ResMut<FxRes>,
    mut shared: ResMut<Shared>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut q: Query<(Entity, &ProjVis, &mut Transform)>,
    time: Res<Time>,
) {
    let mut seen: HashMap<u64, ()> = HashMap::new();
    for (e, pv, mut t) in &mut q {
        match game.projs.iter().find(|p| p.id == pv.0) {
            Some(p) => {
                t.translation = p.pos;
                if p.kind == PK::Shur {
                    t.rotation = Quat::from_rotation_y(time.elapsed_secs() * 30.0);
                } else if p.vel.length_squared() > 0.01 {
                    t.rotation = Quat::from_rotation_arc(Vec3::Z, p.vel.normalize());
                }
                seen.insert(pv.0, ());
            }
            None => commands.entity(e).despawn(),
        }
    }
    for p in &game.projs {
        if seen.contains_key(&p.id) {
            continue;
        }
        let s = p.kind.def();
        let (mesh_mat, scale) = match p.kind {
            PK::Ice => (res.unlit(&mut mats, 0xe8fbff), Vec3::new(0.12, 0.12, 0.4)),
            PK::Shur => (res.unlit(&mut mats, 0xe6dcff), Vec3::new(0.26, 0.05, 0.26)),
            PK::Gren => (res.gren.clone(), Vec3::splat(0.14)),
            PK::Bolt => (res.unlit(&mut mats, 0xd8f4ff), Vec3::new(0.025, 0.025, 0.42)),
            PK::Blood => (res.unlit(&mut mats, 0xff6a80), Vec3::new(0.12, 0.12, 0.3)),
            _ => (res.unlit(&mut mats, 0xfff0b0), Vec3::splat(s.size)),
        };
        let glow = match p.kind {
            PK::Met => 3.0,
            PK::Fb => 1.7,
            _ => 1.0,
        };
        let halo = shared.sprite_mat(&mut mats, false, s.color, 1.0, true);
        let quad = shared.quad.clone();
        commands
            .spawn((Transform::from_translation(p.pos), Visibility::Visible, ProjVis(p.id), InMatch))
            .with_children(|c| {
                c.spawn((Mesh3d(res.sphere.clone()), MeshMaterial3d(mesh_mat), Transform::from_scale(scale), NotShadowCaster));
                c.spawn((Mesh3d(quad), MeshMaterial3d(halo), Transform::from_scale(Vec3::splat(glow)), Billboard { base: Vec2::splat(glow), kind: 0, seed: 0.0 }, NotShadowCaster, NotShadowReceiver));
            });
    }
}

/// Anneau du blizzard autour d'un Givre qui lance son ultime.
fn auras(mut commands: Commands, game: Res<Game>, mut res: ResMut<FxRes>, mut mats: ResMut<Assets<StandardMaterial>>, mut q: Query<(Entity, &Aura, &mut Transform)>, time: Res<Time>) {
    let mut have = vec![false; game.f.len()];
    for (e, a, mut t) in &mut q {
        let on = game.f.get(a.0).is_some_and(|f| f.bliz_t > 0.0 && !f.dead);
        if !on {
            commands.entity(e).despawn();
            continue;
        }
        have[a.0] = true;
        let f = &game.f[a.0];
        t.translation = f.pos + Vec3::Y * 0.08;
        t.rotation = Quat::from_rotation_y(time.elapsed_secs() * 1.5);
    }
    for (i, f) in game.f.iter().enumerate() {
        if f.bliz_t > 0.0 && !f.dead && !have[i] {
            let m = res.add(&mut mats, 0x9feaff);
            commands.spawn((Mesh3d(res.ring.clone()), MeshMaterial3d(m), Transform::from_translation(f.pos).with_scale(Vec3::new(1.0, 0.05, 1.0)), Aura(i), NotShadowCaster, NotShadowReceiver, InMatch));
        }
    }
}
