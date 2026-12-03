//! Réglages : son, champ de vision, sensibilité, qualité graphique et touches,
//! comme l'écran « Réglages et touches » du jeu web. Sauvegardés sur le PC.

use crate::assets::Fonts;
use crate::data::hex;
use crate::game::Ch;
use crate::hud::{line, tf, UiImages, ASH, BONE, EMBER, GOLD, INK};
use crate::play::Settings;
use crate::stage::{MainCamera, Sun};
use bevy::core_pipeline::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::pbr::DirectionalLightShadowMap;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Act {
    Fwd,
    Back,
    Left,
    Right,
    Jump,
    Dash,
    Abil,
    Ult,
    Shield,
    Melee,
    Reload,
    W1,
    W2,
}

pub const ACTS: [(Act, &str, &str); 13] = [
    (Act::Fwd, "fwd", "Avancer"),
    (Act::Back, "back", "Reculer"),
    (Act::Left, "left", "Aller à gauche"),
    (Act::Right, "right", "Aller à droite"),
    (Act::Jump, "jump", "Sauter"),
    (Act::Dash, "dash", "Ruée"),
    (Act::Abil, "abil", "Pouvoir"),
    (Act::Ult, "ult", "Ultime"),
    (Act::Shield, "shield", "Bouclier"),
    (Act::Melee, "melee", "Coup de poing"),
    (Act::Reload, "reload", "Recharger"),
    (Act::W1, "w1", "Pistolet"),
    (Act::W2, "w2", "Arme ramassée"),
];

pub fn default_binds() -> HashMap<Act, KeyCode> {
    use KeyCode::*;
    HashMap::from([
        (Act::Fwd, KeyW),
        (Act::Back, KeyS),
        (Act::Left, KeyA),
        (Act::Right, KeyD),
        (Act::Jump, Space),
        (Act::Dash, ShiftLeft),
        (Act::Abil, KeyE),
        (Act::Ult, KeyX),
        (Act::Shield, KeyF),
        (Act::Melee, KeyV),
        (Act::Reload, KeyR),
        (Act::W1, Digit1),
        (Act::W2, Digit2),
    ])
}

/// Touches acceptées (nom stable pour la sauvegarde).
fn key_table() -> Vec<(&'static str, KeyCode)> {
    use KeyCode::*;
    vec![
        ("A", KeyA), ("B", KeyB), ("C", KeyC), ("D", KeyD), ("E", KeyE), ("F", KeyF), ("G", KeyG), ("H", KeyH), ("I", KeyI), ("J", KeyJ), ("K", KeyK), ("L", KeyL), ("M", KeyM),
        ("N", KeyN), ("O", KeyO), ("P", KeyP), ("Q", KeyQ), ("R", KeyR), ("S", KeyS), ("T", KeyT), ("U", KeyU), ("V", KeyV), ("W", KeyW), ("X", KeyX), ("Y", KeyY), ("Z", KeyZ),
        ("0", Digit0), ("1", Digit1), ("2", Digit2), ("3", Digit3), ("4", Digit4), ("5", Digit5), ("6", Digit6), ("7", Digit7), ("8", Digit8), ("9", Digit9),
        ("Space", Space), ("ShiftLeft", ShiftLeft), ("ShiftRight", ShiftRight), ("ControlLeft", ControlLeft), ("ControlRight", ControlRight), ("AltLeft", AltLeft),
        ("Tab", Tab), ("CapsLock", CapsLock), ("Enter", Enter), ("Backspace", Backspace), ("ArrowUp", ArrowUp), ("ArrowDown", ArrowDown), ("ArrowLeft", ArrowLeft),
        ("ArrowRight", ArrowRight), ("F1", F1), ("F2", F2), ("F3", F3), ("F4", F4), ("Numpad0", Numpad0), ("Numpad1", Numpad1), ("Numpad2", Numpad2), ("Numpad3", Numpad3),
        ("Numpad4", Numpad4), ("Numpad5", Numpad5), ("Numpad6", Numpad6), ("Numpad7", Numpad7), ("Numpad8", Numpad8), ("Numpad9", Numpad9), ("Comma", Comma),
        ("Period", Period), ("Semicolon", Semicolon), ("Quote", Quote), ("Backquote", Backquote), ("Minus", Minus), ("Equal", Equal), ("BracketLeft", BracketLeft),
        ("BracketRight", BracketRight), ("Backslash", Backslash), ("Slash", Slash), ("IntlBackslash", IntlBackslash),
    ]
}

