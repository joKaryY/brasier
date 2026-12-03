//! Partie en cours : commandes, caméra, modèles des combattants animés,
//! arme en main (vue subjective) et objets de la carte liés à la simulation.

use crate::assets;
use crate::data::{self, hex, meta, rules};
use crate::game::{Ch, Game, Input, MatchCfg, P, W};
use crate::stage::{fix_material, FixedMats, LoadMap, MainCamera, Stage};
use bevy::gltf::{GltfAssetLabel, GltfMaterialName};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::camera::ClearColorConfig;
use bevy::render::view::RenderLayers;
use bevy::scene::SceneInstanceReady;
use bevy::window::{CursorGrabMode, PrimaryWindow};
use std::collections::HashMap;

#[derive(States, Debug, Clone, Copy, Default, Eq, PartialEq, Hash)]
pub enum Screen {
    #[default]
    Menu,
    Playing,
    Over,
}

#[derive(Resource, Default)]
pub struct Paused(pub bool);

#[derive(Resource, Clone)]
pub struct Settings {
    pub ch: Ch,
    pub mode: String,
    pub map: String,
    pub diff: String,
    pub sens: f32,
    pub fov: f32,
    pub nick: String,
    pub vol: f32,
    pub music: f32,
    pub sfx: f32,
    pub quality: String,
    pub binds: std::collections::HashMap<crate::settings::Act, KeyCode>,
    pub abil: Option<Ch>,
    pub ult: Option<Ch>,
    pub train_inf: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            ch: Ch::Pyro,
            mode: "duel".into(),
            map: "cratere".into(),
            diff: "normal".into(),
            sens: 1.0,
            fov: 78.0,
            nick: String::new(),
            vol: 0.8,
            music: 0.45,
            sfx: 0.9,
            quality: "medium".into(),
            binds: crate::settings::default_binds(),
            abil: None,
            ult: None,
            train_inf: false,
        }
    }
}

/// Tout ce qui appartient à la partie en cours (supprimé en la quittant).
#[derive(Component)]
pub struct InMatch;

#[derive(Component)]
pub struct ViewCamera;

#[derive(Component)]
pub struct VmGroup;

type NodeMap = HashMap<String, (Entity, Transform)>;

#[derive(Component)]
pub struct FModel {
    pub idx: usize,
    nodes: NodeMap,
    mat: Option<Handle<StandardMaterial>>,
    acc: Option<Handle<StandardMaterial>>,
    walk: f32,
    ready: bool,
}

#[derive(Component)]
pub struct VmGun {
    w: W,
    nodes: NodeMap,
    lh: [f32; 6],
    ready: bool,
}

#[derive(Resource, Default)]
pub struct VmMats {
    band: Vec<Handle<StandardMaterial>>,
    sleeve: Vec<Handle<StandardMaterial>>,
    ch: Option<Ch>,
}

pub struct PlayPlugin;

impl Plugin for PlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>()
            .init_resource::<Paused>()
            .insert_resource(Settings::load())
            .init_resource::<Input>()
            .init_resource::<VmMats>()
            .add_systems(PostStartup, spawn_view_camera)
            .add_systems(OnExit(Screen::Playing), release_cursor)
            .add_systems(
                Update,
                (
                    (read_input, tick_game).chain().run_if(in_state(Screen::Playing)),
                    camera,
                    (animate_models, animate_viewmodel, sync_map_items).run_if(resource_exists::<Game>),
                    grab_cursor,
                ),
            );
    }
}

/// Lance une partie : simulation, carte, modèles et armes en main.
pub fn start_match(commands: &mut Commands, server: &AssetServer, set: &Settings, load: &mut EventWriter<LoadMap>, old: &Query<Entity, With<InMatch>>, vm_group: Entity, prof: &crate::progress::Profile) {
    for e in old {
        commands.entity(e).despawn();
    }
    let map = if set.map == "random" { data::MAP_IDS[fastrand::usize(0..data::MAP_IDS.len())].to_string() } else { set.map.clone() };
    let cfg = MatchCfg { mode: set.mode.clone(), map, ch: set.ch, diff: set.diff.clone(), nick: set.nick.clone(), abil: set.abil, ult: set.ult, train_inf: set.train_inf, online: None };
    start_match_cfg(commands, server, cfg, load, old, vm_group, prof);
}

