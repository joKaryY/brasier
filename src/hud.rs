//! Interface en jeu, disposée comme celle du jeu web.

use crate::assets::Fonts;
use crate::data::{hex, rules};
use crate::game::{Game, P, W};
use crate::play::{Paused, Screen};
use crate::stage::MainCamera;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const INK: u32 = 0x0f0b12;
pub const EMBER: u32 = 0xff6a2b;
pub const GOLD: u32 = 0xffc46b;
pub const CYAN: u32 = 0x3fe0ff;
pub const FOE: u32 = 0xff3d6a;
pub const HEAL: u32 = 0x5dff9a;
pub const BONE: u32 = 0xf4eae0;
pub const ASH: u32 = 0xa8989f;

pub fn panel() -> Color {
    Color::srgba(18.0 / 255.0, 12.0 / 255.0, 20.0 / 255.0, 0.82)
}
pub fn line() -> Color {
    Color::srgba(244.0 / 255.0, 234.0 / 255.0, 224.0 / 255.0, 0.16)
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, make_images)
            .add_systems(OnEnter(Screen::Playing), spawn_hud)
            .add_systems(OnExit(Screen::Playing), despawn_hud)
            .add_systems(Update, (update_hud, dmg_numbers, nameplates, obj_markers).run_if(in_state(Screen::Playing).and(resource_exists::<Game>)));
    }
}

#[derive(Resource, Clone)]
pub struct UiImages {
    pub edge: Handle<Image>,
    pub scope: Handle<Image>,
    pub grad: Handle<Image>,
}

fn img(w: u32, h: u32, f: impl Fn(f32, f32) -> [u8; 4]) -> Image {
    let mut d = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            d.extend_from_slice(&f((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32));
        }
    }
    Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, d, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

fn make_images(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // bord d'écran (vignette, effets de bouclier, d'invisibilité…)
    let edge = images.add(img(256, 256, |u, v| {
        let d = (((u - 0.5) * 2.0).powi(2) + ((v - 0.5) * 2.0).powi(2)).sqrt() / std::f32::consts::SQRT_2;
        let a = ((d - 0.45) / 0.55).clamp(0.0, 1.0);
        [255, 255, 255, (a * a * 255.0) as u8]
    }));
    // lunette du sniper : noir autour d'un cercle
    let scope = images.add(img(512, 512, |u, v| {
        let d = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt();
        let a = ((d - 0.31) / 0.004).clamp(0.0, 1.0) * 0.92;
        [0, 0, 0, (a * 255.0) as u8]
    }));
    // dégradé des écrans de menu (sombre à gauche, transparent à droite)
    let grad = images.add(img(256, 4, |u, _| {
        let a = if u < 0.46 { 0.95 + (0.76 - 0.95) * u / 0.46 } else if u < 0.82 { 0.76 + (0.12 - 0.76) * (u - 0.46) / 0.36 } else { 0.12 };
        [15, 11, 18, (a * 255.0) as u8]
    }));
    commands.insert_resource(UiImages { edge, scope, grad });
}

#[derive(Component)]
struct HudRoot;
#[derive(Component, Clone, Copy, PartialEq)]
enum T {
    TopL,
    TopC,
    TopR,
    TopSub,
    HpNum,
    CharLbl,
    Pills,
    AmmoNum,
    AmmoMax,
    AmmoHint,
    Slots,
    Banner1,
    Banner2,
    Toast,
    Feed,
    AbTime(u8),
    AbKey(u8),
    AbName(u8),
    Hitmark,
    Spec,
}
#[derive(Component)]
struct HpBar;
#[derive(Component)]
struct AbCd(u8);
#[derive(Component)]
struct AbIcon(u8);
#[derive(Component)]
struct ScopeRoot;
#[derive(Component)]
struct AbBox(u8);
#[derive(Component, Clone, Copy)]
enum Overlay {
    Vign,
    Shield,
    Invis,
    Slow,
    Dash,
    Scope,
}
#[derive(Component)]
struct CrossArm(u8);
#[derive(Component)]
struct CrossRoot;

#[derive(Component)]
pub struct DmgNum {
    pub pos: Vec3,
    pub t: f32,
    pub amt: i32,
    pub head: bool,
}
#[derive(Component)]
struct DmgText(Entity);
#[derive(Component)]
struct Plate(usize);
#[derive(Component)]
struct PlateBar(usize);

pub fn tf(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont { font: font.clone(), font_size: size, ..default() }
}

fn abs() -> Node {
    Node { position_type: PositionType::Absolute, ..default() }
}