fn key_name(k: KeyCode) -> Option<&'static str> {
    key_table().into_iter().find(|(_, c)| *c == k).map(|(n, _)| n)
}
fn key_from(n: &str) -> Option<KeyCode> {
    key_table().into_iter().find(|(m, _)| *m == n).map(|(_, c)| c)
}

/// Correspondance touche physique → caractère, apprise en écoutant le clavier
/// (une touche « W » s'affiche « Z » sur un clavier AZERTY).
#[derive(Resource, Default)]
pub struct Layout(HashMap<KeyCode, String>);

pub fn key_label(layout: &Layout, k: KeyCode) -> String {
    use KeyCode::*;
    let fixed = match k {
        Space => "Espace",
        ShiftLeft | ShiftRight => "Maj",
        ControlLeft | ControlRight => "Ctrl",
        AltLeft => "Alt",
        Tab => "Tab",
        CapsLock => "Verr. maj",
        Enter => "Entrée",
        Backspace => "Retour",
        ArrowUp => "↑",
        ArrowDown => "↓",
        ArrowLeft => "←",
        ArrowRight => "→",
        _ => "",
    };
    if !fixed.is_empty() {
        return fixed.into();
    }
    if let Some(s) = layout.0.get(&k) {
        return s.clone();
    }
    match key_name(k) {
        Some(n) if n.starts_with("Numpad") => format!("Pavé {}", &n[6..]),
        Some(n) => n.to_string(),
        None => format!("{k:?}"),
    }
}

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    ch: Option<String>,
    mode: Option<String>,
    map: Option<String>,
    diff: Option<String>,
    sens: Option<f32>,
    fov: Option<f32>,
    vol: Option<f32>,
    music: Option<f32>,
    sfx: Option<f32>,
    quality: Option<String>,
    binds: Option<HashMap<String, String>>,
    abil: Option<String>,
    ult: Option<String>,
    #[serde(default)]
    nick: Option<String>,
}

fn path() -> Option<std::path::PathBuf> {
    let dir = crate::update::install_dir().or_else(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())))?;
    Some(dir.join("reglages.json"))
}

/// Pseudo par défaut, différent pour chacun (« Joueur 427 »).
fn default_nick() -> String {
    format!("Joueur {}", fastrand::u32(100..1000))
}

