//! Objets des modes de jeu : drapeaux et bases, colline, zone qui se
//! resserre, cibles d'entraînement (mêmes formes que le jeu web).

use crate::data::hex;
use crate::game::{FlagState, Game, P};
use crate::play::InMatch;
use crate::stage::{Billboard, Shared};
use bevy::asset::RenderAssetUsages;
use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub struct ObjectsPlugin;

impl Plugin for ObjectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (spawn_objects, sync_objects).chain().run_if(resource_exists::<Game>));
    }
}

const TEAMCOL: [u32; 2] = [0x3fa9ff, 0xff3d6a];

#[derive(Component)]
struct ObjectsSpawned;
#[derive(Component)]
struct FlagVis(usize, Handle<StandardMaterial>);
#[derive(Component)]
struct BaseRing(usize, Handle<StandardMaterial>);
#[derive(Component)]
struct HillVis(Vec<Handle<StandardMaterial>>);
#[derive(Component)]
struct HillRing;
#[derive(Component)]
struct ZoneVis(Handle<StandardMaterial>);
#[derive(Component)]
struct TargetVis(usize);
#[derive(Component)]
struct ExtraWeapon(usize);

fn unlit(mats: &mut Assets<StandardMaterial>, c: u32, a: f32, add: bool) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: hex(c).with_alpha(a),
        unlit: true,
        alpha_mode: if add { AlphaMode::Add } else if a < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque },
        cull_mode: None,
        double_sided: true,
        ..default()
    })
}

/// Texture de cible : anneaux blancs et rouges, centre jaune.
fn target_image() -> Image {
    let n = 128usize;
    let cols = [0xf4eae0u32, 0xff3d6a, 0xf4eae0, 0xff3d6a, 0xffc46b];
    let mut d = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let r = (((x as f32 + 0.5) / n as f32 - 0.5).powi(2) + ((y as f32 + 0.5) / n as f32 - 0.5).powi(2)).sqrt() * 2.0;
            let mut c = cols[0];
            for (i, col) in cols.iter().enumerate() {
                if r <= 1.0 - i as f32 * 0.19 {
                    c = *col;
                }
            }
            d.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, if r <= 1.0 { 255 } else { 0 }]);
        }
    }
    Image::new(Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 }, TextureDimension::D2, d, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