/// Lance une partie à partir d'une configuration complète (aussi en ligne).
pub fn start_match_cfg(commands: &mut Commands, server: &AssetServer, cfg: MatchCfg, load: &mut EventWriter<LoadMap>, old: &Query<Entity, With<InMatch>>, vm_group: Entity, prof: &crate::progress::Profile) {
    for e in old {
        commands.entity(e).despawn();
    }
    let map = cfg.map.clone();
    let mut g = Game::new(&cfg);
    g.skin = prof.skin.clone();
    g.trail = prof.trail.clone();
    load.write(LoadMap(map));
    for (i, f) in g.f.iter().enumerate() {
        if i == P {
            continue;
        }
        let h = server.load(GltfAssetLabel::Scene(0).from_asset(assets::path(&format!("web/char_{}.glb", f.ch.id()))));
        commands
            .spawn((SceneRoot(h), Transform::from_translation(f.pos), FModel { idx: i, nodes: HashMap::new(), mat: None, acc: None, walk: 0.0, ready: false }, InMatch))
            .observe(on_model_ready);
    }
    for w in W::ALL {
        let h = server.load(GltfAssetLabel::Scene(0).from_asset(assets::path(&format!("web/vm_{}.glb", w.id()))));
        let e = commands
            .spawn((SceneRoot(h), Transform::default(), Visibility::Hidden, RenderLayers::layer(1), VmGun { w, nodes: HashMap::new(), lh: [0.0; 6], ready: false }, InMatch))
            .observe(on_vm_ready)
            .id();
        commands.entity(vm_group).add_child(e);
    }
    commands.insert_resource(g);
}

fn spawn_view_camera(mut commands: Commands, cam: Query<Entity, With<MainCamera>>) {
    let Ok(main) = cam.single() else { return };
    let vc = commands
        .spawn((
            Camera3d::default(),
            Camera { order: 1, hdr: true, clear_color: ClearColorConfig::None, ..default() },
            Projection::from(PerspectiveProjection { fov: 62f32.to_radians(), near: 0.01, far: 10.0, ..default() }),
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            bevy::render::camera::Exposure { ev100: -0.263 },
            Msaa::Sample4,
            RenderLayers::layer(1),
            ViewCamera,
        ))
        .id();
    commands.entity(main).add_child(vc);
    // caméra dédiée à l'interface, dessinée en dernier et sans HDR
    commands.spawn((
        Camera2d,
        Camera { order: 2, clear_color: ClearColorConfig::None, ..default() },
        RenderLayers::layer(31),
        bevy::ui::IsDefaultUiCamera,
    ));
    let g = commands.spawn((Transform::from_scale(Vec3::splat(0.85)), Visibility::Visible, RenderLayers::layer(1), VmGroup)).id();
    commands.entity(vc).add_child(g);
    // lumières de la vue subjective (comme la petite scène dédiée du jeu web)
    for (pos, col, lux) in [(Vec3::new(1.5, 2.2, 1.2), 0xffc49a, 1.15), (Vec3::new(-1.6, 0.8, -1.2), 0x6fdcff, 0.7)] {
        commands.spawn((
            DirectionalLight { color: hex(col), illuminance: std::f32::consts::PI * f32::powf(lux, 2.2) * 0.55, ..default() },
            Transform::from_translation(pos).looking_at(Vec3::ZERO, Vec3::Y),
            RenderLayers::layer(1),
        ));
    }
}