fn spawn_hud(mut commands: Commands, fonts: Res<Fonts>, imgs: Res<UiImages>, server: Res<AssetServer>) {
    let d = fonts.display.clone();
    let b = fonts.body.clone();
    let root = commands
        .spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, Pickable::IGNORE, HudRoot))
        .id();
    let full = || Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    commands.entity(root).with_children(|r| {
        // vignette d'étalonnage permanente (comme le shader web)
        r.spawn((full(), ImageNode::new(imgs.edge.clone()).with_color(Color::srgba(0.0, 0.0, 0.0, 0.32))));
        for (o, c) in [(Overlay::Vign, 0xff1e3c), (Overlay::Shield, CYAN), (Overlay::Invis, 0xb48cff), (Overlay::Slow, 0xaae6ff), (Overlay::Dash, 0xffffff)] {
            r.spawn((full(), ImageNode::new(imgs.edge.clone()).with_color(hex(c).with_alpha(0.0)), o));
        }
        // lunette
        r.spawn((full(), Visibility::Hidden, ScopeRoot)).with_children(|s| {
            s.spawn(Node { flex_grow: 1.0, height: Val::Percent(100.0), ..default() }).insert(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.92)));
            s.spawn((Node { width: Val::Vh(100.0), height: Val::Vh(100.0), ..default() }, ImageNode::new(imgs.scope.clone()))).with_children(|c| {
                c.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(18.0), width: Val::Px(2.0), height: Val::Percent(64.0), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85))));
                c.spawn((Node { position_type: PositionType::Absolute, top: Val::Percent(50.0), left: Val::Percent(19.0), width: Val::Percent(62.0), height: Val::Px(2.0), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85))));
                c.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: Val::Px(6.0), height: Val::Px(6.0), margin: UiRect::new(Val::Px(-3.0), Val::ZERO, Val::Px(-3.0), Val::ZERO), ..default() }, BackgroundColor(hex(FOE)), BorderRadius::MAX));
            });
            s.spawn(Node { flex_grow: 1.0, height: Val::Percent(100.0), ..default() }).insert(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.92)));
        });
        // viseur
        r.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: Val::Px(0.0), height: Val::Px(0.0), ..default() }, CrossRoot)).with_children(|c| {
            for i in 0..4u8 {
                let (w, h) = if i < 2 { (2.0, 8.0) } else { (8.0, 2.0) };
                c.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(w), height: Val::Px(h), ..default() }, BackgroundColor(hex(BONE)), CrossArm(i)));
            }
            c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(-1.0), top: Val::Px(-1.0), width: Val::Px(2.0), height: Val::Px(2.0), ..default() }, BackgroundColor(hex(EMBER))));
            c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(-14.0), top: Val::Px(-24.0), ..default() }, Text::new("×"), tf(&b, 40.0), TextColor(Color::WHITE.with_alpha(0.0)), T::Hitmark));
        });
        // haut : score
        r.spawn(Node { position_type: PositionType::Absolute, top: Val::Px(14.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: Val::Px(16.0), ..default() }).with_children(|t| {
            t.spawn((Node { width: Val::Px(220.0), justify_content: JustifyContent::FlexEnd, ..default() },)).with_children(|x| {
                x.spawn((Text::new(""), tf(&d, 13.0), TextColor(hex(CYAN)), T::TopL));
            });
            t.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(6.0), Val::Px(5.0)), min_width: Val::Px(110.0), border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(panel()), BorderColor(line())))
                .with_children(|x| {
                    x.spawn((Text::new("0"), tf(&d, 28.0), TextColor(hex(BONE)), T::TopC));
                    x.spawn((Text::new(""), tf(&d, 10.0), TextColor(hex(ASH)), T::TopSub));
                });
            t.spawn((Node { width: Val::Px(220.0), ..default() },)).with_children(|x| {
                x.spawn((Text::new(""), tf(&d, 13.0), TextColor(hex(FOE)), T::TopR));
            });
        });
        // fil des éliminations
        r.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(18.0), top: Val::Px(16.0), ..default() }, Text::new(""), tf(&b, 14.0), TextColor(hex(BONE)), TextLayout::new_with_justify(JustifyText::Right), T::Feed));
        // vie
        r.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(26.0), bottom: Val::Px(24.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }).with_children(|h| {
            h.spawn((Text::new(""), tf(&d, 11.0), TextColor(hex(0xaee8ff)), T::Pills));
            h.spawn((Text::new("Santé"), tf(&d, 11.0), TextColor(hex(ASH)), T::CharLbl));
            h.spawn(Node { align_items: AlignItems::FlexEnd, column_gap: Val::Px(12.0), ..default() }).with_children(|row| {
                row.spawn((Text::new("100"), tf(&d, 54.0), TextColor(hex(BONE)), T::HpNum));
                row.spawn((Node { width: Val::Px(210.0), height: Val::Px(12.0), margin: UiRect::bottom(Val::Px(10.0)), border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)), BorderColor(line())))
                    .with_children(|bar| {
                        bar.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(hex(BONE)), HpBar));
                    });
            });
        });
        // munitions
        r.spawn(Node { position_type: PositionType::Absolute, right: Val::Px(26.0), bottom: Val::Px(24.0), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, ..default() }).with_children(|a| {
            a.spawn((Text::new(""), tf(&d, 11.0), TextColor(hex(ASH)), Node { margin: UiRect::bottom(Val::Px(10.0)), ..default() }, T::Slots));
            a.spawn(Node { align_items: AlignItems::FlexEnd, ..default() }).with_children(|row| {
                row.spawn((Text::new("12"), tf(&d, 54.0), TextColor(hex(BONE)), T::AmmoNum));
                row.spawn((Text::new("/ 12"), tf(&d, 20.0), TextColor(hex(ASH)), Node { margin: UiRect::new(Val::Px(6.0), Val::ZERO, Val::ZERO, Val::Px(6.0)), ..default() }, T::AmmoMax));
            });
            a.spawn((Text::new(""), tf(&d, 11.0), TextColor(hex(ASH)), Node { margin: UiRect::top(Val::Px(8.0)), ..default() }, T::AmmoHint));
        });
        // pouvoirs
        r.spawn(Node { position_type: PositionType::Absolute, bottom: Val::Px(38.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::FlexEnd, column_gap: Val::Px(10.0), ..default() }).with_children(|ab| {
            for i in 0..5u8 {
                let ult = i == 2;
                let s = if ult { 72.0 } else { 60.0 };
                ab.spawn((
                    Node { width: Val::Px(s), height: Val::Px(s), border: UiRect::all(Val::Px(if ult { 3.0 } else { 1.0 })), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    BackgroundColor(panel()),
                    BorderColor(line()),
                    if ult { BorderRadius::MAX } else { BorderRadius::ZERO },
                    AbBox(i),
                ))
                .with_children(|bx| {
                    let isz = if ult { 30.0 } else { 26.0 };
                    bx.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(isz), height: Val::Px(isz), ..default() }, ImageNode::new(server.load(crate::assets::path(&format!("icons/{}.png", ["dash", "abil_pyro", "ult_pyro", "shield", "melee"][i as usize])))).with_color(hex(GOLD)), AbIcon(i)));
                    if !ult {
                        bx.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(0.0), ..default() }, BackgroundColor(Color::srgba(0.03, 0.02, 0.04, 0.78)), AbCd(i)));
                    }
                    bx.spawn((Text::new(""), tf(&d, 19.0), TextColor(hex(BONE)), T::AbTime(i)));
                    bx.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(4.0), top: Val::Px(2.0), ..default() }, Text::new(""), tf(&d, 10.0), TextColor(hex(BONE)), T::AbKey(i)));
                    bx.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(s + 5.0), ..default() }, Text::new(""), tf(&d, 10.0), TextColor(hex(ASH)), TextLayout::new_with_justify(JustifyText::Center), T::AbName(i)));
                });
            }
        });
        // bannière et message
        r.spawn(Node { position_type: PositionType::Absolute, top: Val::Percent(28.0), width: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|bn| {
            bn.spawn((Text::new(""), tf(&d, 60.0), TextColor(hex(BONE)), T::Banner1));
            bn.spawn((Text::new(""), tf(&b, 17.0), TextColor(hex(BONE).with_alpha(0.88)), T::Banner2));
        });
        r.spawn(Node { position_type: PositionType::Absolute, top: Val::Percent(62.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() }).with_children(|tt| {
            tt.spawn((Text::new(""), tf(&d, 14.0), TextColor(hex(GOLD)), T::Toast));
        });
        r.spawn(Node { position_type: PositionType::Absolute, bottom: Val::Px(140.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() }).with_children(|tt| {
            tt.spawn((Text::new(""), tf(&d, 13.0), TextColor(hex(ASH)), T::Spec));
        });
    });
    let _ = abs;
}