/// Pseudo affichable : 16 caractères au plus, lettres, chiffres, espaces, - et _.
pub fn clean_nick(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric() || " -_'.".contains(*c)).take(16).collect::<String>().trim().to_string()
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings::default();
        let Some(saved) = path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<Saved>(&t).ok()) else {
            s.nick = default_nick();
            return s;
        };
        s.nick = saved.nick.clone().map(|n| clean_nick(&n)).filter(|n| !n.is_empty()).unwrap_or_else(default_nick);
        if let Some(c) = saved.ch {
            s.ch = Ch::from_id(&c);
        }
        if let Some(m) = saved.mode.filter(|m| ["duel", "ffa", "teams", "zone", "ctf", "koth", "gun", "training"].contains(&m.as_str())) {
            s.mode = m;
        }
        if let Some(m) = saved.map {
            s.map = m;
        }
        if let Some(d) = saved.diff.filter(|d| ["facile", "normal", "difficile"].contains(&d.as_str())) {
            s.diff = d;
        }
        s.sens = saved.sens.unwrap_or(s.sens).clamp(0.3, 3.0);
        s.fov = saved.fov.unwrap_or(s.fov).clamp(70.0, 110.0);
        s.vol = saved.vol.unwrap_or(s.vol).clamp(0.0, 1.0);
        s.music = saved.music.unwrap_or(s.music).clamp(0.0, 1.0);
        s.sfx = saved.sfx.unwrap_or(s.sfx).clamp(0.0, 1.0);
        if let Some(q) = saved.quality.filter(|q| ["low", "medium", "high"].contains(&q.as_str())) {
            s.quality = q;
        }
        s.abil = saved.abil.filter(|a| !a.is_empty()).map(|a| Ch::from_id(&a));
        s.ult = saved.ult.filter(|a| !a.is_empty()).map(|a| Ch::from_id(&a));
        if let Some(b) = saved.binds {
            for (a, id, _) in ACTS {
                if let Some(k) = b.get(id).and_then(|n| key_from(n)) {
                    s.binds.insert(a, k);
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(p) = path() else { return };
        let saved = Saved {
            ch: Some(self.ch.id().into()),
            mode: Some(self.mode.clone()),
            map: Some(self.map.clone()),
            diff: Some(self.diff.clone()),
            sens: Some(self.sens),
            fov: Some(self.fov),
            vol: Some(self.vol),
            music: Some(self.music),
            sfx: Some(self.sfx),
            quality: Some(self.quality.clone()),
            abil: Some(self.abil.map(|c| c.id().to_string()).unwrap_or_default()),
            ult: Some(self.ult.map(|c| c.id().to_string()).unwrap_or_default()),
            nick: Some(self.nick.clone()),
            binds: Some(ACTS.iter().filter_map(|(a, id, _)| self.binds.get(a).and_then(|k| key_name(*k)).map(|n| (id.to_string(), n.to_string()))).collect()),
        };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(t) = serde_json::to_string_pretty(&saved) {
            let _ = std::fs::write(p, t);
        }
    }

    pub fn key(&self, a: Act) -> KeyCode {
        self.binds.get(&a).copied().unwrap_or_else(|| default_binds()[&a])
    }
}

// ---------------------------------------------------------------- écran

#[derive(Resource, Default)]
pub struct SettingsOpen(pub bool);

#[derive(Resource, Default)]
struct Rebinding(Option<Act>);

#[derive(Component)]
struct SettingsRoot;

#[derive(Clone, Copy, PartialEq)]
enum SKind {
    Vol,
    Music,
    Sfx,
    Fov,
    Sens,
}

impl SKind {
    fn range(self) -> (f32, f32) {
        match self {
            SKind::Fov => (70.0, 110.0),
            SKind::Sens => (0.3, 3.0),
            _ => (0.0, 1.0),
        }
    }
    fn get(self, s: &Settings) -> f32 {
        match self {
            SKind::Vol => s.vol,
            SKind::Music => s.music,
            SKind::Sfx => s.sfx,
            SKind::Fov => s.fov,
            SKind::Sens => s.sens,
        }
    }
    fn set(self, s: &mut Settings, v: f32) {
        match self {
            SKind::Vol => s.vol = (v * 20.0).round() / 20.0,
            SKind::Music => s.music = (v * 20.0).round() / 20.0,
            SKind::Sfx => s.sfx = (v * 20.0).round() / 20.0,
            SKind::Fov => s.fov = v.round(),
            SKind::Sens => s.sens = (v * 20.0).round() / 20.0,
        }
    }
    fn text(self, s: &Settings) -> String {
        match self {
            SKind::Fov => format!("{}°", s.fov.round()),
            SKind::Sens => format!("{:.2}", s.sens),
            k => format!("{} %", (k.get(s) * 100.0).round()),
        }
    }
}

#[derive(Component)]
struct Track(SKind);
#[derive(Component)]
struct Fill(SKind);
#[derive(Component)]
struct ValText(SKind);
#[derive(Component, Clone, PartialEq)]
enum SBtn {
    Nick,
    Qual(&'static str),
    Bind(Act),
    Back,
    Reset,
}
#[derive(Component)]
struct BindLabel(Act);
#[derive(Component)]
struct QualDesc;
#[derive(Component)]
struct NickText;
/// Saisie du pseudo en cours.
#[derive(Resource, Default)]
pub struct NickEdit(pub bool);

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsOpen>()
            .init_resource::<Rebinding>()
            .init_resource::<Layout>()
            .init_resource::<NickEdit>()
            .add_systems(Update, (learn_layout, toggle_screen, sliders, buttons, rebind, refresh, apply_quality, open_for_test, nick_input));
    }
}