pub fn vm_group_entity(q: &Query<Entity, With<VmGroup>>) -> Option<Entity> {
    q.single().ok()
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct VmGroupQ<'w, 's>(pub Query<'w, 's, Entity, With<VmGroup>>);

// ---------------------------------------------------------------- chargement des modèles

fn collect(root: Entity, children: &Query<&Children>, names: &Query<(&Name, &Transform)>) -> NodeMap {
    let mut m = HashMap::new();
    for e in children.iter_descendants(root) {
        if let Ok((n, t)) = names.get(e) {
            m.insert(n.as_str().to_string(), (e, *t));
        }
    }
    m
}

#[allow(clippy::too_many_arguments)]
fn on_model_ready(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<(&Name, &Transform)>,
    matq: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut fixed: ResMut<FixedMats>,
    mut models: Query<&mut FModel>,
    game: Option<Res<Game>>,
) {
    let root = trigger.target();
    let Ok(mut fm) = models.get_mut(root) else { return };
    let mut mat_h: Option<Handle<StandardMaterial>> = None;
    let mut acc_h: Option<Handle<StandardMaterial>> = None;
    for e in children.iter_descendants(root) {
        let Ok((mm, tag)) = matq.get(e) else { continue };
        let tags = tag.map(|t| t.0.clone()).unwrap_or_default();
        if fixed.0.insert(mm.0.id()) {
            if let Some(m) = mats.get_mut(&mm.0) {
                fix_material(m, &tags);
            }
        }
        // matériaux propres à chaque combattant (clignotement, couleur d'accent)
        let slot = match tags.as_str() {
            "mat" => Some(&mut mat_h),
            "acc" => Some(&mut acc_h),
            _ => None,
        };
        if let Some(slot) = slot {
            if slot.is_none() {
                if let Some(m) = mats.get(&mm.0).cloned() {
                    let h = mats.add(m);
                    fixed.0.insert(h.id());
                    *slot = Some(h);
                }
            }
            if let Some(h) = slot.clone() {
                commands.entity(e).insert(MeshMaterial3d(h));
            }
        }
        if tags.contains("bubble") || tags.contains("add") {
            commands.entity(e).insert(NotShadowCaster);
        }
    }
    fm.nodes = collect(root, &children, &names);
    fm.mat = mat_h;
    fm.acc = acc_h;
    let ch = game.as_ref().map(|g| g.f[fm.idx].ch.id()).unwrap_or("pyro");
    for n in &meta().char_meta(ch).hidden {
        if let Some((e, _)) = fm.nodes.get(n) {
            commands.entity(*e).insert(Visibility::Hidden);
        }
    }
    fm.ready = true;
}

#[allow(clippy::too_many_arguments)]
fn on_vm_ready(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<(&Name, &Transform)>,
    matq: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut fixed: ResMut<FixedMats>,
    mut guns: Query<&mut VmGun>,
    mut vmm: ResMut<VmMats>,
) {
    let root = trigger.target();
    let Ok(mut vg) = guns.get_mut(root) else { return };
    for e in children.iter_descendants(root) {
        commands.entity(e).insert((RenderLayers::layer(1), NotShadowCaster));
        let Ok((mm, tag)) = matq.get(e) else { continue };
        let tags = tag.map(|t| t.0.clone()).unwrap_or_default();
        if fixed.0.insert(mm.0.id()) {
            if let Some(m) = mats.get_mut(&mm.0) {
                fix_material(m, &tags);
                // pas de carte d'environnement : on évite le métal tout noir
                m.metallic *= 0.4;
                m.perceptual_roughness = m.perceptual_roughness.max(0.3);
            }
            match tags.as_str() {
                "band" => vmm.band.push(mm.0.clone()),
                "sleeve" => vmm.sleeve.push(mm.0.clone()),
                _ => {}
            }
        }
    }
    vg.nodes = collect(root, &children, &names);
    for n in &meta().vm(vg.w.id()).hidden {
        if let Some((e, _)) = vg.nodes.get(n) {
            commands.entity(*e).insert(Visibility::Hidden);
        }
    }
    if let Some((_, t)) = vg.nodes.get("lh") {
        let (x, y, z) = t.rotation.to_euler(EulerRot::XYZ);
        vg.lh = [t.translation.x, t.translation.y, t.translation.z, x, y, z];
    }
    vmm.ch = None;
    vg.ready = true;
}

// ---------------------------------------------------------------- commandes

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut inp: ResMut<Input>,
    mut paused: ResMut<Paused>,
    set: Res<Settings>,
    mut game: ResMut<Game>,
    win: Query<&Window, With<PrimaryWindow>>,
    settings_open: Res<crate::settings::SettingsOpen>,
) {
    let focused = win.single().map(|w| w.focused).unwrap_or(true);
    if settings_open.0 {
        paused.0 = true;
        *inp = Input::default();
        return;
    }
    if keys.just_pressed(KeyCode::Escape) || (!focused && std::env::var_os("BRASIER_TEST").is_none()) {
        if keys.just_pressed(KeyCode::Escape) || !paused.0 {
            paused.0 = !paused.0 || !focused;
        }
    }
    if paused.0 {
        *inp = Input::default();
        return;
    }
    use crate::settings::Act;
    let k = |a: Act| set.key(a);
    inp.fwd = keys.pressed(k(Act::Fwd)) || keys.pressed(KeyCode::ArrowUp);
    inp.back = keys.pressed(k(Act::Back)) || keys.pressed(KeyCode::ArrowDown);
    inp.left = keys.pressed(k(Act::Left)) || keys.pressed(KeyCode::ArrowLeft);
    inp.right = keys.pressed(k(Act::Right)) || keys.pressed(KeyCode::ArrowRight);
    inp.jump |= keys.just_pressed(k(Act::Jump));
    inp.dash |= keys.just_pressed(k(Act::Dash));
    inp.abil |= keys.just_pressed(k(Act::Abil));
    inp.ult |= keys.just_pressed(k(Act::Ult));
    inp.shield |= keys.just_pressed(k(Act::Shield));
    inp.melee |= keys.just_pressed(k(Act::Melee));
    inp.reload |= keys.just_pressed(k(Act::Reload));
    inp.w1 |= keys.just_pressed(k(Act::W1));
    inp.w2 |= keys.just_pressed(k(Act::W2));
    inp.swap |= scroll.delta.y.abs() > 0.0;
    inp.mouse_down = mouse.pressed(MouseButton::Left);
    inp.right_down = mouse.pressed(MouseButton::Right) || std::env::var_os("BRASIER_ZOOM").is_some();
    let p = &mut game.f[P];
    if !p.dead {
        let s = 0.0022 * set.sens * if p.zoom { 0.4 } else { 1.0 };
        let mx = motion.delta.x.clamp(-300.0, 300.0);
        let my = motion.delta.y.clamp(-300.0, 300.0);
        p.yaw -= mx * s;
        p.pitch = (p.pitch - my * s).clamp(-1.5, 1.5);
    }
}

fn tick_game(time: Res<Time>, mut game: ResMut<Game>, mut inp: ResMut<Input>, paused: Res<Paused>, mut next: ResMut<NextState<Screen>>) {
    let dt = time.delta_secs().min(0.05);
    if paused.0 {
        // en ligne, la partie continue pendant la pause
        if game.net == crate::game::NetSide::Off {
            return;
        }
        let mut idle = Input::default();
        game.update(dt, &mut idle);
    } else {
        game.update(dt, &mut inp);
    }
    if game.m.show_over {
        next.set(Screen::Over);
    }
}