#[allow(clippy::too_many_arguments)]
fn spawn_objects(
    mut commands: Commands,
    game: Res<Game>,
    done: Query<(), With<ObjectsSpawned>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut shared: ResMut<Shared>,
    server: Res<AssetServer>,
) {
    if !done.is_empty() {
        return;
    }
    commands.spawn((ObjectsSpawned, InMatch));
    // armes propres à la version PC, posées au sol
    let base = crate::data::meta().map(&game.m.map).wspawns.len();
    for (i, w) in game.wsp.iter().enumerate().skip(base) {
        let h = server.load(bevy::gltf::GltfAssetLabel::Scene(0).from_asset(crate::assets::path(&format!("web/wm_{}.glb", w.w.id()))));
        let col = w.w.def().color;
        let glow = shared.sprite_mat(&mut mats, false, col, 0.45, true);
        let ring_m = unlit(&mut mats, col, 1.0, false);
        commands.spawn((Mesh3d(meshes.add(Torus::new(0.7, 0.8))), MeshMaterial3d(ring_m), Transform::from_translation(w.pos + Vec3::Y * 0.06).with_scale(Vec3::new(1.0, 0.4, 1.0)), NotShadowCaster, InMatch));
        commands
            .spawn((SceneRoot(h), Transform::from_translation(w.pos + Vec3::Y), ExtraWeapon(i), InMatch))
            .observe(fix_scene)
            .with_children(|c| {
                c.spawn((Mesh3d(shared.quad.clone()), MeshMaterial3d(glow), Transform::default(), Billboard { base: Vec2::splat(2.0), kind: 0, seed: 0.0 }, NotShadowCaster, NotShadowReceiver));
            });
    }
    let m = &game.m;
    if m.ctf {
        let pole = meshes.add(Cylinder::new(0.04, 2.4));
        let cloth = meshes.add(Rectangle::new(1.0, 0.62));
        let tip = meshes.add(Sphere::new(0.07));
        let pad = meshes.add(Cylinder::new(1.7, 0.12));
        let ring = meshes.add(Torus::new(1.44, 1.56));
        let m_pole = mats.add(StandardMaterial { base_color: hex(0xd8dce6), metallic: 0.5, perceptual_roughness: 0.3, ..default() });
        let m_pad = mats.add(StandardMaterial { base_color: hex(0x1b1d24), metallic: 0.5, perceptual_roughness: 0.4, ..default() });
        let m_tip = unlit(&mut mats, 0xffd34a, 1.0, false);
        for (i, fl) in m.flags.iter().enumerate() {
            let col = TEAMCOL[fl.team as usize];
            commands.spawn((Mesh3d(pad.clone()), MeshMaterial3d(m_pad.clone()), Transform::from_translation(fl.base + Vec3::Y * 0.06), InMatch));
            let rm = unlit(&mut mats, col, 1.0, false);
            commands.spawn((Mesh3d(ring.clone()), MeshMaterial3d(rm.clone()), Transform::from_translation(fl.base + Vec3::Y * 0.14).with_scale(Vec3::new(1.0, 0.4, 1.0)), NotShadowCaster, BaseRing(i, rm), InMatch));
            let cm = mats.add(StandardMaterial { base_color: hex(col), emissive: hex(col).to_linear() * 0.5, double_sided: true, cull_mode: None, perceptual_roughness: 0.8, ..default() });
            let glow = shared.sprite_mat(&mut mats, false, col, 0.55, true);
            commands
                .spawn((Transform::from_translation(fl.pos), Visibility::Visible, FlagVis(i, cm.clone()), InMatch))
                .with_children(|c| {
                    c.spawn((Mesh3d(pole.clone()), MeshMaterial3d(m_pole.clone()), Transform::from_xyz(0.0, 1.2, 0.0)));
                    c.spawn((Mesh3d(cloth.clone()), MeshMaterial3d(cm), Transform::from_xyz(0.52, 2.05, 0.0)));
                    c.spawn((Mesh3d(tip.clone()), MeshMaterial3d(m_tip.clone()), Transform::from_xyz(0.0, 2.45, 0.0), NotShadowCaster));
                    c.spawn((Mesh3d(shared.quad.clone()), MeshMaterial3d(glow), Transform::from_xyz(0.0, 1.6, 0.0), Billboard { base: Vec2::new(2.4, 3.2), kind: 0, seed: 0.0 }, NotShadowCaster, NotShadowReceiver));
                });
        }
    }
    if m.koth {
        let ring = unlit(&mut mats, 0xffc46b, 1.0, false);
        let wall = unlit(&mut mats, 0xffc46b, 0.12, true);
        let disc = unlit(&mut mats, 0xffc46b, 0.1, false);
        let mut wall_mesh = Mesh::from(Cylinder::new(4.0, 2.6));
        wall_mesh.translate_by(Vec3::Y * 1.3);
        commands
            .spawn((Transform::from_translation(game.hill_pos()), Visibility::Visible, HillVis(vec![ring.clone(), wall.clone(), disc.clone()]), InMatch))
            .with_children(|c| {
                c.spawn((Mesh3d(meshes.add(Torus::new(3.91, 4.09))), MeshMaterial3d(ring), Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(1.0, 0.5, 1.0)), NotShadowCaster, HillRing));
                c.spawn((Mesh3d(meshes.add(wall_mesh)), MeshMaterial3d(wall), NotShadowCaster, NotShadowReceiver));
                c.spawn((Mesh3d(meshes.add(Circle::new(4.0))), MeshMaterial3d(disc), Transform::from_xyz(0.0, 0.05, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), NotShadowCaster));
            });
    }
    if m.zone {
        let zm = unlit(&mut mats, 0xff4fd8, 0.18, true);
        let mut cyl = Mesh::from(Cylinder::new(1.0, 40.0));
        cyl.translate_by(Vec3::Y * 10.0);
        commands.spawn((Mesh3d(meshes.add(cyl)), MeshMaterial3d(zm.clone()), Transform::from_scale(Vec3::new(46.0, 1.0, 46.0)), NotShadowCaster, NotShadowReceiver, ZoneVis(zm), InMatch));
    }
    if m.training {
        let post = meshes.add(Cuboid::new(0.08, 1.2, 0.08));
        let m_post = mats.add(StandardMaterial { base_color: hex(0x2a2830), ..default() });
        let disc = meshes.add(Circle::new(0.6));
        let face = mats.add(StandardMaterial { base_color_texture: Some(images.add(target_image())), unlit: true, alpha_mode: AlphaMode::Mask(0.5), cull_mode: None, double_sided: true, ..default() });
        for (k, t) in m.train.targets.iter().enumerate() {
            commands
                .spawn((Transform::from_translation(t.base), Visibility::Visible, TargetVis(k), InMatch))
                .with_children(|c| {
                    c.spawn((Mesh3d(post.clone()), MeshMaterial3d(m_post.clone()), Transform::from_xyz(0.0, 0.6, 0.0)));
                    c.spawn((Mesh3d(disc.clone()), MeshMaterial3d(face.clone()), Transform::from_xyz(0.0, 1.5, 0.0)));
                });
        }
    }
}