fn learn_layout(mut ev: EventReader<KeyboardInput>, mut layout: ResMut<Layout>) {
    for e in ev.read() {
        if let Key::Character(c) = &e.logical_key {
            let s = c.to_uppercase();
            if s.chars().count() == 1 && layout.0.get(&e.key_code) != Some(&s) {
                layout.0.insert(e.key_code, s);
            }
        }
    }
}

fn row(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, inner: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(14.0), ..default() }).with_children(|r| {
        r.spawn((Node { width: Val::Px(170.0), ..default() }, Text::new(label.to_uppercase()), tf(&f.display, 11.0), TextColor(hex(ASH))));
        inner(r);
    });
}

fn toggle_screen(mut commands: Commands, open: Res<SettingsOpen>, q: Query<Entity, With<SettingsRoot>>, fonts: Option<Res<Fonts>>, imgs: Option<Res<UiImages>>, set: Res<Settings>) {
    let have = !q.is_empty();
    if open.0 == have {
        return;
    }
    if !open.0 {
        for e in &q {
            commands.entity(e).despawn();
        }
        set.save();
        return;
    }
    let (Some(f), Some(imgs)) = (fonts, imgs) else { return };
    let f = f.clone();
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), padding: UiRect::axes(Val::Px(16.0), Val::Px(20.0)), align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(15.0 / 255.0, 11.0 / 255.0, 18.0 / 255.0, 0.93)),
            GlobalZIndex(30),
            SettingsRoot,
        ))
        .with_children(|s| {
            s.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, ImageNode::new(imgs.grad.clone())));
            s.spawn(Node { width: Val::Px(700.0), max_width: Val::Percent(100.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(11.0), margin: UiRect::left(Val::Vw(5.0)), ..default() }).with_children(|c| {
                c.spawn((Text::new("SON, VUE ET TOUCHES"), tf(&f.display, 12.0), TextColor(hex(EMBER))));
                c.spawn((Text::new("RÉGLAGES"), tf(&f.display, 64.0), TextColor(hex(GOLD))));
                row(c, &f, "Pseudo", |r| {
                    r.spawn((Button, Node { width: Val::Px(300.0), padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)), border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(Color::NONE), BorderColor(line()), SBtn::Nick))
                        .with_children(|t| {
                            t.spawn((Text::new(""), tf(&f.display, 16.0), TextColor(hex(BONE)), NickText));
                        });
                    r.spawn((Text::new("Clique pour le changer"), tf(&f.body, 12.0), TextColor(hex(ASH))));
                });
                for (k, label) in [(SKind::Vol, "Volume général"), (SKind::Music, "Musique"), (SKind::Sfx, "Effets sonores"), (SKind::Fov, "Champ de vision")] {
                    slider_row(c, &f, k, label);
                }
                row(c, &f, "Qualité graphique", |r| {
                    r.spawn((Node { border: UiRect::all(Val::Px(1.0)), ..default() }, BorderColor(line()))).with_children(|seg| {
                        for (q, n) in [("low", "Basse"), ("medium", "Moyenne"), ("high", "Haute")] {
                            seg.spawn((Button, Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)), border: UiRect::left(Val::Px(1.0)), ..default() }, BackgroundColor(Color::NONE), BorderColor(line()), SBtn::Qual(q)))
                                .with_children(|t| {
                                    t.spawn((Text::new(n), tf(&f.display, 15.0), TextColor(hex(ASH))));
                                });
                        }
                    });
                });
                c.spawn((Text::new(""), tf(&f.body, 13.0), TextColor(hex(ASH)), QualDesc));
                slider_row(c, &f, SKind::Sens, "Sensibilité souris");
                c.spawn((Text::new("TOUCHES"), tf(&f.display, 13.0), TextColor(hex(GOLD)), Node { margin: UiRect::top(Val::Px(6.0)), ..default() }));
                c.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(10.0), row_gap: Val::Px(6.0), ..default() }).with_children(|g| {
                    for (a, _, label) in ACTS {
                        g.spawn(Node { width: Val::Px(220.0), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                            r.spawn((Text::new(label), tf(&f.body, 14.0), TextColor(hex(BONE))));
                            r.spawn((Button, Node { min_width: Val::Px(70.0), padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), justify_content: JustifyContent::Center, ..default() }, BackgroundColor(Color::NONE), BorderColor(line()), SBtn::Bind(a)))
                                .with_children(|t| {
                                    t.spawn((Text::new(""), tf(&f.display, 13.0), TextColor(hex(BONE)), BindLabel(a)));
                                });
                        });
                    }
                });
                c.spawn((Text::new("Clique sur une touche puis appuie sur la nouvelle (Échap pour annuler). Clic gauche : tirer. Clic droit : viser avec le sniper. Molette : changer d’arme. Les flèches déplacent aussi."), tf(&f.body, 13.0), TextColor(hex(ASH))));
                c.spawn(Node { column_gap: Val::Px(12.0), ..default() }).with_children(|b| {
                    b.spawn((Button, Node { padding: UiRect::new(Val::Px(24.0), Val::Px(30.0), Val::Px(13.0), Val::Px(13.0)), ..default() }, BackgroundColor(hex(EMBER)), SBtn::Back)).with_children(|t| {
                        t.spawn((Text::new("RETOUR"), tf(&f.display, 15.0), TextColor(hex(INK))));
                    });
                    b.spawn((Button, Node { padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)), border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(Color::NONE), BorderColor(line()), SBtn::Reset)).with_children(|t| {
                        t.spawn((Text::new("TOUCHES PAR DÉFAUT"), tf(&f.display, 14.0), TextColor(hex(BONE))));
                    });
                });
            });
        });
}