fn grab_cursor(mut win: Query<&mut Window, With<PrimaryWindow>>, state: Res<State<Screen>>, paused: Res<Paused>) {
    let Ok(mut w) = win.single_mut() else { return };
    let on = *state.get() == Screen::Playing && !paused.0;
    let mode = if !on {
        CursorGrabMode::None
    } else if cfg!(windows) {
        CursorGrabMode::Confined
    } else {
        CursorGrabMode::Locked
    };
    if w.cursor_options.grab_mode != mode {
        w.cursor_options.grab_mode = mode;
        w.cursor_options.visible = !on;
    }
}

fn release_cursor(mut win: Query<&mut Window, With<PrimaryWindow>>) {
    if let Ok(mut w) = win.single_mut() {
        w.cursor_options.grab_mode = CursorGrabMode::None;
        w.cursor_options.visible = true;
    }
}

// ---------------------------------------------------------------- caméra

fn camera(
    time: Res<Time>,
    state: Res<State<Screen>>,
    game: Option<ResMut<Game>>,
    set: Res<Settings>,
    mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
    mut ang: Local<f32>,
) {
    let Ok((mut t, mut proj)) = cam.single_mut() else { return };
    let dt = time.delta_secs().min(0.05);
    let fov_now = |p: &Projection| if let Projection::Perspective(pp) = p { pp.fov.to_degrees() } else { 70.0 };
    let set_fov = |p: &mut Projection, f: f32| {
        if let Projection::Perspective(pp) = p {
            pp.fov = f.to_radians();
        }
    };
    let Some(mut g) = game.filter(|_| *state.get() != Screen::Menu) else {
        if std::env::var_os("BRASIER_TEST").is_some() {
            *ang = 0.6;
        } else {
            *ang += dt * 0.07;
        }
        *t = Transform::from_xyz(ang.sin() * 23.0, 9.0, ang.cos() * 23.0).looking_at(Vec3::new(0.0, 1.5, 0.0), Vec3::Y);
        set_fov(&mut proj, 70.0);
        return;
    };
    let eye = rules().cfg.eye;
    let v = &mut g.view;
    v.shake = (v.shake - dt * 1.6).max(0.0);
    let sh = v.shake * v.shake * 0.6;
    let p = &g.f[P];
    let (dead, pos, yaw, pitch, zoom, dash) = (p.dead, p.pos, p.yaw, p.pitch, p.zoom, p.dash_t > 0.0);
    let v = &mut g.view;
    let target = if dead { 0.45 } else { eye };
    v.eye_off += (target - v.eye_off) * (dt * if dead { 3.0 } else { 20.0 }).min(1.0);
    v.roll += ((if dead { 0.7 } else { 0.0 }) - v.roll) * (dt * 3.0).min(1.0);
    let j = |s: f32| if s > 0.0 { (fastrand::f32() * 2.0 - 1.0) * s } else { 0.0 };
    t.translation = Vec3::new(pos.x + j(sh), pos.y + v.eye_off + j(sh), pos.z + j(sh));
    t.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, v.roll);
    let tf = if zoom { 28.0 } else { set.fov + if dash { 12.0 } else { 0.0 } };
    let cur = fov_now(&proj);
    set_fov(&mut proj, cur + (tf - cur) * (dt * 14.0).min(1.0));
}

// ---------------------------------------------------------------- combattants

fn rot_x(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}