#[allow(clippy::type_complexity)]
fn sync_objects(
    time: Res<Time>,
    game: Res<Game>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut flags: Query<(&FlagVis, &mut Transform, &mut Visibility), (Without<HillVis>, Without<TargetVis>, Without<ZoneVis>, Without<HillRing>)>,
    rings: Query<&BaseRing>,
    mut hill: Query<(&HillVis, &mut Transform), (Without<FlagVis>, Without<TargetVis>, Without<ZoneVis>, Without<HillRing>)>,
    mut hill_ring: Query<&mut Transform, (With<HillRing>, Without<FlagVis>, Without<HillVis>, Without<TargetVis>, Without<ZoneVis>)>,
    mut zone: Query<(&ZoneVis, &mut Transform), (Without<FlagVis>, Without<HillVis>, Without<TargetVis>, Without<HillRing>)>,
    mut targets: Query<(&TargetVis, &mut Transform, &mut Visibility), (Without<FlagVis>, Without<HillVis>, Without<ZoneVis>, Without<HillRing>)>,
    mut extra: Query<(&ExtraWeapon, &mut Transform, &mut Visibility), (Without<FlagVis>, Without<HillVis>, Without<ZoneVis>, Without<HillRing>, Without<TargetVis>)>,
) {
    for (ew, mut tf, mut vis) in &mut extra {
        let Some(w) = game.wsp.get(ew.0) else { continue };
        *vis = if w.active { Visibility::Inherited } else { Visibility::Hidden };
        let tt = time.elapsed_secs();
        tf.rotation = Quat::from_rotation_y(tt * 1.2);
        tf.translation.y = w.pos.y + 1.0 + (tt * 2.0 + w.pos.x).sin() * 0.12;
    }
    let t = time.elapsed_secs();
    let me = game.f[P].team;
    let tcol = |team: i32| if team == me { TEAMCOL[0] } else { TEAMCOL[1] };
    for (fv, mut tf, mut vis) in &mut flags {
        let Some(fl) = game.m.flags.get(fv.0) else { continue };
        match fl.state {
            FlagState::Carried(c) => {
                let f = &game.f[c];
                *vis = if c == P { Visibility::Hidden } else { Visibility::Inherited };
                tf.translation = f.pos - f.forward() * 0.35 + Vec3::Y * 0.4;
                tf.rotation = Quat::from_rotation_y(f.yaw + std::f32::consts::FRAC_PI_2);
            }
            _ => {
                *vis = Visibility::Inherited;
                tf.translation = fl.pos;
                tf.rotation = Quat::from_rotation_y(t * 0.6);
            }
        }
        if let Some(m) = mats.get_mut(&fv.1) {
            let c = hex(tcol(fl.team));
            m.base_color = c;
            m.emissive = c.to_linear() * 0.5;
        }
    }
    for r in &rings {
        if let (Some(fl), Some(m)) = (game.m.flags.get(r.0), mats.get_mut(&r.1)) {
            m.base_color = hex(tcol(fl.team));
        }
    }
    if let Ok((hv, mut tf)) = hill.single_mut() {
        tf.translation = game.hill_pos();
        let h = &game.m.hill;
        let col = if h.contested { if ((t * 4.0) as i32) % 2 == 1 { 0xffffff } else { 0xff8a3a } } else if h.owner.is_none() { 0xffc46b } else if h.owner == Some(P) { 0x5dff9a } else { 0xff3d6a };
        for (i, hm) in hv.0.iter().enumerate() {
            if let Some(m) = mats.get_mut(hm) {
                m.base_color = hex(col).with_alpha([1.0, 0.12, 0.1][i]);
            }
        }
        if let Ok(mut rt) = hill_ring.single_mut() {
            rt.rotation = Quat::from_rotation_y(t * 0.8);
        }
    }
    if let Ok((zv, mut tf)) = zone.single_mut() {
        let r = game.m.zone_r;
        tf.scale = Vec3::new(r, 1.0, r);
        if let Some(m) = mats.get_mut(&zv.0) {
            m.base_color.set_alpha(0.14 + (t * 3.0).sin() * 0.04);
        }
    }
    let pp = game.f[P].pos;
    for (tv, mut tf, mut vis) in &mut targets {
        let Some(tg) = game.m.train.targets.get(tv.0) else { continue };
        *vis = if tg.alive { Visibility::Inherited } else { Visibility::Hidden };
        tf.translation = Vec3::new(tg.c.x, 0.0, tg.c.z);
        tf.rotation = Quat::from_rotation_y((pp.x - tg.c.x).atan2(pp.z - tg.c.z));
    }
}

/// Corrige les matériaux d'un modèle glTF exporté du jeu web (couleurs en gamma).
fn fix_scene(
    trigger: Trigger<bevy::scene::SceneInstanceReady>,
    children: Query<&Children>,
    matq: Query<(&MeshMaterial3d<StandardMaterial>, Option<&bevy::gltf::GltfMaterialName>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut fixed: ResMut<crate::stage::FixedMats>,
) {
    for e in children.iter_descendants(trigger.target()) {
        if let Ok((mm, tag)) = matq.get(e) {
            if fixed.0.insert(mm.0.id()) {
                if let Some(m) = mats.get_mut(&mm.0) {
                    crate::stage::fix_material(m, tag.map(|t| t.0.as_str()).unwrap_or(""));
                }
            }
        }
    }
}
