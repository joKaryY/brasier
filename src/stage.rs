//! Décor : chargement d'une carte exportée du jeu web, ciel, lumières, brume,
//! halos, braises, et animation des éléments (plaques, soins, armes au sol…).

use crate::assets;
use crate::data::{self, hex, hexa, meta, MapMeta, HALF};
use bevy::asset::RenderAssetUsages;
use bevy::gltf::{GltfAssetLabel, GltfMaterialName};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::pbr::{DistanceFog, FogFalloff, NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::RenderLayers;
use bevy::scene::SceneInstanceReady;
use std::collections::{HashMap, HashSet};

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<LoadMap>()
            .init_resource::<Stage>()
            .init_resource::<FixedMats>()
            .add_systems(Startup, setup_shared)
            .add_systems(Update, (load_map, animate_stage, billboards, ambient_particles, gen_mipmaps));
    }
}

#[derive(Event)]
pub struct LoadMap(pub String);

#[derive(Component)]
pub struct StageEntity;

#[derive(Component)]
pub struct Billboard {
    pub base: Vec2,
    pub kind: u8, // 0 halo, 1 flamme, 2 lampe
    pub seed: f32,
}

#[derive(Component)]
struct Particle(usize);

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct Sun;

#[derive(Default)]
pub struct Nodes {
    pub brk: HashMap<usize, Entity>,
    pub pads: Vec<Entity>,
    pub packs: Vec<Entity>,
    pub wsp: Vec<Entity>,
    pub banners: Vec<Entity>,
    pub ships: Vec<Entity>,
    pub mists: Vec<(Handle<StandardMaterial>, f32)>,
}

#[derive(Resource, Default)]
pub struct Stage {
    pub id: String,
    pub ready: bool,
    pub nodes: Nodes,
    pub lava: Vec<Handle<StandardMaterial>>,
    ships_orbit: Vec<(f32, f32, f32, f32)>,
    pending_sprites: Vec<data::SpriteMeta>,
    t: f32,
}

#[derive(Resource)]
pub struct Shared {
    pub quad: Handle<Mesh>,
    pub glow: Handle<Image>,
    pub flash: Handle<Image>,
    sprite_mats: HashMap<(u8, u32, u32, bool), Handle<StandardMaterial>>,
}

impl Shared {
    pub fn sprite_mat(&mut self, mats: &mut Assets<StandardMaterial>, flash: bool, color: u32, opacity: f32, add: bool) -> Handle<StandardMaterial> {
        let key = (flash as u8, color, (opacity * 1000.0) as u32, add);
        let tex = if flash { self.flash.clone() } else { self.glow.clone() };
        self.sprite_mats
            .entry(key)
            .or_insert_with(|| {
                mats.add(StandardMaterial {
                    base_color: hexa(color, opacity),
                    base_color_texture: Some(tex),
                    unlit: true,
                    alpha_mode: if add { AlphaMode::Add } else { AlphaMode::Blend },
                    cull_mode: None,
                    double_sided: true,
                    ..default()
                })
            })
            .clone()
    }
}

/// Matériaux déjà corrigés (partagés entre plusieurs objets d'un même fichier).
#[derive(Resource, Default)]
pub struct FixedMats(pub HashSet<AssetId<StandardMaterial>>);

fn setup_shared(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, server: Res<AssetServer>) {
    commands.insert_resource(Shared {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        glow: server.load(assets::path("tex/glowTex.png")),
        flash: server.load(assets::path("tex/flashTex.png")),
        sprite_mats: HashMap::new(),
    });
}

/// Corrige un matériau venu du glTF exporté par Three.js :
/// le rendu web travaille en gamma, on réinterprète donc les couleurs.
/// Renvoie vrai si l'objet ne doit pas projeter d'ombre (transparent, lumineux).
pub fn fix_material(mat: &mut StandardMaterial, tags: &str) -> bool {
    let l = mat.base_color.to_linear();
    mat.base_color = Color::srgba(l.red, l.green, l.blue, l.alpha);
    let e = mat.emissive;
    mat.emissive = Color::srgb(e.red, e.green, e.blue).to_linear();
    let mut no_shadow = mat.unlit;
    // Le web mélange les transparences en gamma, Bevy en linéaire : une couche
    // claire sur fond sombre (brume, halo additif) ressortirait beaucoup trop.
    let lum = l.red * 0.3 + l.green * 0.59 + l.blue * 0.11;
    if tags.contains("add") {
        mat.alpha_mode = AlphaMode::Add;
        mat.base_color.set_alpha(l.alpha.powf(1.8));
        no_shadow = true;
    } else if tags.contains("alpha") || l.alpha < 0.999 {
        mat.alpha_mode = AlphaMode::Blend;
        let a = if lum > 0.35 { l.alpha.powf(1.8) } else if lum < 0.08 { 1.0 - (1.0 - l.alpha).powf(1.8) } else { l.alpha };
        mat.base_color.set_alpha(a);
        no_shadow = true;
    }
    if tags.contains("nofog") {
        mat.fog_enabled = false;
    }
    no_shadow
}