fn slider_row(c: &mut ChildSpawnerCommands, f: &Fonts, k: SKind, label: &str) {
    row(c, f, label, |r| {
        r.spawn((Button, Node { width: Val::Px(300.0), height: Val::Px(22.0), align_items: AlignItems::Center, ..default() }, RelativeCursorPosition::default(), Track(k))).with_children(|t| {
            t.spawn((Node { width: Val::Percent(100.0), height: Val::Px(6.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)))).with_children(|bar| {
                bar.spawn((Node { width: Val::Percent(50.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(hex(EMBER)), Fill(k)));
            });
        });
        r.spawn((Node { width: Val::Px(60.0), ..default() }, Text::new(""), tf(&f.display, 14.0), TextColor(hex(BONE)), ValText(k)));
    });
}

fn sliders(q: Query<(&Interaction, &RelativeCursorPosition, &Track)>, mut set: ResMut<Settings>) {
    for (i, rc, t) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        let Some(n) = rc.normalized else { continue };
        let (a, b) = t.0.range();
        let v = a + (b - a) * n.x.clamp(0.0, 1.0);
        if (t.0.get(&set) - v).abs() > 1e-4 {
            t.0.set(&mut set, v);
        }
    }
}

fn buttons(q: Query<(&Interaction, &SBtn), Changed<Interaction>>, mut set: ResMut<Settings>, mut open: ResMut<SettingsOpen>, mut rb: ResMut<Rebinding>) {
    for (i, b) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        crate::sound::play("hit", 0.5);
        match b {
            SBtn::Nick => {}
            SBtn::Qual(q) => set.quality = q.to_string(),
            SBtn::Bind(a) => rb.0 = Some(*a),
            SBtn::Back => {
                rb.0 = None;
                open.0 = false;
            }
            SBtn::Reset => set.binds = default_binds(),
        }
    }
}