fn despawn_hud(mut commands: Commands, q: Query<Entity, With<HudRoot>>, n: Query<Entity, Or<(With<DmgText>, With<Plate>)>>) {
    for e in q.iter().chain(n.iter()) {
        commands.entity(e).despawn();
    }
}

fn top_texts(g: &Game) -> (String, String, String, String) {
    let p = &g.f[P];
    if g.m.training {
        let acc = if p.shots > 0 { p.hits * 100 / p.shots } else { 0 };
        let sub = if g.m.freeze_t > 0.0 { "PRÊT…".to_string() } else if g.m.train.inf { "TEMPS ILLIMITÉ · ÉCHAP POUR FINIR".into() } else { format!("TEMPS {} S", g.m.train.t.max(0.0).ceil()) };
        return (format!("CIBLES {}", g.m.train.hits), g.m.train.score.to_string(), format!("PRÉCISION {acc} %"), sub);
    }
    if g.m.ctf {
        let me = p.team.max(0) as usize;
        return ("TON ÉQUIPE".into(), format!("{} — {}", g.m.caps[me], g.m.caps[1 - me]), "ADVERSAIRES".into(), format!("CAPTURES · OBJECTIF {}", g.m.win));
    }
    if g.m.koth {
        let h = &g.m.hill;
        let l = if h.contested {
            "COLLINE DISPUTÉE".to_string()
        } else {
            match h.owner {
                Some(P) => "TU TIENS LA COLLINE".into(),
                Some(o) => format!("COLLINE À {}", g.f[o].name.to_uppercase()),
                None => "COLLINE LIBRE".into(),
            }
        };
        let lead = (0..g.f.len()).max_by(|a, b| g.m.kp[*a].total_cmp(&g.m.kp[*b])).unwrap_or(P);
        let r = if lead != P && g.hill_points(lead) > g.hill_points(P) { format!("EN TÊTE : {} {}", g.f[lead].name.to_uppercase(), g.hill_points(lead)) } else { "TU MÈNES".into() };
        return (l, g.hill_points(P).to_string(), r, format!("POINTS · OBJECTIF {} · DÉPLACEMENT {} S", g.m.win, h.t.ceil()));
    }
    if g.m.gun {
        let lvl = (p.kills as usize).min(5);
        let lead = (0..g.f.len()).max_by_key(|&i| g.f[i].kills).unwrap_or(P);
        let r = if lead != P && g.f[lead].kills > p.kills { format!("EN TÊTE : {} ({}/6)", g.f[lead].name.to_uppercase(), (g.f[lead].kills + 1).min(6)) } else { "TU MÈNES".into() };
        return (format!("ARME {}/6", lvl + 1), crate::modes::GUNSEQ[lvl].def().name.to_uppercase(), r, "UNE ÉLIMINATION = ARME SUIVANTE".into());
    }
    if g.m.teams {
        let me = g.f[P].team;
        return ("TON ÉQUIPE".into(), format!("{} — {}", g.team_score(me), g.team_score(1 - me)), "ADVERSAIRES".into(), format!("OBJECTIF {}", g.m.win));
    }
    if g.m.rounds {
        let best = (1..g.f.len()).map(|i| g.score_of(i)).max().unwrap_or(0);
        let r = if g.f.len() == 2 { g.f[1].name.to_uppercase() } else { format!("EN VIE : {}", g.f.iter().filter(|f| !f.dead).count()) };
        return ("TOI".into(), format!("{} — {}", g.score_of(P), best), r, format!("MANCHE {} · PREMIER À {}", g.m.round, g.m.win));
    }
    let mut idx: Vec<usize> = (0..g.f.len()).collect();
    idx.sort_by(|a, b| g.f[*b].kills.cmp(&g.f[*a].kills));
    let place = idx.iter().position(|&i| i == P).unwrap_or(0) + 1;
    let lead = idx[0];
    let r = if lead != P && g.f[lead].kills > g.f[P].kills { format!("EN TÊTE : {} {}", g.f[lead].name.to_uppercase(), g.f[lead].kills) } else { "TU MÈNES".into() };
    (format!("{}{} SUR {}", place, if place == 1 { "ER" } else { "E" }, g.f.len()), g.f[P].kills.to_string(), r, format!("ÉLIMINATIONS · OBJECTIF {}", g.m.win))
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update_hud(
    time: Res<Time>,
    g: Res<Game>,
    paused: Res<Paused>,
    mut texts: Query<(&mut Text, &T, &mut TextColor)>,
    mut hp_bar: Query<(&mut Node, &mut BackgroundColor), (With<HpBar>, Without<AbCd>, Without<CrossArm>, Without<AbBox>)>,
    mut cds: Query<(&mut Node, &AbCd), (Without<HpBar>, Without<CrossArm>)>,
    mut boxes: Query<(&AbBox, &mut BorderColor, &mut BackgroundColor), Without<HpBar>>,
    mut overlays: Query<(&Overlay, &mut ImageNode, &mut Visibility)>,
    mut arms: Query<(&mut Node, &CrossArm), (Without<HpBar>, Without<AbCd>)>,
    mut cross_vis: Query<&mut Visibility, (With<CrossRoot>, Without<Overlay>, Without<ScopeRoot>)>,
    mut scope: Query<&mut Visibility, (With<ScopeRoot>, Without<Overlay>, Without<CrossRoot>)>,
    mut icons: Query<(&AbIcon, &mut ImageNode), Without<Overlay>>,
    server: Res<AssetServer>,
    mut icon_ch: Local<Option<(crate::game::Ch, crate::game::Ch)>>,
    set: Res<crate::play::Settings>,
    layout: Res<crate::settings::Layout>,
) {
    let p = &g.f[P];
    let now = time.elapsed_secs();
    let c = rules().cfg;
    let cd = p.ch.def();
    let (tl, tc, tr, ts) = top_texts(&g);
    let wd = p.weapon.def();
    let (ammo, max, hint) = match p.weapon {
        W::Pistol => (p.ammo, format!("/ {}", wd.mag), if p.reload_t > 0.0 { "RECHARGEMENT…".to_string() } else if p.ammo <= 3 { "R · RECHARGER".into() } else { "PISTOLET".into() }),
        W::Shotgun => (p.s_mag, format!("/ {}", p.s_ammo), if p.s_reload { "RECHARGEMENT…".into() } else if p.s_mag < wd.tube && p.s_ammo > 0 { "R · RECHARGER".into() } else { format!("FUSIL À POMPE · RÉSERVE {}", p.s_ammo) }),
        _ => (p.s_ammo, format!("/ {}", wd.ammo), format!("{}{}", wd.name.to_uppercase(), if p.weapon == W::Sniper { " · CLIC DROIT POUR VISER" } else { "" })),
    };
    let slots = match p.special {
        Some(s) => format!("{}1 PISTOLET{}     {}2 {} ({}){}", if p.weapon == W::Pistol { "[ " } else { "" }, if p.weapon == W::Pistol { " ]" } else { "" }, if p.weapon != W::Pistol { "[ " } else { "" }, s.def().name.to_uppercase(), if s == W::Shotgun { p.s_mag + p.s_ammo } else { p.s_ammo }, if p.weapon != W::Pistol { " ]" } else { "" }),
        None => "[ 1 PISTOLET ]".into(),
    };
    let mut pills = vec![];
    if p.slow_t > 0.0 {
        pills.push("RALENTI".to_string());
    }
    if p.invis_t > 0.0 {
        pills.push(format!("INVISIBLE {} S", p.invis_t.ceil()));
    }
    if p.bliz_t > 0.0 {
        pills.push(format!("BLIZZARD {} S", p.bliz_t.ceil()));
    }
    if g.m.zone && !p.dead && Vec2::new(p.pos.x, p.pos.z).length() > g.m.zone_r {
        pills.push("HORS ZONE".into());
    }
    let feed: Vec<String> = g
        .hud
        .feed
        .iter()
        .map(|it| match &it.text {
            Some(t) => t.clone(),
            None => format!("{}  {}  {}", it.k.as_ref().map(|k| k.0.clone()).unwrap_or_default(), it.how.to_uppercase(), it.v.as_ref().map(|v| v.0.clone()).unwrap_or_default()),
        })
        .collect();
    let ab = |i: u8| -> (f32, f32, bool) {
        match i {
            0 => (p.dash_cd, c.dash_cd, p.dash_t > 0.0),
            1 => (p.abil_cd, p.abil.def().abil_cd, false),
            3 => (if p.shield_t > 0.0 { 0.0 } else { p.shield_cd }, c.shield_cd, p.shield_t > 0.0),
            4 => (p.melee_cd, c.melee_cd, false),
            _ => (0.0, 1.0, p.bliz_t > 0.0 || p.invis_t > 0.0),
        }
    };
    let low = p.hp <= p.max_hp * 0.3 && !p.dead;
    let banner_on = g.hud.banner.2 > 0.0;
    let bcol = match g.hud.banner.3 {
        1 => CYAN,
        2 => FOE,
        3 => GOLD,
        _ => BONE,
    };
    for (mut t, k, mut col) in &mut texts {
        let s: String = match *k {
            T::TopL => tl.clone(),
            T::TopC => tc.clone(),
            T::TopR => tr.clone(),
            T::TopSub => ts.clone(),
            T::HpNum => {
                col.0 = if low { hex(FOE).with_alpha(0.75 + 0.25 * (now * 9.0).sin()) } else { hex(BONE) };
                format!("{}", p.hp.ceil() as i32)
            }
            T::CharLbl => format!("{} · SANTÉ", cd.name.to_uppercase()),
            T::Pills => pills.join("   "),
            T::AmmoNum => {
                col.0 = if ammo == 0 { hex(FOE) } else { hex(BONE) };
                ammo.to_string()
            }
            T::AmmoMax => max.clone(),
            T::AmmoHint => hint.clone(),
            T::Slots => slots.clone(),
            T::Banner1 => {
                col.0 = hex(bcol).with_alpha(if banner_on { 1.0 } else { 0.0 });
                g.hud.banner.0.clone()
            }
            T::Banner2 => {
                col.0 = hex(BONE).with_alpha(if banner_on { 0.88 } else { 0.0 });
                g.hud.banner.1.clone()
            }
            T::Toast => {
                col.0 = hex(GOLD).with_alpha((g.hud.toast.1 / 0.3).clamp(0.0, 1.0));
                g.hud.toast.0.to_uppercase()
            }
            T::Feed => feed.join("\n"),
            T::AbTime(i) => {
                if i == 2 {
                    if p.bliz_t > 0.0 || p.invis_t > 0.0 || p.ult >= 100.0 { String::new() } else { format!("{}%", p.ult.floor()) }
                } else {
                    let (v, _, active) = ab(i);
                    if v > 0.05 && !active { if v < 1.0 { format!("{v:.1}") } else { format!("{}", v.ceil()) } } else { String::new() }
                }
            }
            T::AbKey(i) => {
                use crate::settings::Act;
                let a = [Act::Dash, Act::Abil, Act::Ult, Act::Shield, Act::Melee][i as usize];
                crate::settings::key_label(&layout, set.key(a)).to_uppercase()
            }
            T::AbName(i) => match i {
                0 => "RUÉE".into(),
                1 => p.abil.def().abil.to_uppercase(),
                2 => p.ultk.def().ult.to_uppercase(),
                3 => "BOUCLIER".into(),
                _ => "FRAPPE".into(),
            },
            T::Hitmark => {
                col.0 = (if g.hud.hitmark.1 { hex(FOE) } else { Color::WHITE }).with_alpha((g.hud.hitmark.0 / 0.22).clamp(0.0, 1.0));
                continue;
            }
            T::Spec => {
                if g.m.zone {
                    format!("ZONE : {} M{}", g.m.zone_r.round(), if g.m.zone_r < 45.9 && g.m.zone_r > 6.1 { " · ELLE SE RESSERRE" } else { "" })
                } else {
                    String::new()
                }
            }
        };
        if t.0 != s {
            t.0 = s;
        }
    }
    if let Ok((mut n, mut bg)) = hp_bar.single_mut() {
        n.width = Val::Percent((p.hp / p.max_hp).clamp(0.0, 1.0) * 100.0);
        bg.0 = if low { hex(FOE) } else { hex(BONE) };
    }
    for (mut n, i) in &mut cds {
        let (v, total, _) = ab(i.0);
        n.height = Val::Percent((v / total).clamp(0.0, 1.0) * 100.0);
    }
    for (bx, mut bc, mut bg) in &mut boxes {
        if bx.0 == 2 {
            let full = p.ult >= 100.0;
            let active = p.bliz_t > 0.0 || p.invis_t > 0.0;
            bc.0 = if active { hex(CYAN) } else if full { hex(GOLD).with_alpha(0.6 + 0.4 * (now * 6.0).sin().abs()) } else { hex(GOLD).with_alpha(0.15 + 0.6 * p.ult / 100.0) };
            bg.0 = panel();
        } else {
            let (v, _, active) = ab(bx.0);
            bc.0 = if active { hex(CYAN) } else if v <= 0.0 { hex(GOLD).with_alpha(0.6) } else { line() };
        }
    }
    let vign = g.hud.vign.max(if low { 0.35 + (now * 5.0).sin() * 0.1 } else { 0.0 });
    for (o, mut im, mut vis) in &mut overlays {
        match o {
            Overlay::Scope => *vis = if p.zoom { Visibility::Inherited } else { Visibility::Hidden },
            Overlay::Vign => im.color.set_alpha(vign * 0.8),
            Overlay::Shield => im.color.set_alpha(if p.shield_t > 0.0 { 0.5 } else { 0.0 }),
            Overlay::Invis => im.color.set_alpha(if p.invis_t > 0.0 { 0.55 } else { 0.0 }),
            Overlay::Slow => im.color.set_alpha(if p.slow_t > 0.0 { 0.5 } else { 0.0 }),
            Overlay::Dash => im.color.set_alpha(if p.dash_t > 0.0 { 0.25 } else { 0.0 }),
        }
    }
    let gap = 7.0 + Vec2::new(p.vel.x, p.vel.z).length() * 0.9 + if p.on_ground { 0.0 } else { 8.0 } + g.view.recoil * 8.0 + match p.weapon {
        W::Shotgun => 14.0,
        W::Sniper => 10.0,
        _ => 0.0,
    };
    for (mut n, a) in &mut arms {
        match a.0 {
            0 => {
                n.left = Val::Px(-1.0);
                n.top = Val::Px(-8.0 - gap);
            }
            1 => {
                n.left = Val::Px(-1.0);
                n.top = Val::Px(gap);
            }
            2 => {
                n.top = Val::Px(-1.0);
                n.left = Val::Px(-8.0 - gap);
            }
            _ => {
                n.top = Val::Px(-1.0);
                n.left = Val::Px(gap);
            }
        }
    }
    if let Ok(mut v) = scope.single_mut() {
        *v = if p.zoom && std::env::var_os("BR_NOSCOPE").is_none() { Visibility::Inherited } else { Visibility::Hidden };
    }
    let new_ch = *icon_ch != Some((p.abil, p.ultk));
    *icon_ch = Some((p.abil, p.ultk));
    for (ic, mut im) in &mut icons {
        if new_ch && (ic.0 == 1 || ic.0 == 2) {
            let n = if ic.0 == 1 { "abil" } else { "ult" };
            let c = if ic.0 == 1 { p.abil } else { p.ultk };
            im.image = server.load(crate::assets::path(&format!("icons/{n}_{}.png", c.id())));
        }
        let active = ab(ic.0).2;
        let dim = ic.0 == 2 && !active && p.ult < 100.0;
        im.color = if active { hex(CYAN) } else { hex(GOLD).with_alpha(if dim { 0.3 } else { 1.0 }) };
    }
    if let Ok(mut v) = cross_vis.single_mut() {
        *v = if p.zoom || p.dead { Visibility::Hidden } else { Visibility::Inherited };
    }
}

fn world_to_screen(cam: &Camera, ct: &GlobalTransform, p: Vec3) -> Option<Vec2> {
    let v = cam.world_to_viewport(ct, p).ok()?;
    let fwd = ct.forward();
    if (p - ct.translation()).dot(*fwd) <= 0.0 {
        return None;
    }
    Some(v)
}

#[allow(clippy::too_many_arguments)]
fn dmg_numbers(
    mut commands: Commands,
    time: Res<Time>,
    fonts: Res<Fonts>,
    cam: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut nums: Query<(Entity, &mut DmgNum)>,
    mut texts: Query<(Entity, &DmgText, &mut Node, &mut TextColor)>,
) {
    let Ok((cam, ct)) = cam.single() else { return };
    let dt = time.delta_secs();
    for (e, mut n) in &mut nums {
        if n.t == 0.0 {
            commands.spawn((
                Node { position_type: PositionType::Absolute, ..default() },
                Text::new(n.amt.to_string()),
                tf(&fonts.display, if n.head { 22.0 } else { 18.0 }),
                TextColor(if n.head { hex(FOE) } else { Color::WHITE }),
                DmgText(e),
            ));
        }
        n.t += dt;
        n.pos.y += dt * 0.8;
        if n.t > 0.9 {
            commands.entity(e).despawn();
        }
    }
    for (te, link, mut node, mut col) in &mut texts {
        match nums.get(link.0) {
            Ok((_, n)) if n.t <= 0.9 => match world_to_screen(cam, ct, n.pos) {
                Some(s) => {
                    node.left = Val::Px(s.x - 10.0);
                    node.top = Val::Px(s.y - 10.0);
                    col.0.set_alpha(1.0 - ((n.t - 0.5).max(0.0) / 0.4));
                }
                None => col.0.set_alpha(0.0),
            },
            _ => commands.entity(te).despawn(),
        }
    }
}

#[allow(clippy::type_complexity)]
fn nameplates(
    mut commands: Commands,
    g: Res<Game>,
    fonts: Res<Fonts>,
    cam: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut plates: Query<(Entity, &Plate, &mut Node, &mut Visibility, &Children), Without<PlateBar>>,
    mut bars: Query<(&PlateBar, &mut Node, &mut BackgroundColor), Without<Plate>>,
    mut names: Query<(&mut Text, &mut TextColor)>,
    childq: Query<&Children>,
) {
    let Ok((cam, ct)) = cam.single() else { return };
    let mut have = vec![false; g.f.len()];
    let cp = ct.translation();
    for (e, pl, mut node, mut vis, kids) in &mut plates {
        let i = pl.0;
        if i >= g.f.len() {
            commands.entity(e).despawn();
            continue;
        }
        have[i] = true;
        let f = &g.f[i];
        let ally = g.same_team(i, P);
        let head = f.pos + Vec3::Y * 2.25;
        let mut show = !f.dead && cp.distance(head) < 60.0 && !(f.invis_t > 0.0 && !ally);
        if show && !ally {
            show = g.world.seg_clear(cp, head - Vec3::Y * 0.4);
        }
        let s = if show { world_to_screen(cam, ct, head) } else { None };
        *vis = if s.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if let Some(s) = s {
            node.left = Val::Px(s.x - 40.0);
            node.top = Val::Px(s.y - 22.0);
        }
        for k in kids.iter() {
            if let Ok((mut t, mut c)) = names.get_mut(k) {
                if t.0 != f.name {
                    t.0 = f.name.clone();
                }
                c.0 = if ally { hex(CYAN) } else { hex(0xffb3c4) };
            }
            if let Ok(bk) = childq.get(k) {
                for b in bk.iter() {
                    if let Ok((_, mut bn, mut bg)) = bars.get_mut(b) {
                        bn.width = Val::Percent((f.hp / f.max_hp).clamp(0.0, 1.0) * 100.0);
                        bg.0 = if ally { hex(CYAN) } else { hex(FOE) };
                    }
                }
            }
        }
    }
    for (i, h) in have.iter().enumerate() {
        if i == P || *h {
            continue;
        }
        commands
            .spawn((Node { position_type: PositionType::Absolute, width: Val::Px(80.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, Visibility::Hidden, Plate(i)))
            .with_children(|p| {
                p.spawn((Text::new(g.f[i].name.clone()), tf(&fonts.display, 12.0), TextColor(hex(0xffb3c4))));
                p.spawn((Node { width: Val::Px(56.0), height: Val::Px(4.0), margin: UiRect::top(Val::Px(3.0)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)))).with_children(|b| {
                    b.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(hex(FOE)), PlateBar(i)));
                });
            });
    }
}

#[derive(Component)]
struct ObjMarker(usize);

/// Repères à l'écran : drapeaux, base, colline (avec la distance).
fn obj_markers(
    mut commands: Commands,
    g: Res<Game>,
    fonts: Res<Fonts>,
    cam: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    win: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut q: Query<(Entity, &ObjMarker, &mut Node, &mut Text, &mut TextColor, &mut Visibility)>,
) {
    let (Ok((cam, ct)), Ok(w)) = (cam.single(), win.single()) else { return };
    let mut items: Vec<(Vec3, String, u32)> = vec![];
    let p = &g.f[P];
    if g.m.ctf {
        let carrying = g.m.flags.iter().any(|f| f.state == crate::game::FlagState::Carried(P));
        for fl in &g.m.flags {
            let ally = fl.team == p.team;
            if fl.state == crate::game::FlagState::Carried(P) {
                continue;
            }
            let st = match fl.state {
                crate::game::FlagState::Carried(_) => " · PORTÉ",
                crate::game::FlagState::Dropped => " · AU SOL",
                _ => "",
            };
            items.push((fl.pos + Vec3::Y * 2.8, format!("{}{}", if ally { "TON DRAPEAU" } else { "DRAPEAU ADVERSE" }, st), if ally { CYAN } else { FOE }));
            if carrying && ally {
                items.push((fl.base + Vec3::Y * 2.0, "TA BASE".into(), HEAL));
            }
        }
    }
    if g.m.koth {
        items.push((g.hill_pos() + Vec3::Y * 3.0, format!("COLLINE · {} S", g.m.hill.t.ceil()), GOLD));
    }
    let n = items.len();
    let mut have = 0;
    for (e, mk, mut node, mut t, mut col, mut vis) in &mut q {
        if mk.0 >= n {
            commands.entity(e).despawn();
            continue;
        }
        have = have.max(mk.0 + 1);
        let (pos, txt, c) = &items[mk.0];
        let d = p.pos.distance(*pos).round();
        let behind = (*pos - ct.translation()).dot(*ct.forward()) <= 0.0;
        let (mut x, mut y) = match cam.world_to_viewport(ct, *pos) {
            Ok(v) => (v.x, v.y),
            Err(_) => (w.width() / 2.0, w.height() - 160.0),
        };
        if behind {
            x = w.width() - x;
            y = w.height() - 160.0;
        }
        x = x.clamp(60.0, w.width() - 60.0);
        y = y.clamp(80.0, w.height() - 150.0);
        node.left = Val::Px(x - 70.0);
        node.top = Val::Px(y);
        let s = format!("{txt} · {d} M");
        if t.0 != s {
            t.0 = s;
        }
        col.0 = hex(*c);
        *vis = Visibility::Inherited;
    }
    for i in have..n {
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(140.0), justify_content: JustifyContent::Center, ..default() },
            Text::new(""),
            tf(&fonts.display, 12.0),
            TextColor(Color::WHITE),
            TextLayout::new_with_justify(JustifyText::Center),
            Visibility::Hidden,
            ObjMarker(i),
            HudRoot,
        ));
    }
}