fn animate_models(
    time: Res<Time>,
    game: Res<Game>,
    mut models: Query<(&mut FModel, &mut Transform, &mut Visibility)>,
    mut nodes: Query<(&mut Transform, &mut Visibility), Without<FModel>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs().min(0.05);
    let now = time.elapsed_secs();
    for (mut m, mut rt, mut rvis) in &mut models {
        if !m.ready || m.idx >= game.f.len() {
            continue;
        }
        let f = &game.f[m.idx];
        rt.translation = f.pos;
        rt.rotation = Quat::from_rotation_y(f.yaw);
        let sp = Vec2::new(f.vel.x, f.vel.z).length();
        m.walk += dt * sp * 1.75;
        let amp = (sp / 5.0).min(1.0);
        let sw = m.walk.sin() * amp * 0.8;
        let mut set = |name: &str, q: Quat, y: Option<f32>| {
            if let Some((e, rest)) = m.nodes.get(name) {
                if let Ok((mut t, _)) = nodes.get_mut(*e) {
                    t.rotation = q;
                    t.translation = rest.translation + Vec3::Y * y.unwrap_or(0.0);
                }
            }
        };
        if f.on_ground {
            set("legL", rot_x(sw), None);
            set("legR", rot_x(-sw), None);
            set("shinL", rot_x((-(m.walk - 0.6).sin()).max(0.0) * amp * 1.1), None);
            set("shinR", rot_x((m.walk - 0.6).sin().max(0.0) * amp * 1.1), None);
        } else {
            set("legL", rot_x(0.6), None);
            set("legR", rot_x(-0.2), None);
            set("shinL", rot_x(0.9), None);
            set("shinR", rot_x(0.4), None);
        }
        let punch = if f.punch_t > 0.0 { ((1.0 - f.punch_t / 0.3).clamp(0.0, 1.0) * std::f32::consts::PI).sin() } else { 0.0 };
        let arm = if punch > 0.0 { std::f32::consts::FRAC_PI_2 * punch } else if f.cast_t > 0.0 { std::f32::consts::FRAC_PI_2 * 0.8 } else { -sw * 0.7 };
        set("armL", rot_x(arm), None);
        set("foreL", rot_x(if punch > 0.0 || f.cast_t > 0.0 { 0.0 } else { -0.35 - amp * 0.4 }), None);
        let body_rx = if f.dead { -(f.dead_t / 0.55).min(1.0) * std::f32::consts::FRAC_PI_2 } else if f.dash_t > 0.0 { -0.3 } else { -amp * 0.08 };
        let body_y = if f.dead { (f.dead_t / 0.55).min(1.0) * 0.25 } else if f.on_ground { m.walk.cos().abs() * amp * 0.05 } else { 0.0 };
        set("body", rot_x(body_rx), Some(body_y));
        set("head", rot_x((-f.pitch * 0.5).clamp(-0.4, 0.4)), None);
        set("scarf", rot_x(0.25 + (now * 6.0).sin() * 0.12 + amp * 0.45), None);
        // visibilité : arme tenue, bulle de bouclier, invisibilité, mort
        let ally = game.same_team(m.idx, P);
        let op = if f.invis_t > 0.0 && !f.dead { if ally { 0.35 } else { 0.07 } } else { 1.0 };
        *rvis = if (f.dead && f.dead_t > 1.35) || op < 0.1 { Visibility::Hidden } else { Visibility::Inherited };
        for w in W::ALL {
            if w.model_id() != w.id() {
                continue;
            }
            if let Some((e, _)) = m.nodes.get(&format!("gun_{}", w.id())) {
                if let Ok((_, mut v)) = nodes.get_mut(*e) {
                    *v = if w.id() == f.weapon.model_id() && op > 0.5 { Visibility::Inherited } else { Visibility::Hidden };
                }
            }
        }
        if let Some((e, _)) = m.nodes.get("bubble") {
            if let Ok((mut t, mut v)) = nodes.get_mut(*e) {
                let on = f.shield_t > 0.0 && !f.dead && op > 0.5;
                *v = if on { Visibility::Inherited } else { Visibility::Hidden };
                t.scale = Vec3::splat(1.0 + (now * 12.0).sin() * 0.03);
            }
        }
        // couleur du joueur (en ligne) sur les parties lumineuses
        if let (Some(h), Some(c)) = (&m.acc, crate::progress::cos_color(&crate::progress::SKINS, &f.skin, now)) {
            if let Some(mt) = mats.get_mut(h) {
                mt.base_color = hex(c);
                mt.emissive = hex(c).to_linear() * 0.75;
            }
        }
        if let Some(h) = &m.mat {
            if let Some(mt) = mats.get_mut(h) {
                let c = if f.flash > 0.0 {
                    0xff3050
                } else if f.ghost_t > 0.0 {
                    if (now * 6.0).sin() > 0.0 { 0x3f8f84 } else { 0x2a6058 }
                } else if f.bat_t > 0.0 {
                    0x4a0814
                } else if f.slow_t > 0.0 {
                    0x204a60
                } else {
                    0x000000
                };
                mt.emissive = hex(c).to_linear();
            }
        }
    }
}

// ---------------------------------------------------------------- arme en main

fn kf_pose(ph: f32, keys: &[[f32; 7]]) -> [f32; 6] {
    for i in 0..keys.len() - 1 {
        let (a, b) = (keys[i], keys[i + 1]);
        if ph <= b[0] {
            let t = ((ph - a[0]) / (b[0] - a[0]).max(1e-4)).clamp(0.0, 1.0);
            let e = t * t * (3.0 - 2.0 * t);
            let mut o = [0.0; 6];
            for j in 0..6 {
                o[j] = a[j + 1] + (b[j + 1] - a[j + 1]) * e;
            }
            return o;
        }
    }
    let l = keys[keys.len() - 1];
    [l[1], l[2], l[3], l[4], l[5], l[6]]
}

fn k7(t: f32, p: [f32; 6]) -> [f32; 7] {
    [t, p[0], p[1], p[2], p[3], p[4], p[5]]
}