fn rebind(mut rb: ResMut<Rebinding>, keys: Res<ButtonInput<KeyCode>>, mut set: ResMut<Settings>, mut open: ResMut<SettingsOpen>, mut skip: Local<bool>) {
    if !open.0 {
        rb.0 = None;
        return;
    }
    let Some(a) = rb.0 else {
        if keys.just_pressed(KeyCode::Escape) && !*skip {
            open.0 = false;
        }
        *skip = false;
        return;
    };
    for k in keys.get_just_pressed() {
        if *k == KeyCode::Escape {
            rb.0 = None;
            *skip = true;
            return;
        }
        if key_name(*k).is_some() {
            // une touche ne sert qu'à une action : on échange si elle était déjà prise
            let old = set.key(a);
            if let Some((other, _)) = set.binds.iter().find(|(o, kk)| **kk == *k && **o != a).map(|(o, kk)| (*o, *kk)) {
                set.binds.insert(other, old);
            }
            set.binds.insert(a, *k);
            rb.0 = None;
            return;
        }
    }
}

#[allow(clippy::type_complexity)]
fn refresh(
    open: Res<SettingsOpen>,
    set: Res<Settings>,
    rb: Res<Rebinding>,
    layout: Res<Layout>,
    mut fills: Query<(&mut Node, &Fill)>,
    mut vals: Query<(&mut Text, &ValText), (Without<BindLabel>, Without<QualDesc>)>,
    mut binds: Query<(&mut Text, &BindLabel), (Without<ValText>, Without<QualDesc>)>,
    mut desc: Query<&mut Text, (With<QualDesc>, Without<ValText>, Without<BindLabel>)>,
    btns: Query<(&SBtn, &Interaction, &Children, Entity)>,
    mut bg: Query<(&mut BackgroundColor, &mut BorderColor)>,
    mut colors: Query<&mut TextColor>,
) {
    if !open.0 {
        return;
    }
    for (mut n, f) in &mut fills {
        let (a, b) = f.0.range();
        n.width = Val::Percent((f.0.get(&set) - a) / (b - a) * 100.0);
    }
    for (mut t, v) in &mut vals {
        let s = v.0.text(&set);
        if t.0 != s {
            t.0 = s;
        }
    }
    for (mut t, b) in &mut binds {
        let s = if rb.0 == Some(b.0) { "…".to_string() } else { key_label(&layout, set.key(b.0)) };
        if t.0 != s {
            t.0 = s;
        }
    }
    if let Ok(mut t) = desc.single_mut() {
        let s = match set.quality.as_str() {
            "low" => "Basse : le plus fluide, sans halo lumineux ni ombres. Pour les ordinateurs modestes.",
            "high" => "Haute : tout, avec des ombres plus fines. Pour les ordinateurs puissants.",
            _ => "Moyenne : halo lumineux, ombres et couleurs cinéma.",
        };
        if t.0 != s {
            t.0 = s.into();
        }
    }
    for (b, i, kids, e) in &btns {
        let hover = *i == Interaction::Hovered;
        match b {
            SBtn::Nick => {
                if let Ok((_, mut bc)) = bg.get_mut(e) {
                    bc.0 = if hover { hex(BONE) } else { hex(GOLD).with_alpha(0.6) };
                }
            }
            SBtn::Qual(q) => {
                let sel = *q == set.quality;
                if let Ok((mut c, _)) = bg.get_mut(e) {
                    c.0 = if sel { hex(EMBER) } else if hover { Color::srgba(1.0, 1.0, 1.0, 0.06) } else { Color::NONE };
                }
                for k in kids.iter() {
                    if let Ok(mut c) = colors.get_mut(k) {
                        c.0 = if sel { hex(INK) } else { hex(ASH) };
                    }
                }
            }
            SBtn::Bind(a) => {
                if let Ok((_, mut bc)) = bg.get_mut(e) {
                    bc.0 = if rb.0 == Some(*a) { hex(GOLD) } else if hover { hex(BONE) } else { line() };
                }
            }
            SBtn::Back => {
                if let Ok((mut c, _)) = bg.get_mut(e) {
                    c.0 = if hover { hex(0xff8045) } else { hex(EMBER) };
                }
            }
            SBtn::Reset => {
                if let Ok((_, mut bc)) = bg.get_mut(e) {
                    bc.0 = if hover { hex(BONE) } else { line() };
                }
            }
        }
    }
}

