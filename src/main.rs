// Brasier — version PC (Rust + Bevy). Pas de console sous Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assets;
mod bots;
mod data;
mod fx;
mod game;
mod hud;
mod menu;
mod modes;
mod net;
mod online;
mod objects;
mod phys;
mod powers;
mod progress;
mod play;
mod settings;
mod sound;
mod stage;
mod update;

use bevy::core_pipeline::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DirectionalLightShadowMap, DistanceFog};
use bevy::prelude::*;
use bevy::render::camera::Exposure;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::render::view::ColorGrading;
use bevy::window::PresentMode;
use stage::MainCamera;

fn crash_log() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let path = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("brasier-erreur.txt")))
            .unwrap_or_else(|| "brasier-erreur.txt".into());
        let msg = format!("Brasier {} a planté.\n\n{info}\n\n{}\n", update::VERSION, std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(path, msg);
        default(info);
    }));
}

fn main() {
    crash_log();
    if update::ensure_installed() {
        return;
    }
    if std::env::var_os("BRASIER_EXIT_AFTER_INSTALL").is_some() {
        update::log("test : arrêt après installation");
        return;
    }
    let updater = update::start();
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("Brasier {}", update::VERSION),
                resolution: (1280.0f32, 720.0f32).into(),
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(assets::EmbeddedFilesPlugin)
        .add_plugins((stage::StagePlugin, play::PlayPlugin, fx::FxPlugin, hud::HudPlugin, menu::MenuPlugin, sound::SoundPlugin, settings::SettingsPlugin, objects::ObjectsPlugin, online::OnlinePlugin))
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .insert_resource(updater)
        .insert_resource(progress::Profile::load())
        .add_systems(Startup, (setup_camera, assets::load_fonts))
        .add_systems(Update, (test_shot, test_bot_player, test_scene, window_icon))
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera { hdr: true, ..default() },
        Projection::from(PerspectiveProjection { fov: 70f32.to_radians(), near: 0.05, far: 900.0, ..default() }),
        Tonemapping::None,
        Exposure { ev100: -0.263 },
        Bloom {
            intensity: 0.1,
            prefilter: BloomPrefilter { threshold: 0.3, threshold_softness: 0.3 },
            composite_mode: BloomCompositeMode::Additive,
            ..Bloom::NATURAL
        },
        ColorGrading {
            global: bevy::render::view::ColorGradingGlobal { post_saturation: 1.1, ..default() },
            shadows: bevy::render::view::ColorGradingSection { contrast: 1.07, ..default() },
            midtones: bevy::render::view::ColorGradingSection { contrast: 1.07, ..default() },
            highlights: bevy::render::view::ColorGradingSection { contrast: 1.07, ..default() },
        },
        DistanceFog::default(),
        Msaa::Sample4,
        Transform::from_xyz(0.0, 9.0, 23.0).looking_at(Vec3::new(0.0, 1.5, 0.0), Vec3::Y),
        MainCamera,
    ));
}

fn test_shot(mut commands: Commands, time: Res<Time>, mut done: Local<u8>, mut exit: EventWriter<AppExit>) {
    let Ok(path) = std::env::var("BRASIER_SHOT") else { return };
    let t = time.elapsed_secs();
    let at: f32 = std::env::var("BRASIER_SHOT_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(8.0);
    if t > at && *done == 0 {
        *done = 1;
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if t > at + 6.0 {
        exit.write(AppExit::Success);
    }
}

/// Mode test : le joueur local est piloté par l'IA (captures d'écran en action).
fn test_bot_player(game: Option<ResMut<game::Game>>) {
    if std::env::var_os("BRASIER_BOTPLAYER").is_none() {
        return;
    }
    if let Some(mut g) = game {
        if !g.f[game::P].bot {
            g.f[game::P].bot = true;
            g.f[game::P].ai = Some(game::Ai::new());
        }
    }
}

/// Mode test : scène fixe (BRASIER_SCENE=arme) pour vérifier modèles et effets.
fn test_scene(game: Option<ResMut<game::Game>>, time: Res<Time>, mut t0: Local<f32>, mut step: Local<u32>) {
    let Ok(w) = std::env::var("BRASIER_SCENE") else { return };
    let Some(mut g) = game else { return };
    if *t0 == 0.0 {
        *t0 = time.elapsed_secs();
    }
    let t = time.elapsed_secs() - *t0;
    g.m.freeze_t = 0.0;
    for i in 1..g.f.len() {
        g.f[i].bot = false;
        let x = -2.5 + i as f32 * 1.6;
        g.f[i].pos = Vec3::new(x, 0.0, 10.5);
        g.f[i].yaw = 0.0f32.atan2(1.0) + std::f32::consts::PI * 0.0;
        g.f[i].yaw = (-x).atan2(17.0 - 10.5);
        if std::env::var_os("BRASIER_SCENE_FLIP").is_some() {
            g.f[i].yaw += std::f32::consts::PI;
            g.f[i].pos.z = 13.5;
            g.f[i].shield_t = 0.0;
            g.f[i].vel = Vec3::ZERO;
        }
        g.f[i].vel = Vec3::new(0.0, 0.0, 0.0);
        g.f[i].hp = g.f[i].max_hp;
    }
    if g.f.len() > 1 && std::env::var_os("BRASIER_SCENE_FLIP").is_none() {
        g.f[1].shield_t = 2.0;
        g.f[1].vel = Vec3::new(3.0, 0.0, 0.0);
    }
    let p = &mut g.f[game::P];
    p.pos = Vec3::new(0.0, 0.0, 17.0);
    p.yaw = 0.0;
    p.pitch = -0.04;
    p.hp = p.max_hp;
    let wp = game::W::from_id(&w);
    if wp != game::W::Pistol && p.special != Some(wp) {
        p.special = Some(wp);
        p.weapon = wp;
        p.s_ammo = 4;
        p.s_mag = 3;
    }
    let at: f32 = std::env::var("BRASIER_SHOT_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(8.0) - 2.5;
    if t > at && *step == 0 {
        *step = 1;
        let o = Vec3::new(3.5, 1.0, 9.0);
        let b = rules_boom();
        g.fx.push(game::Fx::Explosion { p: o, r: b, color: 0xff7a2e });
        let d = g.f[game::P].look();
        g.use_ability(game::P, d);
        g.f[game::P].abil_cd = 0.0;
        g.f[game::P].ult = 100.0;
    }
    if t > at + 1.75 && *step == 1 {
        *step = 2;
        if wp == game::W::Shotgun {
            g.f[game::P].s_mag = 1;
            g.start_reload(game::P);
        } else if wp == game::W::Pistol {
            g.f[game::P].ammo = 3;
            g.start_reload(game::P);
        } else {
            let d = g.f[game::P].look();
            g.fire_weapon(game::P, d, 0.0);
        }
    }
}

fn rules_boom() -> f32 {
    4.5
}

/// Logo de Brasier dans la barre de titre et la barre des tâches.
fn window_icon(windows: NonSend<bevy::winit::WinitWindows>, mut done: Local<bool>) {
    if *done || windows.windows.is_empty() {
        return;
    }
    *done = true;
    let img = Image::from_buffer(
        include_bytes!("../assets/logo/logo64.png"),
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::Default,
        bevy::asset::RenderAssetUsages::MAIN_WORLD,
    );
    let Ok(img) = img else { return };
    let (w, h) = (img.width(), img.height());
    let Some(rgba) = img.data.clone() else { return };
    if let Ok(icon) = winit::window::Icon::from_rgba(rgba, w, h) {
        for win in windows.windows.values() {
            win.set_window_icon(Some(icon.clone()));
        }
    }
}