#[allow(clippy::too_many_arguments)]
fn animate_viewmodel(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut guns: Query<(&mut VmGun, &mut Transform, &mut Visibility)>,
    mut nodes: Query<(&mut Transform, &mut Visibility), Without<VmGun>>,
    mut vmm: ResMut<VmMats>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut bob_t: Local<f32>,
    mut reload_tilt: Local<f32>,
    state: Res<State<Screen>>,
) {
    let dt = time.delta_secs().min(0.05);
    let now = time.elapsed_secs();
    let ch = game.f[P].ch;
    let skin = crate::progress::cos_color(&crate::progress::SKINS, &game.skin, now);
    if (vmm.ch != Some(ch) || skin.is_some()) && !vmm.band.is_empty() {
        vmm.ch = Some(ch);
        let c = skin.unwrap_or(ch.def().color);
        for h in &vmm.band {
            if let Some(m) = mats.get_mut(h) {
                m.base_color = hex(c);
                m.emissive = hex(c).to_linear() * 0.1;
            }
        }
        let st = rules().style[ch.id()].main;
        for h in &vmm.sleeve {
            if let Some(m) = mats.get_mut(h) {
                m.base_color = hex(st).mix(&hex(0x8a8590), 0.12);
            }
        }
    }
    // mécanique des armes (updateMech)
    let v = &mut game.view;
    v.slide = (v.slide - dt).max(0.0);
    let mut pz = 0.0;
    let mut eject_pump = false;
    if v.pump >= 0.0 {
        v.pump += dt;
        let p = (v.pump - 0.18) / 0.4;
        if p > 0.0 && p < 1.0 {
            pz = (p * std::f32::consts::PI).sin() * 0.095;
        }
        if p > 0.45 && !v.ejected {
            v.ejected = true;
            eject_pump = true;
        }
        if p >= 1.0 {
            v.pump = -1.0;
        }
    }
    let (mut rot, mut back) = (0.0, 0.0);
    if v.bolt >= 0.0 {
        v.bolt += dt;
        let t = v.bolt;
        if t < 0.25 {
        } else if t < 0.37 {
            rot = (t - 0.25) / 0.12;
        } else if t < 0.55 {
            rot = 1.0;
            back = (t - 0.37) / 0.18;
        } else if t < 0.72 {
            rot = 1.0;
            back = 1.0 - (t - 0.55) / 0.17;
        } else if t < 0.84 {
            rot = 1.0 - (t - 0.72) / 0.12;
        } else {
            v.bolt = -1.0;
        }
        if t > 0.5 && !v.ejected {
            v.ejected = true;
        }
    }
    let st = dt.min(0.033);
    v.drum_v += ((v.drum_t - v.drum) * 320.0 - v.drum_v * 22.0) * st;
    v.drum += v.drum_v * st;
    v.recoil = (v.recoil - dt * 9.0).max(0.0);
    v.swap_t = (v.swap_t - dt).max(0.0);
    v.punch_anim = (v.punch_anim - dt).max(0.0);
    v.cast_anim = (v.cast_anim - dt).max(0.0);
    v.flash_t -= dt;
    let (slide, drum, drum_step, recoil, swap_t, punch_anim, cast_anim, flash_t) = (v.slide, v.drum, v.drum_step, v.recoil, v.swap_t, v.punch_anim, v.cast_anim, v.flash_t);
    if eject_pump {
        game.fx.push(crate::game::Fx::Sound("pump", 1.0));
    }
    let p = &game.f[P];
    let show = !p.dead && !p.zoom && *state.get() == Screen::Playing;
    let sp = Vec2::new(p.vel.x, p.vel.z).length();
    if p.on_ground && sp > 1.0 {
        *bob_t += dt * sp * 1.35;
    }
    let k = 1.0 - (-22.0 * dt).exp();
    for (mut vg, mut t, mut vis) in &mut guns {
        let active = vg.w == p.weapon;
        *vis = if active && show { Visibility::Inherited } else { Visibility::Hidden };
        if !active || !vg.ready {
            continue;
        }
        let vm = meta().vm(vg.w.id());
        let nm = vg.nodes.clone();
        let node = |n: &str| nm.get(n).copied();
        macro_rules! put {
            ($n:expr, $f:expr) => {
                if let Some((e, rest)) = node($n) {
                    if let Ok((mut tt, _)) = nodes.get_mut(e) {
                        let f: &dyn Fn(&mut Transform, &Transform) = $f;
                        f(&mut *tt, &rest);
                    }
                }
            };
        }
        // pièces mobiles
        put!("slide", &|t, r| t.translation.z = r.translation.z + if slide > 0.0 { ((1.0 - slide / 0.1) * std::f32::consts::PI).sin() * 0.05 } else { 0.0 });
        put!("pump", &|t, r| t.translation.z = r.translation.z + pz);
        put!("bolt", &|t, r| {
            t.rotation = Quat::from_rotation_z(rot * 1.1);
            t.translation.z = r.translation.z + back * 0.08;
        });
        put!("drum", &|t, _| t.rotation = Quat::from_rotation_z(drum));
        if vg.w == W::Grenade {
            let n = p.s_ammo as usize;
            let loaded: Vec<usize> = (0..n).map(|k| (6 - (drum_step as usize + k) % 6) % 6).collect();
            for i in 0..6 {
                for pre in ["round_", "cap_"] {
                    if let Some((e, _)) = node(&format!("{pre}{i}")) {
                        if let Ok((_, mut vv)) = nodes.get_mut(e) {
                            *vv = if loaded.contains(&i) { Visibility::Inherited } else { Visibility::Hidden };
                        }
                    }
                }
            }
        }
        // main gauche (updateHands)
        let mut pose: [f32; 6];
        let mut shell = false;
        let mut lmag = false;
        let mut tilt = 0.0;
        match vg.w {
            W::Shotgun => {
                let pr = vm.pump_rest.unwrap_or([0.0, -0.013, -0.36]);
                pose = [-0.004, pr[1] - 0.03, pr[2] + pz + 0.01, 0.0, 0.0, 0.0];
                if p.s_reload {
                    let ph = 1.0 - (p.shell_t / 0.5).clamp(0.0, 1.0);
                    pose = kf_pose(ph, &[[0.0, 0.0, -0.1, 0.0, -0.35, 0.0, 0.0], [0.33, -0.078, 0.0, 0.06, 0.0, 0.0, 0.55], [0.72, 0.0, -0.1, 0.0, -0.35, 0.0, 0.0], [0.9, 0.0, -0.066, 0.005, -0.35, 0.0, 0.0], [1.0, 0.0, -0.1, 0.0, -0.35, 0.0, 0.0]]);
                    shell = ph > 0.33 && ph < 0.9;
                    tilt = 1.0;
                }
            }
            W::Pistol => {
                pose = [-0.036, -0.118, 0.075, 0.28, 0.0, 0.95];
                let mr = vm.mag_rest.unwrap_or([0.0, -0.105, 0.088]);
                let ax = Vec3::new(0.0, -0.961, -0.276);
                let mut mag_off = Vec3::ZERO;
                let mut mag_vis = true;
                if p.reload_t > 0.0 {
                    let ph = 1.0 - (p.reload_t / W::Pistol.def().reload).clamp(0.0, 1.0);
                    tilt = 1.0;
                    pose = kf_pose(ph, &[[0.0, -0.036, -0.118, 0.075, 0.28, 0.0, 0.95], [0.15, -0.036, -0.118, 0.075, 0.28, 0.0, 0.95], [0.38, -0.06, -0.42, 0.16, 0.5, 0.0, 0.3], [0.58, 0.0, -0.235, 0.05, 0.28, 0.0, 0.0], [0.72, 0.0, -0.19, 0.065, 0.28, 0.0, 0.0], [0.79, -0.03, -0.12, 0.07, 0.28, 0.0, 0.6], [0.86, -0.012, 0.07, 0.15, 0.0, 0.0, 0.2], [0.93, -0.012, 0.07, 0.2, 0.0, 0.0, 0.2], [1.0, -0.036, -0.118, 0.075, 0.28, 0.0, 0.95]]);
                    if ph > 0.12 && ph < 0.32 {
                        mag_off = ax * 0.24 * ((ph - 0.12) / 0.18).clamp(0.0, 1.0);
                        if ph > 0.3 {
                            mag_vis = false;
                        }
                    } else if (0.32..0.6).contains(&ph) {
                        mag_vis = false;
                        lmag = ph > 0.42;
                    } else if (0.6..0.72).contains(&ph) {
                        mag_off = ax * 0.12 * (1.0 - (ph - 0.6) / 0.12);
                    }
                    if ph > 0.88 && ph < 0.95 {
                        put!("slide", &|t, r| t.translation.z = r.translation.z + 0.045);
                    }
                }
                if let Some((e, _)) = node("mag") {
                    if let Ok((mut tt, mut vv)) = nodes.get_mut(e) {
                        tt.translation = Vec3::from(mr) + mag_off;
                        *vv = if mag_vis { Visibility::Inherited } else { Visibility::Hidden };
                    }
                }
            }
            W::Sniper => pose = [0.0, -0.088, -0.24, 0.0, 0.0, 0.0],
            W::Grenade => pose = [0.0, -0.055, -0.31, 0.0, 0.0, 0.1],
            W::Smg => pose = [0.0, -0.085, -0.17, 0.1, 0.0, 0.05],
            W::Crossbow => pose = [0.0, -0.06, -0.2, 0.0, 0.0, 0.0],
            W::Flamer => pose = [0.0, -0.05, -0.27, 0.05, 0.0, 0.0],
        }
        let mut kk = k;
        if punch_anim > 0.0 {
            let ph = 1.0 - punch_anim / 0.28;
            let r = pose;
            kk = 1.0;
            shell = false;
            lmag = false;
            pose = kf_pose(ph, &[k7(0.0, r), [0.1, r[0] - 0.03, r[1] - 0.07, r[2] + 0.08, r[3] + 0.3, r[4], r[5]], [0.2, -0.14, -0.07, 0.04, -0.1, 0.1, -0.6], [0.34, -0.21, 0.0, -0.38, -0.15, 0.12, -0.35], [0.55, -0.2, -0.01, -0.33, -0.15, 0.12, -0.35], k7(1.0, r)]);
        } else if cast_anim > 0.0 {
            let ph = 1.0 - cast_anim / 0.35;
            let r = pose;
            kk = 1.0;
            shell = false;
            lmag = false;
            pose = kf_pose(ph, &[k7(0.0, r), [0.3, -0.2, 0.03, -0.22, -0.25, 0.3, 0.1], [0.62, -0.21, 0.03, -0.26, -0.25, 0.3, 0.1], k7(1.0, r)]);
        }
        for j in 0..6 {
            vg.lh[j] += (pose[j] - vg.lh[j]) * kk;
        }
        let lh = vg.lh;
        if let Some((e, _)) = node("lh") {
            if let Ok((mut tt, _)) = nodes.get_mut(e) {
                tt.translation = Vec3::new(lh[0], lh[1], lh[2]);
                tt.rotation = Quat::from_euler(EulerRot::XYZ, lh[3], lh[4], lh[5]);
            }
        }
        let fist_on = punch_anim > 0.0 && punch_anim < 0.26;
        macro_rules! vis_of {
            ($n:expr, $on:expr) => {
                if let Some((e, _)) = node(&$n) {
                    if let Ok((_, mut vv)) = nodes.get_mut(e) {
                        *vv = if $on { Visibility::Inherited } else { Visibility::Hidden };
                    }
                }
            };
        }
        vis_of!("lh_shell", shell);
        vis_of!("lh_mag", lmag);
        vis_of!("lh_fist", fist_on);
        for i in 0..5 {
            vis_of!(format!("lh_f{i}"), !fist_on);
        }
        vis_of!("flash", flash_t > 0.0);
        if flash_t > 0.0 {
            put!("flash", &|t, _| t.scale = Vec3::splat(0.8 + fastrand::f32() * 0.45));
        }
        *reload_tilt += (tilt - *reload_tilt) * (dt * 9.0).min(1.0);
        let rt = *reload_tilt;
        // position de l'arme (animateViewmodel)
        let base = Vec3::from(vm.base);
        let breath = (now * 1.6).sin() * 0.003;
        let bx = bob_t.sin() * 0.012 * (sp / 6.0).min(1.0);
        let by = -bob_t.cos().abs() * 0.014 * (sp / 6.0).min(1.0);
        let air = if p.on_ground { 0.0 } else { -0.02 };
        let sw = if swap_t > 0.0 { ((swap_t / 0.3).clamp(0.0, 1.0) * std::f32::consts::PI).sin() * 0.25 } else { 0.0 };
        let pk = if punch_anim > 0.0 { ((1.0 - punch_anim / 0.28).clamp(0.0, 1.0) * std::f32::consts::PI).sin() } else { 0.0 };
        let w = vg.w;
        t.translation = Vec3::new(
            base.x + bx + pk * 0.07,
            base.y + by + breath + air - pk * 0.06 - sw + rt * 0.03,
            base.z + recoil.min(1.5) * if w == W::Shotgun { 0.09 } else { 0.06 },
        );
        t.rotation = Quat::from_euler(
            EulerRot::XYZ,
            recoil.min(2.0) * if w == W::Sniper { 0.15 } else { 0.2 } + rt * if w == W::Shotgun { 0.12 } else { 0.22 } - pk * 0.08,
            0.05 - rt * 0.1 - pk * 0.22,
            pz * 0.6 + rt * if w == W::Shotgun { 0.5 } else { 0.35 } - pk * 0.25,
        );
    }
}