/// Qualité graphique : halo lumineux, anticrénelage et finesse des ombres.
fn apply_quality(
    mut commands: Commands,
    set: Res<Settings>,
    mut last: Local<String>,
    cams: Query<Entity, With<MainCamera>>,
    mut suns: Query<&mut DirectionalLight, With<Sun>>,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    added: Query<(), Added<Sun>>,
) {
    let q = set.quality.clone();
    if *last == q && added.is_empty() {
        return;
    }
    *last = q.clone();
    let low = q == "low";
    for e in &cams {
        if low {
            commands.entity(e).remove::<Bloom>().insert(Msaa::Off);
        } else {
            commands.entity(e).insert((
                Bloom { intensity: 0.1, prefilter: BloomPrefilter { threshold: 0.3, threshold_softness: 0.3 }, composite_mode: BloomCompositeMode::Additive, ..Bloom::NATURAL },
                Msaa::Sample4,
            ));
        }
    }
    for mut s in &mut suns {
        s.shadows_enabled = !low;
    }
    let size = if q == "high" { 4096 } else { 2048 };
    if shadow_map.size != size {
        shadow_map.size = size;
    }
}

fn open_for_test(mut open: ResMut<SettingsOpen>, time: Res<Time>, mut done: Local<bool>) {
    if !*done && std::env::var_os("BRASIER_OPEN_SETTINGS").is_some() && time.elapsed_secs() > 2.0 {
        *done = true;
        open.0 = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sauvegarde_et_relecture() {
        let dir = std::env::temp_dir().join(format!("brasier-test-{}", std::process::id()));
        std::env::set_var("BRASIER_INSTALL_DIR", &dir);
        let mut s = Settings::default();
        s.fov = 95.0;
        s.sens = 1.65;
        s.music = 0.2;
        s.quality = "high".into();
        s.ch = Ch::Ninja;
        s.binds.insert(Act::Jump, KeyCode::KeyC);
        s.save();
        let l = Settings::load();
        assert_eq!(l.fov, 95.0);
        assert!((l.sens - 1.65).abs() < 1e-4);
        assert!((l.music - 0.2).abs() < 1e-4);
        assert_eq!(l.quality, "high");
        assert_eq!(l.ch, Ch::Ninja);
        assert_eq!(l.key(Act::Jump), KeyCode::KeyC);
        assert_eq!(l.key(Act::Fwd), KeyCode::KeyW);
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Saisie du pseudo au clavier (clic sur le champ, Entrée pour valider).
#[allow(clippy::too_many_arguments)]
fn nick_input(
    mut ev: EventReader<KeyboardInput>,
    mut edit: ResMut<NickEdit>,
    mut set: ResMut<Settings>,
    open: Res<SettingsOpen>,
    btns: Query<(&Interaction, &SBtn), Changed<Interaction>>,
    mut text: Query<&mut Text, With<NickText>>,
    time: Res<Time>,
) {
    if !open.0 {
        if edit.0 {
            edit.0 = false;
            set.nick = clean_nick(&set.nick);
            if set.nick.is_empty() {
                set.nick = default_nick();
            }
        }
        ev.clear();
        return;
    }
    for (i, b) in &btns {
        if *i == Interaction::Pressed {
            edit.0 = *b == SBtn::Nick;
        }
    }
    for e in ev.read() {
        if !edit.0 || !e.state.is_pressed() {
            continue;
        }
        match &e.logical_key {
            Key::Backspace => {
                set.nick.pop();
            }
            Key::Enter | Key::Escape => {
                edit.0 = false;
                set.nick = clean_nick(&set.nick);
                if set.nick.is_empty() {
                    set.nick = default_nick();
                }
            }
            Key::Space if set.nick.chars().count() < 16 => set.nick.push(' '),
            Key::Character(c) => {
                for ch in c.chars() {
                    if set.nick.chars().count() < 16 && (ch.is_alphanumeric() || "-_'.".contains(ch)) {
                        set.nick.push(ch);
                    }
                }
            }
            _ => {}
        }
    }
    let blink = edit.0 && (time.elapsed_secs() * 2.0) as i32 % 2 == 0;
    let s = format!("{}{}", set.nick, if blink { "_" } else { "" });
    for mut t in &mut text {
        if t.0 != s {
            t.0 = s.clone();
        }
    }
}