/// Ciel : sphère colorée par sommet selon la hauteur (même dégradé que le shader web).
fn sky_mesh(th: &data::Theme) -> Mesh {
    use bevy::render::mesh::VertexAttributeValues;
    let mut mesh = Sphere::new(400.0).mesh().uv(64, 128);
    let top = hex(th.sky[0]).to_srgba();
    let mid = hex(th.sky[1]).to_srgba();
    let hor = hex(th.sky[2]).to_srgba();
    let mix = |a: Srgba, b: Srgba, t: f32| Srgba::rgb(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t);
    let ss = |e0: f32, e1: f32, x: f32| {
        let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let colors: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(p)) => p
            .iter()
            .map(|v| {
                let hh = v[1] / 400.0;
                let mut c = mix(hor, mid, ss(-0.02, 0.22, hh));
                c = mix(c, top, ss(0.22, 0.85, hh));
                if hh < -0.02 {
                    c = mix(hor, Srgba::rgb(mid.red * 0.6, mid.green * 0.6, mid.blue * 0.6), ss(-0.02, -0.3, hh));
                }
                LinearRgba::from(c).to_f32_array()
            })
            .collect(),
        _ => vec![],
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

/// Étoiles (La Station) : petits points fixes très loin.
fn spawn_stars(commands: &mut Commands, shared: &mut Shared, mats: &mut Assets<StandardMaterial>, k: f32) {
    let mat = mats.add(StandardMaterial { base_color: Color::WHITE, base_color_texture: Some(shared.glow.clone()), unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Add, ..default() });
    let mut rng = fastrand::Rng::with_seed(5);
    for _ in 0..(700.0 * k) as usize {
        let y = rng.f32() * 1.1 - 0.1;
        let a = rng.f32() * std::f32::consts::TAU;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let dir = Vec3::new(a.cos() * r, y, a.sin() * r);
        let s = 0.8 + rng.f32() * 1.6;
        commands.spawn((
            Mesh3d(shared.quad.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(dir * 380.0).looking_at(Vec3::ZERO, Vec3::Y).with_scale(Vec3::splat(s)),
            NotShadowCaster,
            NotShadowReceiver,
            StageEntity,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn load_map(
    mut commands: Commands,
    mut ev: EventReader<LoadMap>,
    mut stage: ResMut<Stage>,
    old: Query<Entity, With<StageEntity>>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut shared: ResMut<Shared>,
    mut fixed: ResMut<FixedMats>,
    mut cams: Query<&mut DistanceFog, With<MainCamera>>,
) {
    let Some(LoadMap(id)) = ev.read().last() else { return };
    if stage.id == *id {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    let m: &MapMeta = meta().map(id);
    *stage = Stage { id: id.clone(), ..default() };
    let th = &m.theme;

    // Carte
    let scene = server.load(GltfAssetLabel::Scene(0).from_asset(assets::path(&format!("web/map_{id}.glb"))));
    commands.spawn((SceneRoot(scene), StageEntity)).observe(on_map_ready);

    // Ciel
    commands.spawn((
        Mesh3d(meshes.add(sky_mesh(th))),
        MeshMaterial3d(mats.add(StandardMaterial {
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            ..default()
        })),
        NotShadowCaster,
        NotShadowReceiver,
        StageEntity,
    ));

    if th.stars > 0.0 {
        spawn_stars(&mut commands, &mut shared, &mut mats, th.stars);
    }

    // Lumières : soleil + lumière d'ambiance (hémisphère du jeu web)
    let sp = Vec3::from(th.sun_pos);
    commands.spawn((
        DirectionalLight {
            color: hex(th.sun.0),
            illuminance: std::f32::consts::PI * th.sun.1.powf(2.2) * *SUN_GAIN,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_translation(sp).looking_at(Vec3::ZERO, Vec3::Y),
        bevy::pbr::CascadeShadowConfigBuilder { num_cascades: 2, maximum_distance: 90.0, first_cascade_far_bound: 24.0, ..default() }.build(),
        Sun,
        StageEntity,
    ));
    let sky = hex(th.hemi.0).to_srgba();
    let gnd = hex(th.hemi.1).to_srgba();
    let k = 0.62;
    commands.insert_resource(AmbientLight {
        color: Color::srgb(sky.red * k + gnd.red * (1.0 - k), sky.green * k + gnd.green * (1.0 - k), sky.blue * k + gnd.blue * (1.0 - k)),
        brightness: std::f32::consts::PI * th.hemi.2.powf(2.2) * *AMBIENT_GAIN,
        ..default()
    });
    for mut fog in &mut cams {
        fog.color = hex(th.fog.0);
        // le jeu web mélange la brume en gamma : en linéaire elle paraît plus épaisse
        fog.falloff = FogFalloff::Linear { start: th.fog.1 * *FOG_START, end: th.fog.2 * *FOG_END };
    }
    commands.insert_resource(ClearColor(hex(th.fog.0)));

    // Halos, flammes, lampes (ceux qui suivent un objet animé attendent la carte)
    for s in &m.sprites {
        if s.parent.is_some() {
            stage.pending_sprites.push(s.clone());
            continue;
        }
        spawn_sprite(&mut commands, &mut shared, &mut mats, s, None);
    }

    // Particules d'ambiance (braises, neige, poussière d'étoiles)
    if let Some(a) = &m.ambient {
        let mat = shared.sprite_mat(&mut mats, false, a.color, 0.85, a.add);
        let size = a.size * 0.82;
        let mut rng = fastrand::Rng::with_seed(3);
        for i in 0..a.count {
            let p = Vec3::new(rng.f32() * 72.0 - 36.0, rng.f32() * 22.0, rng.f32() * 72.0 - 36.0);
            commands.spawn((
                Mesh3d(shared.quad.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(p).with_scale(Vec3::splat(size)),
                NotShadowCaster,
                NotShadowReceiver,
                Billboard { base: Vec2::splat(size), kind: 0, seed: 0.0 },
                Particle(i),
                StageEntity,
            ));
        }
    }
}

fn tune(name: &str, default: f32) -> f32 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}
pub static SUN_GAIN: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| tune("BR_SUN", 1.2));
pub static AMBIENT_GAIN: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| tune("BR_AMB", 1.3));
static FOG_START: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| tune("BR_FOGS", 1.3));
static FOG_END: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| tune("BR_FOGE", 1.6));

fn spawn_sprite(commands: &mut Commands, shared: &mut Shared, mats: &mut Assets<StandardMaterial>, s: &data::SpriteMeta, parent: Option<Entity>) {
    let mat = shared.sprite_mat(mats, s.tex == "flash", s.c, s.o, s.add);
    let kind = match s.kind.as_str() {
        "flame" => 1,
        "lamp" => 2,
        _ => 0,
    };
    let mut e = commands.spawn((
        Mesh3d(shared.quad.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(Vec3::from(s.p)).with_scale(Vec3::new(s.s[0], s.s[1], 1.0)),
        NotShadowCaster,
        NotShadowReceiver,
        Billboard { base: Vec2::new(s.s[0], s.s[1]), kind, seed: s.p[0] * 1.7 + s.p[2] },
    ));
    match parent {
        Some(p) => {
            e.insert(ChildOf(p));
        }
        None => {
            e.insert(StageEntity);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn on_map_ready(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<&Name>,
    matq: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut stage: ResMut<Stage>,
    mut shared: ResMut<Shared>,
    mut fixed: ResMut<FixedMats>,
) {
    let root = trigger.target();
    let mut named: HashMap<String, Entity> = HashMap::new();
    for e in children.iter_descendants(root) {
        if let Ok(n) = names.get(e) {
            named.insert(n.as_str().to_string(), e);
        }
        if let Ok((mm, tag)) = matq.get(e) {
            let tags = tag.map(|t| t.0.as_str()).unwrap_or("");
            let id = mm.0.id();
            let first = fixed.0.insert(id);
            let mut no_shadow = false;
            if let Some(mat) = mats.get_mut(&mm.0) {
                if first {
                    fix_material(mat, tags);
                }
                no_shadow = mat.unlit || !matches!(mat.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_));
            }
            if tags.contains("lava") && first {
                stage.lava.push(mm.0.clone());
            }
            if no_shadow {
                commands.entity(e).insert((NotShadowCaster, NotShadowReceiver));
            }
        }
    }
    let mut nodes = Nodes::default();
    let mut rng = fastrand::Rng::with_seed(11);
    for (name, &e) in &named {
        let num = |p: &str| name.strip_prefix(p).and_then(|s| s.parse::<usize>().ok());
        if let Some(i) = num("brk_") {
            nodes.brk.insert(i, e);
        } else if let Some(i) = num("pad_") {
            put(&mut nodes.pads, i, e);
        } else if let Some(i) = num("pack_") {
            put(&mut nodes.packs, i, e);
        } else if let Some(i) = num("wsp_") {
            put(&mut nodes.wsp, i, e);
        } else if let Some(i) = num("banner_") {
            put(&mut nodes.banners, i, e);
        } else if let Some(i) = num("ship_") {
            put(&mut nodes.ships, i, e);
            stage.ships_orbit.push((rng.f32() * 6.28, 110.0 + rng.f32() * 60.0, 35.0 + rng.f32() * 40.0, if i % 2 == 1 { 1.0 } else { -1.0 } * (0.03 + rng.f32() * 0.03)));
        } else if num("beam_").is_some() {
            commands.entity(e).insert(Visibility::Hidden);
        } else if num("mist_").is_some() && std::env::var_os("BR_NOMIST").is_some() {
            commands.entity(e).insert(Visibility::Hidden);
        } else if num("mist_").is_some() {
            // la brume a son propre matériau : on le duplique pour la faire défiler
            for d in children.iter_descendants(e) {
                if let Ok((mm, _)) = matq.get(d) {
                    if let Some(m) = mats.get(&mm.0).cloned() {
                        let h = mats.add(m);
                        commands.entity(d).insert(MeshMaterial3d(h.clone()));
                        let sp = (0.006 + rng.f32() * 0.008) * if nodes.mists.len() % 2 == 1 { 1.0 } else { -1.0 };
                        nodes.mists.push((h, sp));
                    }
                }
            }
        }
    }
    let pending = std::mem::take(&mut stage.pending_sprites);
    for s in &pending {
        if let Some(&p) = s.parent.as_ref().and_then(|n| named.get(n)) {
            spawn_sprite(&mut commands, &mut shared, &mut mats, s, Some(p));
        }
    }
    stage.nodes = nodes;
    stage.ready = true;
}

fn put(v: &mut Vec<Entity>, i: usize, e: Entity) {
    if v.len() <= i {
        v.resize(i + 1, Entity::PLACEHOLDER);
    }
    v[i] = e;
}

/// Animations du décor, comme updateAmbient() du jeu web.
fn animate_stage(
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut tf: Query<&mut Transform, Without<Billboard>>,
) {
    let dt = time.delta_secs();
    stage.t += dt;
    let t = stage.t;
    for h in &stage.lava {
        if let Some(m) = mats.get_mut(h) {
            m.uv_transform = Affine2::from_translation(Vec2::new(t * 0.025, t * 0.012)) * Affine2::from_scale(Vec2::splat(1.0));
        }
    }
    for (h, sp) in &stage.nodes.mists {
        if let Some(m) = mats.get_mut(h) {
            m.uv_transform = Affine2::from_scale(Vec2::splat(3.0)) * Affine2::from_translation(Vec2::new(t * sp, t * sp * 0.6));
        }
    }
    for (i, &e) in stage.nodes.banners.iter().enumerate() {
        if let Ok(mut x) = tf.get_mut(e) {
            let (y, _, _) = x.rotation.to_euler(EulerRot::YXZ);
            x.rotation = Quat::from_euler(EulerRot::YXZ, y, (t * 1.3 + i as f32).sin() * 0.06, (t * 0.9 + i as f32 * 2.0).sin() * 0.03);
        }
    }
    let orbits = stage.ships_orbit.clone();
    for (i, &e) in stage.nodes.ships.iter().enumerate() {
        let Some(&(a0, r, h, sp)) = orbits.get(i) else { continue };
        if let Ok(mut x) = tf.get_mut(e) {
            let a = a0 + t * sp;
            x.translation = Vec3::new(a.cos() * r, h + (a * 2.0).sin() * 4.0, a.sin() * r);
            x.rotation = Quat::from_rotation_y(-a + if sp > 0.0 { 0.0 } else { std::f32::consts::PI });
        }
    }
}

/// Les sprites (halos, flammes, particules) font toujours face à la caméra.
fn billboards(
    time: Res<Time>,
    cam: Query<&GlobalTransform, With<MainCamera>>,
    parents: Query<&GlobalTransform, Without<Billboard>>,
    mut q: Query<(&mut Transform, &Billboard, Option<&ChildOf>)>,
) {
    let Ok(c) = cam.single() else { return };
    let cr = c.compute_transform().rotation;
    let t = time.elapsed_secs();
    for (mut tf, b, parent) in &mut q {
        let mut rot = cr;
        if let Some(p) = parent {
            if let Ok(pg) = parents.get(p.parent()) {
                rot = pg.compute_transform().rotation.inverse() * cr;
            }
        }
        tf.rotation = rot;
        let k = match b.kind {
            1 => 1.0 + (t * 17.0 + b.seed * 3.0).sin() * 0.08 + (t * 29.0 + b.seed).sin() * 0.06,
            2 => 0.9 + (t * 7.0 + b.seed * 1.7).sin() * 0.06 + (t * 23.0 + b.seed).sin() * 0.04,
            _ => 1.0,
        };
        let ky = if b.kind == 1 { k * (1.0 + (t * 11.0 + b.seed).sin() * 0.05) } else { k };
        tf.scale = Vec3::new(b.base.x * k, b.base.y * ky, 1.0);
    }
}

fn ambient_particles(time: Res<Time>, stage: Res<Stage>, mut q: Query<(&mut Transform, &Particle)>) {
    let Some(a) = meta().map(&stage.id).ambient.as_ref() else { return };
    let dt = time.delta_secs().min(0.05);
    let t = stage.t;
    for (mut tf, p) in &mut q {
        let i = p.0;
        let mut y = tf.translation.y + a.vy * dt * (0.6 + (i % 5) as f32 * 0.15);
        tf.translation.x += (t * 0.7 + i as f32).sin() * dt * 0.5;
        if y > 22.0 {
            y = 0.0;
        } else if y < 0.0 {
            y = 22.0;
        }
        tf.translation.y = y;
    }
}

/// Bevy ne génère pas les mipmaps des textures glTF : sans elles, le sol
/// scintille au loin. On les calcule une fois, au chargement.
fn gen_mipmaps(mut ev: EventReader<AssetEvent<Image>>, mut images: ResMut<Assets<Image>>) {
    let ids: Vec<_> = ev.read().filter_map(|e| if let AssetEvent::LoadedWithDependencies { id } = e { Some(*id) } else { None }).collect();
    for id in ids {
        let Some(img) = images.get(id) else { continue };
        let d = img.texture_descriptor.clone();
        let fmt = d.format;
        if d.mip_level_count != 1 || d.size.depth_or_array_layers != 1 || !matches!(fmt, TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm) {
            continue;
        }
        let (mut w, mut h) = (d.size.width as usize, d.size.height as usize);
        if w < 4 || h < 4 || !w.is_power_of_two() || !h.is_power_of_two() {
            continue;
        }
        let Some(base) = img.data.clone() else { continue };
        let mut all = base.clone();
        let mut prev = base;
        let mut levels = 1;
        while w > 1 && h > 1 {
            let (nw, nh) = (w / 2, h / 2);
            let mut next = vec![0u8; nw * nh * 4];
            for y in 0..nh {
                for x in 0..nw {
                    for c in 0..4 {
                        let s = |xx: usize, yy: usize| prev[(yy * w + xx) * 4 + c] as u32;
                        next[(y * nw + x) * 4 + c] = ((s(2 * x, 2 * y) + s(2 * x + 1, 2 * y) + s(2 * x, 2 * y + 1) + s(2 * x + 1, 2 * y + 1) + 2) / 4) as u8;
                    }
                }
            }
            all.extend_from_slice(&next);
            prev = next;
            w = nw;
            h = nh;
            levels += 1;
        }
        let Some(img) = images.get_mut(id) else { continue };
        img.data = Some(all);
        img.texture_descriptor.mip_level_count = levels;
        let mut desc = match &img.sampler {
            ImageSampler::Descriptor(d) => d.clone(),
            ImageSampler::Default => ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..default() },
        };
        desc.mag_filter = ImageFilterMode::Linear;
        desc.min_filter = ImageFilterMode::Linear;
        desc.mipmap_filter = ImageFilterMode::Linear;
        desc.anisotropy_clamp = 8;
        img.sampler = ImageSampler::Descriptor(desc);
    }
}

/// Tous les descendants d'une scène passent sur un calque de rendu (vue subjective).
pub fn set_layers(commands: &mut Commands, children: &Query<&Children>, root: Entity, layer: RenderLayers) {
    commands.entity(root).insert(layer.clone());
    for e in children.iter_descendants(root) {
        commands.entity(e).insert(layer.clone());
    }
}