// ---------------------------------------------------------------- objets de la carte

fn sync_map_items(time: Res<Time>, game: Res<Game>, stage: Res<Stage>, mut q: Query<(&mut Transform, &mut Visibility)>) {
    if !stage.ready || stage.id != game.m.map {
        return;
    }
    let t = time.elapsed_secs();
    let mm = meta().map(&game.m.map);
    for (i, &e) in stage.nodes.packs.iter().enumerate() {
        let (Some(pk), Ok((mut tf, mut v))) = (game.packs.get(i), q.get_mut(e)) else { continue };
        *v = if pk.active { Visibility::Inherited } else { Visibility::Hidden };
        tf.rotation = Quat::from_rotation_y(t * 1.8);
        tf.translation.y = mm.packs[i][1] + 0.8 + (t * 2.5).sin() * 0.1;
    }
    for (i, &e) in stage.nodes.wsp.iter().enumerate() {
        let (Some(ws), Ok((mut tf, mut v))) = (game.wsp.get(i), q.get_mut(e)) else { continue };
        *v = if ws.active { Visibility::Inherited } else { Visibility::Hidden };
        tf.rotation = Quat::from_rotation_y(t * 1.2);
        tf.translation.y = ws.pos.y + 1.0 + (t * 2.0 + ws.pos.x).sin() * 0.12;
    }
    for o in &game.world.obs {
        let Some(i) = o.brk else { continue };
        if let Some(&e) = stage.nodes.brk.get(&i) {
            if let Ok((_, mut v)) = q.get_mut(e) {
                let want = if o.off { Visibility::Hidden } else { Visibility::Inherited };
                if *v != want {
                    *v = want;
                }
            }
        }
    }
    for (i, &e) in stage.nodes.pads.iter().enumerate() {
        if let Ok((mut tf, _)) = q.get_mut(e) {
            tf.translation.y = mm.pads[i][1] + (t * 4.0).sin() * 0.02;
        }
    }
}

#[allow(dead_code)]
pub fn char_color(ch: Ch) -> Color {
    hex(ch.def().color)
}
