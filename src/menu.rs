//! Écrans : menu principal, pause et fin de partie (même style que le jeu web).

use crate::assets::Fonts;
use crate::data::{hex, meta, rules};
use crate::game::{Best, Ch, Game, P};
use crate::hud::{line, tf, UiImages, ASH, BONE, CYAN, EMBER, FOE, GOLD, HEAL, INK};
use crate::play::{start_match, InMatch, Paused, Screen, Settings, VmGroupQ};
use crate::stage::LoadMap;
use crate::update::{UpStatus, Updater};
use crate::progress::{level_info, Profile, SKINS, TRAILS};
use bevy::prelude::*;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Page>().add_systems(Update, spawn_menu.run_if(in_state(Screen::Menu).and(resource_exists::<Fonts>).and(resource_exists::<UiImages>)))
            .add_systems(OnExit(Screen::Menu), despawn::<MenuRoot>)
            .add_systems(OnEnter(Screen::Over), spawn_over)
            .add_systems(OnExit(Screen::Over), despawn::<OverRoot>)
            .add_systems(OnExit(Screen::Playing), (despawn::<PauseRoot>, reset_pause))
            .add_systems(Update, (buttons, menu_refresh, pause_screen, update_status, test_autostart, hide_behind_settings, test_page, type_code, net_texts));
    }
}

#[derive(Component)]
struct MenuRoot;
#[derive(Component)]
struct OverRoot;
#[derive(Component)]
struct PauseRoot;
#[derive(Component)]
struct StatusText;
#[derive(Component)]
struct ModeDesc;
#[derive(Component)]
struct Summary;
#[derive(Component)]
struct Swatch(bool);
#[derive(Component)]
struct ProfLine;
#[derive(Component)]
struct MapLabel;

#[derive(Component, Clone, PartialEq)]
enum Btn {
    Char(Ch),
    Mode(String),
    Map(String),
    Diff(String),
    Tab(u8),
    Abil(Option<Ch>),
    Ult(Option<Ch>),
    OpenPlay,
    Back,
    TrainInf(bool),
    Skin(&'static str),
    Trail(&'static str),
    EndTraining,
    Exit,
    Play,
    Resume,
    Quit,
    Again,
    ToMenu,
    Settings,
    Host,
    Join,
    Leave,
}

#[derive(Component)]
struct CodeText;

#[derive(Component)]
struct NetStatus;

/// Page du menu : accueil, ou préparation de la partie (avec son onglet).
#[derive(Resource, Default, PartialEq)]
pub struct Page {
    pub play: bool,
    pub tab: u8,
}

fn despawn<C: Component>(mut commands: Commands, q: Query<Entity, With<C>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

fn reset_pause(mut p: ResMut<Paused>) {
    p.0 = false;
}

const PLAYABLE: [&str; 8] = ["duel", "ffa", "teams", "zone", "ctf", "koth", "gun", "training"];

fn selected(b: &Btn, s: &Settings, page: &Page, prof: &Profile) -> bool {
    match b {
        Btn::TrainInf(v) => *v == s.train_inf,
        Btn::Skin(id) => *id == prof.skin,
        Btn::Trail(id) => *id == prof.trail,
        Btn::Char(c) => *c == s.ch,
        Btn::Mode(m) => *m == s.mode,
        Btn::Map(m) => *m == s.map,
        Btn::Diff(d) => *d == s.diff,
        Btn::Tab(t) => *t == page.tab,
        Btn::Abil(a) => *a == s.abil,
        Btn::Ult(u) => *u == s.ult,
        _ => false,
    }
}

fn screen_bg(imgs: &UiImages) -> (Node, ImageNode) {
    (Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), padding: UiRect::axes(Val::Px(16.0), Val::Px(24.0)), align_items: AlignItems::Center, ..default() }, ImageNode::new(imgs.grad.clone()))
}

fn card() -> Node {
    Node { width: Val::Px(660.0), max_width: Val::Percent(100.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(13.0), margin: UiRect::left(Val::Vw(5.0)), ..default() }
}

fn seg_button(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, b: Btn, enabled: bool) {
    p.spawn((Button, Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)), border: UiRect::left(Val::Px(1.0)), ..default() }, BackgroundColor(Color::NONE), BorderColor(line()), b))
        .with_children(|t| {
            t.spawn((Text::new(label), tf(&f.display, 15.0), TextColor(hex(if enabled { ASH } else { 0x5a4f55 }))));
        });
}

fn row(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, inner: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(14.0), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|r| {
        r.spawn((Node { width: Val::Px(92.0), ..default() }, Text::new(label.to_uppercase()), tf(&f.display, 11.0), TextColor(hex(ASH))));
        r.spawn((Node { flex_wrap: FlexWrap::Wrap, border: UiRect::all(Val::Px(1.0)), ..default() }, BorderColor(line()))).with_children(inner);
    });
}

fn go_button(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, b: Btn) {
    p.spawn((Button, Node { padding: UiRect::new(Val::Px(24.0), Val::Px(30.0), Val::Px(15.0), Val::Px(15.0)), align_self: AlignSelf::FlexStart, ..default() }, BackgroundColor(hex(EMBER)), b)).with_children(|t| {
        t.spawn((Text::new(label.to_uppercase()), tf(&f.display, 16.0), TextColor(hex(INK))));
    });
}

fn ghost_button(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, b: Btn) {
    p.spawn((Button, Node { padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)), border: UiRect::all(Val::Px(1.0)), align_self: AlignSelf::FlexStart, ..default() }, BackgroundColor(Color::NONE), BorderColor(line()), b))
        .with_children(|t| {
            t.spawn((Text::new(label.to_uppercase()), tf(&f.display, 14.0), TextColor(hex(BONE))));
        });
}

fn section(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, inner: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), ..default() }).with_children(|s| {
        s.spawn((Text::new(label.to_uppercase()), tf(&f.display, 11.0), TextColor(hex(ASH))));
        inner(s);
    });
}

fn seg(p: &mut ChildSpawnerCommands, inner: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn((Node { flex_wrap: FlexWrap::Wrap, align_self: AlignSelf::FlexStart, border: UiRect::all(Val::Px(1.0)), ..default() }, BorderColor(line()))).with_children(inner);
}

fn big_button(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, b: Btn, primary: bool) {
    p.spawn((
        Button,
        Node { width: Val::Px(320.0), padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)), border: UiRect::all(Val::Px(1.0)), ..default() },
        BackgroundColor(if primary { hex(EMBER) } else { Color::NONE }),
        BorderColor(if primary { hex(EMBER) } else { line() }),
        b,
    ))
    .with_children(|t| {
        t.spawn((Text::new(label.to_uppercase()), tf(&f.display, if primary { 22.0 } else { 17.0 }), TextColor(hex(if primary { INK } else { BONE }))));
    });
}

struct PowerInfo {
    name: &'static str,
    desc: String,
    extra: String,
}

fn abil_info(c: Ch) -> PowerInfo {
    let r = rules();
    let cd = c.def().abil_cd;
    match c {
        Ch::Pyro => {
            let b = r.proj["fb"].boom.unwrap();
            PowerInfo { name: "Boule de feu", desc: format!("Explose à l’impact : jusqu’à {} dégâts autour et repousse.", b.dmg), extra: format!("Recharge {cd} s") }
        }
        Ch::Givre => {
            let h = r.proj["ice"].hit.unwrap();
            PowerInfo { name: "Éclat de glace", desc: format!("Très rapide : {} dégâts et ralentit pendant {} s.", h.dmg, h.slow), extra: format!("Recharge {cd} s") }
        }
        Ch::Ninja => {
            let h = r.proj["shur"].hit.unwrap();
            PowerInfo { name: "Shurikens", desc: format!("Trois shurikens en éventail, {} dégâts chacun.", h.dmg), extra: format!("Recharge {cd} s") }
        }
        Ch::Tempete => PowerInfo { name: "Arc électrique", desc: "Un éclair frappe l’ennemi visé (28 dégâts) puis rebondit sur un ennemi proche (18).".into(), extra: format!("Recharge {cd} s") },
        Ch::Golem => PowerInfo { name: "Charge", desc: "Fonce en avant : 30 dégâts et renverse les ennemis percutés.".into(), extra: format!("Recharge {cd} s") },
        Ch::Spectre => PowerInfo { name: "Passe-ombre", desc: "Se téléporte jusqu’à 9 m devant, sans traverser les murs.".into(), extra: format!("Recharge {cd} s") },
        Ch::Vampire => {
            let h = r.proj["blood"].hit.unwrap();
            PowerInfo { name: "Morsure", desc: format!("Projectile de sang : {} dégâts, et te soigne d’autant.", h.dmg), extra: format!("Recharge {cd} s") }
        }
    }
}

fn ult_info(c: Ch) -> PowerInfo {
    match c {
        Ch::Pyro => PowerInfo { name: "Météores", desc: "Sept météores s’abattent là où tu vises.".into(), extra: "Ultime".into() },
        Ch::Givre => PowerInfo { name: "Blizzard", desc: "Une tempête de 10 m autour de toi pendant 5 s : ralentit et blesse.".into(), extra: "Ultime".into() },
        Ch::Ninja => PowerInfo { name: "Ombre", desc: "Invisible et plus rapide pendant 5 s.".into(), extra: "Ultime".into() },
        Ch::Tempete => PowerInfo { name: "Orage", desc: "Six éclairs s’abattent autour du point visé (34 dégâts chacun).".into(), extra: "Ultime".into() },
        Ch::Golem => PowerInfo { name: "Séisme", desc: "Frappe le sol : blesse, projette et ralentit tout le monde à 9 m.".into(), extra: "Ultime".into() },
        Ch::Spectre => PowerInfo { name: "Forme spectrale", desc: "Intouchable et plus rapide pendant 5 s.".into(), extra: "Ultime".into() },
        Ch::Vampire => PowerInfo { name: "Nuée", desc: "Pendant 6 s, la moitié des dégâts que tu fais te soigne.".into(), extra: "Ultime".into() },
    }
}

/// Carte de choix d'un pouvoir (icône, nom, effet).
fn power_card(p: &mut ChildSpawnerCommands, f: &Fonts, server: &AssetServer, icon: Option<String>, name: &str, desc: &str, extra: &str, b: Btn) {
    p.spawn((
        Button,
        Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), padding: UiRect::all(Val::Px(9.0)), border: UiRect::all(Val::Px(1.0)), min_height: Val::Px(96.0), ..default() },
        BackgroundColor(crate::hud::panel()),
        BorderColor(line()),
        b,
    ))
    .with_children(|c| {
        c.spawn(Node { height: Val::Px(34.0), align_items: AlignItems::Center, ..default() }).with_children(|r| match icon {
            Some(ic) => {
                r.spawn((Node { width: Val::Px(32.0), height: Val::Px(32.0), ..default() }, ImageNode::new(server.load(crate::assets::path(&ic))).with_color(hex(GOLD))));
            }
            None => {}
        });
        c.spawn((Text::new(name.to_uppercase()), tf(&f.display, 12.0), TextColor(hex(BONE))));
        c.spawn((Text::new(extra.to_uppercase()), tf(&f.display, 9.0), TextColor(hex(EMBER))));
        let _ = desc;
    });
}

/// Style, présentation et atout de chaque personnage (onglet Personnage).
fn char_info(ch: Ch) -> (&'static str, &'static str, &'static str) {
    match ch {
        Ch::Pyro => ("Équilibré", "Spécialiste des explosions : il nettoie les zones et repousse ceux qui l’approchent.", "Polyvalent, facile à prendre en main"),
        Ch::Givre => ("Solide", "Patiente et robuste : elle ralentit ses ennemis avant de les achever.", "Beaucoup de points de vie"),
        Ch::Ninja => ("Rapide", "Vif et agile : il frappe vite, disparaît et revient là où on ne l’attend pas.", "Double saut"),
        Ch::Tempete => ("Électrique", "Maître de la foudre : il frappe de loin et punit les ennemis groupés.", "Ses éclairs rebondissent sur un 2e ennemi"),
        Ch::Golem => ("Colosse", "Un colosse de pierre : il encaisse tout et renverse ceux qui l’approchent.", "Le plus de vie, mais le plus lent"),
        Ch::Spectre => ("Insaisissable", "Il surgit au milieu du combat, frappe, puis devient intouchable.", "Se téléporte et devient intouchable"),
        Ch::Vampire => ("Prédateur", "Plus il blesse, plus il tient longtemps.", "Se soigne en blessant"),
    }
}

fn is_new(ch: Ch) -> bool {
    matches!(ch, Ch::Tempete | Ch::Golem | Ch::Spectre | Ch::Vampire)
}

/// Onglet Personnage : liste des noms, portrait, et fiche du personnage choisi.
fn char_tab(tc: &mut ChildSpawnerCommands, f: &Fonts, server: &AssetServer, set: &Settings) {
    let ch = set.ch;
    let d = ch.def();
    let col = hex(d.color);
    let (tag, lore, passive) = char_info(ch);
    tc.spawn(Node { column_gap: Val::Px(22.0), height: Val::Px(400.0), ..default() }).with_children(|row| {
        // liste
        row.spawn(Node { width: Val::Px(210.0), flex_shrink: 0.0, flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }).with_children(|l| {
            for c in Ch::ALL {
                let cc = hex(c.def().color);
                l.spawn((Button, Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)), border: UiRect::new(Val::Px(4.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, ..default() }, BackgroundColor(crate::hud::panel()), BorderColor(line()), Btn::Char(c)))
                    .with_children(|b| {
                        b.spawn((Text::new(c.def().name.to_uppercase()), tf(&f.display, 16.0), TextColor(hex(BONE))));
                        if is_new(c) {
                            b.spawn((Text::new("NOUVEAU"), tf(&f.display, 9.0), TextColor(cc)));
                        }
                    });
            }
        });
        // portrait sur son socle
        row.spawn(Node { width: Val::Px(300.0), flex_shrink: 0.0, height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::FlexEnd, ..default() }).with_children(|st| {
            for (k, a) in [(300.0, 0.035), (240.0, 0.045), (180.0, 0.06)] {
                st.spawn((Node { position_type: PositionType::Absolute, bottom: Val::Px(40.0 + (300.0 - k) * 0.5), width: Val::Px(k), height: Val::Px(k), ..default() }, BorderRadius::MAX, BackgroundColor(col.with_alpha(a))));
            }
            st.spawn((Node { position_type: PositionType::Absolute, bottom: Val::Px(4.0), width: Val::Px(230.0), height: Val::Px(36.0), border: UiRect::all(Val::Px(2.0)), ..default() }, BorderRadius::MAX, BorderColor(col.with_alpha(0.8)), BackgroundColor(col.with_alpha(0.08))));
            st.spawn((Node { height: Val::Px(390.0), width: Val::Px(312.0), ..default() }, ImageNode::new(server.load(crate::assets::path(&format!("portraits/{}.png", ch.id()))))));
        });
        // fiche
        row.spawn(Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(9.0), ..default() }).with_children(|c| {
            c.spawn((Text::new(tag.to_uppercase()), tf(&f.display, 13.0), TextColor(col)));
            c.spawn((Text::new(d.name.to_uppercase()), tf(&f.display, 44.0), TextColor(hex(BONE))));
            c.spawn((Text::new(lore), tf(&f.body, 14.0), TextColor(hex(ASH))));
            c.spawn(Node { column_gap: Val::Px(20.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() }).with_children(|sr| {
                for (k, v, frac) in [("Vie", format!("{} PV", d.hp), d.hp / 150.0), ("Vitesse", format!("{:.1}", d.speed), d.speed / 9.0)] {
                    sr.spawn(Node { width: Val::Px(190.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() }).with_children(|s| {
                        s.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                            r.spawn((Text::new(k), tf(&f.body, 12.0), TextColor(hex(ASH))));
                            r.spawn((Text::new(v), tf(&f.body_bold, 12.0), TextColor(hex(BONE))));
                        });
                        s.spawn((Node { height: Val::Px(6.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)))).with_children(|b| {
                            b.spawn((Node { width: Val::Percent((frac * 100.0).min(100.0)), height: Val::Percent(100.0), ..default() }, BackgroundColor(col)));
                        });
                    });
                }
            });
            let ab = abil_info(ch);
            let ul = ult_info(ch);
            for (icon, kind, info) in [(format!("icons/abil_{}.png", ch.id()), format!("POUVOIR · TOUCHE E · {}", ab.extra.to_uppercase()), ab), (format!("icons/ult_{}.png", ch.id()), "ULTIME · TOUCHE X".to_string(), ul)] {
                c.spawn((Node { column_gap: Val::Px(12.0), padding: UiRect::all(Val::Px(11.0)), border: UiRect::all(Val::Px(1.0)), align_items: AlignItems::Center, ..default() }, BackgroundColor(crate::hud::panel()), BorderColor(line()))).with_children(|p| {
                    p.spawn((Node { width: Val::Px(40.0), height: Val::Px(40.0), flex_shrink: 0.0, ..default() }, ImageNode::new(server.load(crate::assets::path(&icon))).with_color(hex(GOLD))));
                    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), flex_grow: 1.0, flex_basis: Val::Px(0.0), ..default() }).with_children(|t| {
                        t.spawn((Text::new(kind), tf(&f.display, 10.0), TextColor(hex(EMBER))));
                        t.spawn((Text::new(info.name.to_uppercase()), tf(&f.display, 17.0), TextColor(hex(BONE))));
                        t.spawn((Text::new(info.desc), tf(&f.body, 13.0), TextColor(hex(ASH))));
                    });
                });
            }
            c.spawn((Text::new(format!("Atout : {}", passive.to_lowercase())), tf(&f.body_bold, 14.0), TextColor(col)));
        });
    });
}

fn online_tab(tc: &mut ChildSpawnerCommands, f: &Fonts, on: &crate::online::Online, set: &Settings) {
    let status_color = if on.err { FOE } else { BONE };
    if !on.connected() {
        section(tc, f, "Créer une partie", |p| {
            p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), ..default() }).with_children(|c| {
                c.spawn((Text::new("Tu héberges la partie et tu reçois un code de 4 lettres à donner à tes amis (jusqu’à 4 joueurs). Le mode et la carte se choisissent dans l’onglet « Mode de jeu »."), tf(&f.body, 14.0), TextColor(hex(ASH))));
                go_button(c, f, "Créer une partie", Btn::Host);
            });
        });
        section(tc, f, "Rejoindre avec un code", |p| {
            p.spawn(Node { column_gap: Val::Px(12.0), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                c.spawn((Node { width: Val::Px(190.0), padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)), border: UiRect::all(Val::Px(2.0)), justify_content: JustifyContent::Center, ..default() }, BorderColor(hex(GOLD)), BackgroundColor(crate::hud::panel())))
                    .with_children(|b| {
                        b.spawn((Text::new(""), tf(&f.display, 30.0), TextColor(hex(GOLD)), CodeText));
                    });
                go_button(c, f, "Rejoindre", Btn::Join);
            });
            p.spawn((Text::new("Tape le code au clavier puis appuie sur Entrée."), tf(&f.body, 13.0), TextColor(hex(ASH))));
        });
    } else {
        let title = if on.is_host() { "Ta partie" } else { "Partie rejointe" };
        section(tc, f, title, |p| {
            p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(18.0), ..default() }).with_children(|c| {
                c.spawn((Text::new("CODE"), tf(&f.display, 14.0), TextColor(hex(ASH))));
                c.spawn((Text::new(if on.code.is_empty() { "…".to_string() } else { on.code.clone() }), tf(&f.display, 46.0), TextColor(hex(GOLD))));
            });
            let (mode, map) = if on.is_host() { (set.mode.clone(), set.map.clone()) } else { (on.mode.clone(), on.map.clone()) };
            if !mode.is_empty() {
                let mode = if mode == "training" { "ffa".to_string() } else { mode };
                let mname = rules().modes.get(&mode).map(|m| m.name.clone()).unwrap_or_default();
                let map_name = if map == "random" { "Carte au hasard".to_string() } else { meta().map(&map).name.clone() };
                p.spawn((Text::new(format!("{mname} · {map_name}")), tf(&f.display, 16.0), TextColor(hex(BONE))));
            }
        });
        section(tc, f, &format!("Joueurs · {}/4", on.lobby.len()), |p| {
            p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }).with_children(|c| {
                for lp in &on.lobby {
                    let ch = Ch::from_id(&lp.ch);
                    c.spawn(Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn((Node { width: Val::Px(10.0), height: Val::Px(10.0), ..default() }, BackgroundColor(crate::play::char_color(ch))));
                        let tag = if lp.slot == 0 { " (hôte)" } else { "" };
                        r.spawn((Text::new(format!("{}{} · {}", lp.name, tag, ch.def().name)), tf(&f.body_bold, 15.0), TextColor(hex(BONE))));
                    });
                }
            });
        });
        tc.spawn(Node { column_gap: Val::Px(12.0), ..default() }).with_children(|b| {
            ghost_button(b, f, "Quitter le salon", Btn::Leave);
        });
    }
    tc.spawn((Text::new(on.status.clone()), tf(&f.body_bold, 14.0), TextColor(hex(status_color)), NetStatus));
    tc.spawn((Text::new("Par internet, Windows peut demander d’autoriser Brasier sur le réseau : clique sur « Autoriser »."), tf(&f.body, 12.0), TextColor(hex(ASH).with_alpha(0.8))));
}

/// Saisie du code au clavier dans l'onglet « En ligne ».
fn type_code(mut evr: EventReader<bevy::input::keyboard::KeyboardInput>, page: Res<Page>, mut on: ResMut<crate::online::Online>, set: Res<Settings>, state: Res<State<Screen>>, open: Res<crate::settings::SettingsOpen>) {
    use bevy::input::keyboard::Key;
    let active = *state.get() == Screen::Menu && page.play && page.tab == 4 && !on.connected() && !open.0;
    for e in evr.read() {
        if !active || !e.state.is_pressed() {
            continue;
        }
        match &e.logical_key {
            Key::Backspace => {
                on.typing.pop();
            }
            Key::Enter => on.join(&set),
            Key::Character(c) => {
                for ch in c.chars() {
                    if ch.is_ascii_alphanumeric() && on.typing.len() < 4 {
                        on.typing.push(ch.to_ascii_uppercase());
                    }
                }
            }
            _ => {}
        }
    }
}

fn net_texts(on: Res<crate::online::Online>, time: Res<Time>, mut code: Query<&mut Text, With<CodeText>>) {
    for mut t in &mut code {
        let blink = if (time.elapsed_secs() * 2.0) as i32 % 2 == 0 && on.typing.len() < 4 { "_" } else { "" };
        let s = format!("{}{}", on.typing, blink);
        if t.0 != s {
            t.0 = s;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_menu(
    mut commands: Commands,
    fonts: Res<Fonts>,
    imgs: Res<UiImages>,
    set: Res<Settings>,
    mut load: EventWriter<LoadMap>,
    existing: Query<Entity, With<MenuRoot>>,
    server: Res<AssetServer>,
    page: Res<Page>,
    mut loaded: Local<bool>,
    prof: Res<Profile>,
    on: Res<crate::online::Online>,
    mut rev: Local<u32>,
) {
    let net_changed = *rev != on.rev && page.play && page.tab == 4;
    *rev = on.rev;
    if (page.is_changed() && !page.is_added()) || (prof.is_changed() && !prof.is_added() && page.play && page.tab == 3) || net_changed {
        for e in &existing {
            commands.entity(e).despawn();
        }
    } else if !existing.is_empty() {
        return;
    }
    let f = fonts.clone();
    if !*loaded {
        *loaded = true;
        load.write(LoadMap(if set.map == "random" { "cratere".into() } else { set.map.clone() }));
    }
    let r = rules();
    commands.spawn((screen_bg(&imgs), MenuRoot)).with_children(|s| {
        if !page.play {
            // ------------------------------------------------ accueil
            s.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), margin: UiRect::left(Val::Vw(6.0)), ..default() }).with_children(|c| {
                c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(22.0), margin: UiRect::bottom(Val::Px(26.0)), ..default() }).with_children(|h| {
                    h.spawn((Node { width: Val::Px(110.0), height: Val::Px(110.0), ..default() }, ImageNode::new(server.load(crate::assets::path("logo/logo256.png")))));
                    h.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                        t.spawn((Text::new("FPS D'ARÈNE · VERSION PC"), tf(&f.display, 13.0), TextColor(hex(EMBER))));
                        t.spawn((Text::new("BRASIER"), tf(&f.display, 104.0), TextColor(hex(GOLD))));
                    });
                });
                big_button(c, &f, "Jouer", Btn::OpenPlay, true);
                big_button(c, &f, "Paramètres", Btn::Settings, false);
                big_button(c, &f, "Quitter le jeu", Btn::Exit, false);
                let lv = level_info(prof.xp);
                c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), width: Val::Px(320.0), margin: UiRect::top(Val::Px(14.0)), ..default() }).with_children(|h| {
                    h.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                        r.spawn((Text::new(format!("NIVEAU {}", lv.lvl)), tf(&f.display, 14.0), TextColor(hex(GOLD))));
                        r.spawn((Text::new(format!("{} / {} XP", lv.rem, lv.need)), tf(&f.display, 11.0), TextColor(hex(ASH))));
                    });
                    h.spawn((Node { height: Val::Px(5.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)))).with_children(|b| {
                        b.spawn((Node { width: Val::Percent(lv.rem as f32 / lv.need as f32 * 100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(hex(EMBER))));
                    });
                });
            });
        } else {
            // ------------------------------------------------ préparation de la partie
            s.spawn(Node { width: Val::Px(if page.tab == 1 { 1000.0 } else { 760.0 }), max_width: Val::Percent(100.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(18.0), margin: UiRect::left(Val::Vw(5.0)), ..default() }).with_children(|c| {
                c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(14.0), ..default() }).with_children(|h| {
                    h.spawn((Node { width: Val::Px(52.0), height: Val::Px(52.0), ..default() }, ImageNode::new(server.load(crate::assets::path("logo/logo256.png")))));
                    h.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                        t.spawn((Text::new("BRASIER"), tf(&f.display, 12.0), TextColor(hex(EMBER))));
                        t.spawn((Text::new("PRÉPARER LA PARTIE"), tf(&f.display, 40.0), TextColor(hex(GOLD))));
                    });
                });
                // onglets
                c.spawn((Node { column_gap: Val::Px(4.0), border: UiRect::bottom(Val::Px(1.0)), ..default() }, BorderColor(line()))).with_children(|tb| {
                    for (i, n) in ["Mode de jeu", "Personnage", "Pouvoirs", "Apparence", "En ligne"].iter().enumerate() {
                        tb.spawn((Button, Node { padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)), border: UiRect::bottom(Val::Px(3.0)), ..default() }, BackgroundColor(Color::NONE), BorderColor(Color::NONE), Btn::Tab(i as u8)))
                            .with_children(|t| {
                                t.spawn((Text::new(n.to_uppercase()), tf(&f.display, 15.0), TextColor(hex(ASH))));
                            });
                    }
                });
                // contenu de l'onglet
                c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(16.0), min_height: Val::Px(330.0), ..default() }).with_children(|tc| match page.tab {
                    0 => {
                        section(tc, &f, "Mode", |p| {
                            seg(p, |sg| {
                                for id in PLAYABLE {
                                    seg_button(sg, &f, &r.modes[id].name, Btn::Mode(id.into()), true);
                                }
                            });
                            p.spawn((Text::new(""), tf(&f.body, 14.0), TextColor(hex(ASH)), ModeDesc));
                        });
                        section(tc, &f, "Carte", |p| {
                            seg(p, |sg| {
                                for id in crate::data::MAP_IDS {
                                    seg_button(sg, &f, &meta().map(id).name, Btn::Map(id.into()), true);
                                }
                                seg_button(sg, &f, "Au hasard", Btn::Map("random".into()), true);
                            });
                        });
                        section(tc, &f, "Difficulté des bots", |p| {
                            seg(p, |sg| {
                                for (id, n) in [("facile", "Facile"), ("normal", "Normal"), ("difficile", "Difficile")] {
                                    seg_button(sg, &f, n, Btn::Diff(id.into()), true);
                                }
                            });
                        });
                        if set.mode == "training" {
                            section(tc, &f, "Durée de l'entraînement", |p| {
                                seg(p, |sg| {
                                    seg_button(sg, &f, "60 secondes", Btn::TrainInf(false), true);
                                    seg_button(sg, &f, "Illimité", Btn::TrainInf(true), true);
                                });
                            });
                        }
                    }
                    1 => char_tab(tc, &f, &server, &set),
                    3 => {
                        let lv = level_info(prof.xp);
                        tc.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), width: Val::Px(420.0), ..default() }).with_children(|h| {
                            h.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                                r.spawn((Text::new(format!("NIVEAU {}", lv.lvl)), tf(&f.display, 22.0), TextColor(hex(GOLD))));
                                r.spawn((Text::new(format!("{} / {} XP", lv.rem, lv.need)), tf(&f.display, 13.0), TextColor(hex(ASH))));
                            });
                            h.spawn((Node { height: Val::Px(8.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)))).with_children(|b| {
                                b.spawn((Node { width: Val::Percent(lv.rem as f32 / lv.need as f32 * 100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(hex(EMBER))));
                            });
                        });
                        for (title, list, is_skin) in [("Couleur", &SKINS[..], true), ("Traînée de tir", &TRAILS[..], false)] {
                            section(tc, &f, title, |p| {
                                p.spawn(Node { column_gap: Val::Px(8.0), flex_wrap: FlexWrap::Wrap, row_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                                    for it in list {
                                        let locked = it.lvl > lv.lvl;
                                        let col = it.c.unwrap_or(if is_skin { set.ch.def().color } else { 0x7ff0ff });
                                        let b = if is_skin { Btn::Skin(it.id) } else { Btn::Trail(it.id) };
                                        row.spawn((Button, Node { width: Val::Px(92.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(5.0), padding: UiRect::all(Val::Px(8.0)), border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(crate::hud::panel()), BorderColor(line()), b))
                                            .with_children(|c| {
                                                c.spawn((Node { width: Val::Px(34.0), height: Val::Px(34.0), ..default() }, BackgroundColor(hex(col).with_alpha(if locked { 0.25 } else { 1.0 })), BorderRadius::MAX, Swatch(it.rainbow)));
                                                c.spawn((Text::new(it.name), tf(&f.body, 11.0), TextColor(hex(if locked { 0x6a5f65 } else { BONE })), TextLayout::new_with_justify(JustifyText::Center)));
                                                c.spawn((Text::new(if locked { format!("NIV. {}", it.lvl) } else { String::new() }), tf(&f.display, 10.0), TextColor(hex(EMBER))));
                                            });
                                    }
                                });
                            });
                        }
                        tc.spawn((Text::new("Gagne de l'expérience en jouant : éliminations, victoires, manches, captures et points de colline débloquent de nouvelles couleurs."), tf(&f.body, 13.0), TextColor(hex(ASH))));
                    }
                    4 => online_tab(tc, &f, &on, &set),
                    _ => {
                        section(tc, &f, "Pouvoir · touche E", |p| {
                            p.spawn(Node { column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                                let own = abil_info(set.ch);
                                power_card(row, &f, &server, Some(format!("icons/abil_{}.png", set.ch.id())), "Celui du personnage", &format!("{} pour le {}.", own.name, set.ch.def().name), "Par défaut", Btn::Abil(None));
                                for c in Ch::ALL {
                                    let i = abil_info(c);
                                    power_card(row, &f, &server, Some(format!("icons/abil_{}.png", c.id())), i.name, &i.desc, &i.extra, Btn::Abil(Some(c)));
                                }
                            });
                            let i = abil_info(set.abil.unwrap_or(set.ch));
                            p.spawn((Text::new(format!("{} : {}", i.name, i.desc)), tf(&f.body, 14.0), TextColor(hex(ASH))));
                        });
                        section(tc, &f, "Ultime · touche X", |p| {
                            p.spawn(Node { column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                                let own = ult_info(set.ch);
                                power_card(row, &f, &server, Some(format!("icons/ult_{}.png", set.ch.id())), "Celui du personnage", &format!("{} pour le {}.", own.name, set.ch.def().name), "Par défaut", Btn::Ult(None));
                                for c in Ch::ALL {
                                    let i = ult_info(c);
                                    power_card(row, &f, &server, Some(format!("icons/ult_{}.png", c.id())), i.name, &i.desc, &i.extra, Btn::Ult(Some(c)));
                                }
                            });
                            let i = ult_info(set.ult.unwrap_or(set.ch));
                            p.spawn((Text::new(format!("{} : {}", i.name, i.desc)), tf(&f.body, 14.0), TextColor(hex(ASH))));
                        });
                    }
                });
                // résumé + actions
                c.spawn((Text::new(""), tf(&f.display, 13.0), TextColor(hex(BONE)), Summary));
                c.spawn(Node { column_gap: Val::Px(12.0), align_items: AlignItems::Center, ..default() }).with_children(|b| {
                    if on.connected() && !on.is_host() {
                        b.spawn((Text::new("EN ATTENTE DE L’HÔTE…"), tf(&f.display, 16.0), TextColor(hex(ASH))));
                    } else {
                        go_button(b, &f, if on.is_host() { "Lancer la partie en ligne" } else { "Lancer la partie" }, Btn::Play);
                    }
                    ghost_button(b, &f, "Retour", Btn::Back);
                });
            });
        }
        // pied de page : carte affichée, version et mises à jour
        s.spawn(Node { position_type: PositionType::Absolute, right: Val::Px(28.0), bottom: Val::Px(22.0), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, row_gap: Val::Px(2.0), ..default() }).with_children(|ft| {
            ft.spawn((Text::new(""), tf(&f.display, 22.0), TextColor(hex(BONE).with_alpha(0.9)), MapLabel));
            ft.spawn((Text::new(""), tf(&f.body, 12.0), TextColor(hex(ASH).with_alpha(0.8)), StatusText));
        });
    });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn menu_refresh(
    set: Res<Settings>,
    page: Res<Page>,
    btns: Query<(&Btn, &Interaction, &Children, Entity)>,
    mut bg: Query<(&mut BackgroundColor, &mut BorderColor), Without<Swatch>>,
    mut texts: Query<&mut TextColor>,
    mut desc: Query<&mut Text, (With<ModeDesc>, Without<Summary>, Without<MapLabel>)>,
    mut summary: Query<&mut Text, (With<Summary>, Without<ModeDesc>, Without<MapLabel>)>,
    mut mlabel: Query<&mut Text, (With<MapLabel>, Without<ModeDesc>, Without<Summary>)>,
    stage: Res<crate::stage::Stage>,
    prof: Res<Profile>,
    time: Res<Time>,
    mut swatches: Query<(&Swatch, &mut BackgroundColor), Without<Btn>>,
    on: Res<crate::online::Online>,
) {
    for (sw, mut c) in &mut swatches {
        if sw.0 {
            let a = c.0.alpha();
            c.0 = hex(crate::progress::rainbow(time.elapsed_secs())).with_alpha(a);
        }
    }
    for (b, inter, kids, e) in &btns {
        let sel = selected(b, &set, &page, &prof);
        let hover = *inter == Interaction::Hovered;
        let Ok((mut bgc, mut bc)) = bg.get_mut(e) else { continue };
        match b {
            Btn::Char(ch) => {
                let c = hex(ch.def().color);
                bc.0 = if sel { c } else if hover { hex(BONE).with_alpha(0.4) } else { c.with_alpha(0.55) };
                bgc.0 = if sel { c.mix(&Color::srgb(0.08, 0.06, 0.09), 0.72) } else if hover { Color::srgba(1.0, 1.0, 1.0, 0.06) } else { crate::hud::panel() };
            }
            Btn::Skin(_) | Btn::Trail(_) => {
                bc.0 = if sel { hex(GOLD) } else if hover { hex(BONE).with_alpha(0.4) } else { line() };
            }
            Btn::TrainInf(_) => {
                bgc.0 = if sel { hex(EMBER) } else if hover { Color::srgba(1.0, 1.0, 1.0, 0.06) } else { Color::NONE };
                for k in kids.iter() {
                    if let Ok(mut c) = texts.get_mut(k) {
                        c.0 = if sel { hex(INK) } else { hex(ASH) };
                    }
                }
            }
            Btn::Abil(_) | Btn::Ult(_) => {
                bc.0 = if sel { hex(GOLD) } else if hover { hex(BONE).with_alpha(0.4) } else { line() };
                bgc.0 = if sel { Color::srgba(0.16, 0.1, 0.11, 0.92) } else { crate::hud::panel() };
            }
            Btn::Tab(_) => {
                bc.0 = if sel { hex(EMBER) } else { Color::NONE };
                for k in kids.iter() {
                    if let Ok(mut c) = texts.get_mut(k) {
                        c.0 = if sel || hover { hex(BONE) } else { hex(ASH) };
                    }
                }
            }
            Btn::Mode(_) | Btn::Map(_) | Btn::Diff(_) => {
                bgc.0 = if sel { hex(EMBER) } else if hover { Color::srgba(1.0, 1.0, 1.0, 0.06) } else { Color::NONE };
                for k in kids.iter() {
                    if let Ok(mut c) = texts.get_mut(k) {
                        c.0 = if sel { hex(INK) } else { hex(ASH) };
                    }
                }
            }
            Btn::Play | Btn::Again => bgc.0 = if hover { hex(0xff8045) } else { hex(EMBER) },
            Btn::OpenPlay => {
                bgc.0 = if hover { hex(0xff8045) } else { hex(EMBER) };
                bc.0 = bgc.0;
            }
            _ => bc.0 = if hover { hex(BONE) } else { line() },
        }
    }
    if let Ok(mut t) = desc.single_mut() {
        let s = rules().modes[&set.mode].desc.clone();
        if t.0 != s {
            t.0 = s;
        }
    }
    if let Ok(mut t) = summary.single_mut() {
        let map = if set.map == "random" { "Carte au hasard".to_string() } else { meta().map(&set.map).name.clone() };
        let ab = abil_info(set.abil.unwrap_or(set.ch)).name;
        let ul = ult_info(set.ult.unwrap_or(set.ch)).name;
        let tail = if on.connected() { "en ligne".to_string() } else { format!("bots {}", set.diff) };
        let s = format!("{} · {} · {} — {} · {} · {}", set.ch.def().name, ab, ul, rules().modes[&set.mode].name, map, tail).to_uppercase();
        if t.0 != s {
            t.0 = s;
        }
    }
    if let Ok(mut t) = mlabel.single_mut() {
        let s = if set.map == "random" { "CARTE AU HASARD".to_string() } else if stage.id.is_empty() { String::new() } else { meta().map(&stage.id).name.to_uppercase() };
        if t.0 != s {
            t.0 = s;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn buttons(
    mut commands: Commands,
    q: Query<(&Interaction, &Btn), Changed<Interaction>>,
    mut set: ResMut<Settings>,
    mut next: ResMut<NextState<Screen>>,
    mut load: EventWriter<LoadMap>,
    server: Res<AssetServer>,
    old: Query<Entity, With<InMatch>>,
    vmg: VmGroupQ,
    mut paused: ResMut<Paused>,
    mut open: ResMut<crate::settings::SettingsOpen>,
    mut page: ResMut<Page>,
    mut exit: EventWriter<AppExit>,
    mut prof: ResMut<Profile>,
    mut game: Option<ResMut<Game>>,
    mut on: ResMut<crate::online::Online>,
) {
    for (i, b) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        crate::sound::play("hit", 0.5);
        match b {
            Btn::Char(c) => {
                set.ch = *c;
                // la fiche (onglet Personnage) et « celui du personnage » (Pouvoirs) changent
                if page.tab == 1 || page.tab == 2 {
                    page.set_changed();
                }
            }
            Btn::Mode(m) => {
                if PLAYABLE.contains(&m.as_str()) && set.mode != *m {
                    let was = set.mode == "training";
                    set.mode = m.clone();
                    if was || m == "training" {
                        page.set_changed();
                    }
                }
            }
            Btn::TrainInf(v) => set.train_inf = *v,
            Btn::Skin(id) | Btn::Trail(id) => {
                let it = if matches!(b, Btn::Skin(_)) { SKINS.iter().find(|x| x.id == *id) } else { TRAILS.iter().find(|x| x.id == *id) };
                if let Some(it) = it {
                    if it.lvl <= prof.level() {
                        if matches!(b, Btn::Skin(_)) {
                            prof.skin = id.to_string();
                        } else {
                            prof.trail = id.to_string();
                        }
                        prof.save();
                    }
                }
            }
            Btn::EndTraining => {
                if let Some(g) = game.as_mut() {
                    g.end_match(crate::game::Winner::Fighter(P));
                }
                paused.0 = false;
            }
            Btn::Map(m) => {
                set.map = m.clone();
                if m != "random" {
                    load.write(LoadMap(m.clone()));
                }
            }
            Btn::Diff(d) => set.diff = d.clone(),
            Btn::Tab(t) => {
                if page.tab != *t {
                    page.tab = *t;
                }
            }
            Btn::Abil(a) => {
                set.abil = *a;
                page.set_changed();
            }
            Btn::Ult(u) => {
                set.ult = *u;
                page.set_changed();
            }
            Btn::OpenPlay => {
                page.play = true;
                page.tab = 0;
            }
            Btn::Back => {
                set.save();
                page.play = false;
            }
            Btn::Exit => {
                set.save();
                exit.write(AppExit::Success);
            }
            Btn::Host => on.host(&set, &prof),
            Btn::Join => on.join(&set),
            Btn::Leave => on.leave(),
            Btn::Play | Btn::Again if on.connected() => {
                set.save();
                if let Some((mode, map, pl)) = on.start(&set) {
                    on.in_match = true;
                    crate::online::launch(&mut commands, &server, &mut load, &old, &vmg, &prof, &set, mode, map, pl, 0, crate::game::NetSide::Host, &mut next, &mut paused);
                } else if *b == Btn::Again {
                    // pas assez de joueurs : retour au salon
                    on.back_to_lobby();
                    for e in &old {
                        commands.entity(e).despawn();
                    }
                    commands.remove_resource::<Game>();
                    page.play = true;
                    page.tab = 4;
                    next.set(Screen::Menu);
                } else {
                    page.tab = 4;
                }
            }
            Btn::Play | Btn::Again => {
                set.save();
                if let Ok(vg) = vmg.0.single() {
                    start_match(&mut commands, &server, &set, &mut load, &old, vg, &prof);
                    paused.0 = false;
                    next.set(Screen::Playing);
                }
            }
            Btn::Resume => paused.0 = false,
            Btn::Settings => open.0 = true,
            Btn::Quit | Btn::ToMenu => {
                for e in &old {
                    commands.entity(e).despawn();
                }
                commands.remove_resource::<Game>();
                page.play = false;
                if on.connected() {
                    let over = *b == Btn::ToMenu;
                    if over {
                        // fin de partie : tout le monde revient au salon
                        on.back_to_lobby();
                        page.play = true;
                        page.tab = 4;
                    } else {
                        on.leave();
                    }
                }
                next.set(Screen::Menu);
            }
        }
    }
}

fn pause_screen(mut commands: Commands, paused: Res<Paused>, state: Res<State<Screen>>, fonts: Res<Fonts>, imgs: Res<UiImages>, q: Query<Entity, With<PauseRoot>>, game: Option<Res<Game>>) {
    let training = game.as_ref().is_some_and(|g| g.m.training && !g.m.over);
    let want = paused.0 && *state.get() == Screen::Playing;
    let have = !q.is_empty();
    if want == have {
        return;
    }
    if !want {
        for e in &q {
            commands.entity(e).despawn();
        }
        return;
    }
    let f = fonts.clone();
    commands.spawn((screen_bg(&imgs), GlobalZIndex(10), PauseRoot)).with_children(|s| {
        s.spawn(card()).with_children(|c| {
            c.spawn((Text::new("PARTIE EN PAUSE"), tf(&f.display, 12.0), TextColor(hex(EMBER))));
            c.spawn((Text::new("PAUSE"), tf(&f.display, 80.0), TextColor(hex(GOLD))));
            c.spawn(Node { column_gap: Val::Px(12.0), ..default() }).with_children(|b| {
                go_button(b, &f, "Reprendre", Btn::Resume);
                if training {
                    ghost_button(b, &f, "Terminer l'entraînement", Btn::EndTraining);
                }
                ghost_button(b, &f, "Réglages et touches", Btn::Settings);
                ghost_button(b, &f, "Quitter la partie", Btn::Quit);
            });
        });
    });
}

fn spawn_over(mut commands: Commands, fonts: Res<Fonts>, imgs: Res<UiImages>, g: Option<Res<Game>>, mut prof: ResMut<Profile>, on: Res<crate::online::Online>) {
    let Some(g) = g else { return };
    let gain = crate::progress::award(&mut prof, &g);
    let f = fonts.clone();
    let mo = &rules().modes[&g.m.mode];
    let iw = g.i_won();
    let title_col = if iw { CYAN } else { FOE };
    let sub = if g.m.training {
        let pl = g.m.train.played.round() as u32;
        let dur = if pl >= 60 { format!("{} min {:02} s", pl / 60, pl % 60) } else { format!("{pl} s") };
        format!("{} cibles touchées, dont {} en plein centre, en {dur}.", g.m.train.hits, g.m.train.bulls)
    } else if g.m.teams {
        let (a, b) = if g.m.ctf { (g.m.caps[0], g.m.caps[1]) } else { (g.team_score(0), g.team_score(1)) };
        format!("{}{} à {}{}", if iw { "Ton équipe gagne " } else { "L’équipe adverse gagne " }, a.max(b), a.min(b), if g.m.ctf { " (captures)." } else { "." })
    } else {
        match g.m.winner {
            crate::game::Winner::Fighter(w) => {
                let s = g.score_of(w);
                let unit = if g.m.rounds { if s > 1 { "manches" } else { "manche" } } else if g.m.koth { "points" } else { "éliminations" };
                format!("{} avec {} {}.", if w == P { "Tu gagnes".to_string() } else { format!("{} gagne", g.f[w].name) }, s, unit)
            }
            _ => "Partie terminée.".into(),
        }
    };
    let title = if g.m.training { format!("{} POINTS", g.m.train.score) } else if iw { "VICTOIRE".into() } else { "DÉFAITE".into() };
    let title_col = if g.m.training { GOLD } else { title_col };
    let mut rows: Vec<usize> = (0..g.f.len()).collect();
    if g.m.teams {
        let me = g.f[P].team;
        rows.sort_by_key(|&i| ((g.f[i].team != me) as u32, u32::MAX - g.f[i].kills));
    } else {
        rows.sort_by_key(|&i| (u32::MAX - g.score_of(i), u32::MAX - g.f[i].kills));
    }
    let best_title = if g.m.training { "CONSEIL" } else { "TON MEILLEUR MOMENT" };
    let best = if g.m.training {
        if g.m.train.bulls < g.m.train.hits / 3 { "Vise le centre jaune des cibles : il rapporte 25 points au lieu de 10.".to_string() } else { "Beau tir ! Les cibles qui bougent se touchent mieux quand tu les attends au bout de leur course.".to_string() }
    } else {
        match &g.m.best {
        None => "Pas encore de moment fort : la prochaine partie sera la bonne.".to_string(),
        Some(Best::Multi(n)) => format!("{} élimination en moins de 4 secondes.", if *n >= 3 { "Triple" } else { "Double" }),
        Some(Best::Snipe(d, v)) => format!("Tir à la tête au sniper sur {v} à {d} m."),
        Some(Best::Hit(a, how, v)) => format!("Ton coup le plus fort : {a} dégâts ({}) sur {v}.", rules().how.get(how).cloned().unwrap_or_else(|| how.clone())),
        }
    };
    commands.spawn((screen_bg(&imgs), OverRoot)).with_children(|s| {
        s.spawn(card()).with_children(|c| {
            c.spawn((Text::new(format!("{} · {}", mo.name, meta().map(&g.m.map).name).to_uppercase()), tf(&f.display, 12.0), TextColor(hex(EMBER))));
            c.spawn((Text::new(title), tf(&f.display, 80.0), TextColor(hex(title_col))));
            c.spawn((Text::new(sub), tf(&f.body, 17.0), TextColor(hex(BONE))));
            c.spawn((Node { flex_direction: FlexDirection::Column, border: UiRect::all(Val::Px(1.0)), ..default() }, BorderColor(line()))).with_children(|t| {
                let head = ["JOUEUR", if g.m.training { "POINTS" } else if g.m.rounds { "MANCHES" } else if g.m.teams { "ÉQUIPE" } else if g.m.koth { "POINTS" } else { "SCORE" }, "ÉLIM.", "MORTS", "DÉGÂTS", "PRÉCISION"];
                let widths = [240.0, 80.0, 70.0, 70.0, 80.0, 90.0];
                let mk_row = |t: &mut ChildSpawnerCommands, cells: Vec<String>, color: u32, bg: Color, font: &Handle<Font>, size: f32| {
                    t.spawn((Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)), border: UiRect::bottom(Val::Px(1.0)), ..default() }, BackgroundColor(bg), BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.06)))).with_children(|r| {
                        for (k, cell) in cells.into_iter().enumerate() {
                            r.spawn((Node { width: Val::Px(widths[k]), justify_content: if k == 0 { JustifyContent::FlexStart } else { JustifyContent::FlexEnd }, ..default() },)).with_children(|x| {
                                x.spawn((Text::new(cell), tf(font, size), TextColor(hex(color))));
                            });
                        }
                    });
                };
                mk_row(t, head.iter().map(|s| s.to_string()).collect(), ASH, Color::NONE, &f.display, 11.0);
                for &i in &rows {
                    let fi = &g.f[i];
                    let won = match g.m.winner {
                        crate::game::Winner::Fighter(w) => w == i,
                        crate::game::Winner::Team(tm) => tm == fi.team,
                        _ => false,
                    };
                    let score = if g.m.training { g.m.train.score.to_string() } else if g.m.teams { if fi.team == g.f[P].team { "Toi".to_string() } else { "Adverse".into() } } else { g.score_of(i).to_string() };
                    let acc = if fi.shots > 0 { fi.hits * 100 / fi.shots } else { 0 };
                    let name = format!("{}{} · {}", fi.name, if i == P { " (toi)" } else { "" }, fi.ch.def().name);
                    mk_row(t, vec![name, score, fi.kills.to_string(), fi.deaths.to_string(), (fi.dealt.round() as i32).to_string(), format!("{acc} %")], if won { GOLD } else { BONE }, if i == P { Color::srgba(63.0 / 255.0, 224.0 / 255.0, 1.0, 0.08) } else { Color::NONE }, &f.body, 14.0);
                }
            });
            c.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::left(Val::Px(12.0)), border: UiRect::left(Val::Px(3.0)), ..default() }, BorderColor(hex(GOLD)))).with_children(|b| {
                b.spawn((Text::new(best_title), tf(&f.display, 12.0), TextColor(hex(GOLD))));
                b.spawn((Text::new(best), tf(&f.body, 15.0), TextColor(hex(BONE))));
            });
            // expérience gagnée
            c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), padding: UiRect::all(Val::Px(14.0)), border: UiRect::all(Val::Px(1.0)), width: Val::Px(460.0), ..default() }, BackgroundColor(crate::hud::panel()), BorderColor(line()))).with_children(|x| {
                x.spawn((Text::new(format!("+{} XP", gain.xp)), tf(&f.display, 26.0), TextColor(hex(GOLD))));
                x.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                    let lvl = if gain.after.lvl > gain.before { format!("NIVEAU {} ATTEINT !", gain.after.lvl) } else { format!("NIVEAU {}", gain.after.lvl) };
                    r.spawn((Text::new(lvl), tf(&f.display, 13.0), TextColor(hex(BONE))));
                    r.spawn((Text::new(format!("{} / {} XP", gain.after.rem, gain.after.need)), tf(&f.display, 12.0), TextColor(hex(ASH))));
                });
                x.spawn((Node { height: Val::Px(8.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)))).with_children(|b| {
                    b.spawn((Node { width: Val::Percent(gain.after.rem as f32 / gain.after.need as f32 * 100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(hex(EMBER))));
                });
                if !gain.unlocked.is_empty() {
                    x.spawn((Text::new(format!("Débloqué : {}", gain.unlocked.join(", "))), tf(&f.body_bold, 14.0), TextColor(hex(crate::hud::HEAL))));
                }
            });
            c.spawn(Node { column_gap: Val::Px(12.0), ..default() }).with_children(|b| {
                if on.connected() && !on.is_host() {
                    b.spawn((Text::new("L’HÔTE PEUT RELANCER LA PARTIE"), tf(&f.display, 15.0), TextColor(hex(ASH))));
                    ghost_button(b, &f, "Salon", Btn::ToMenu);
                } else if on.connected() {
                    go_button(b, &f, "Relancer la partie", Btn::Again);
                    ghost_button(b, &f, "Salon", Btn::ToMenu);
                } else {
                    go_button(b, &f, "Rejouer", Btn::Again);
                    ghost_button(b, &f, "Menu", Btn::ToMenu);
                }
            });
        });
    });
}

fn update_status(up: Res<Updater>, mut q: Query<&mut Text, With<StatusText>>, state: Res<State<Screen>>, keys: Res<ButtonInput<KeyCode>>) {
    let st = up.get();
    if let UpStatus::Ready(_) = st {
        if *state.get() == Screen::Menu || keys.just_pressed(KeyCode::F5) {
            crate::update::restart();
        }
    }
    let Ok(mut t) = q.single_mut() else { return };
    let s = format!(
        "Brasier v{} · {}",
        crate::update::VERSION,
        match st {
            UpStatus::Checking => "recherche de mise à jour…".to_string(),
            UpStatus::UpToDate => "à jour".into(),
            UpStatus::Downloading(p) => format!("téléchargement de la mise à jour : {p} %"),
            UpStatus::Ready(v) => format!("version {v} installée, redémarrage…"),
            UpStatus::Failed(e) => format!("mise à jour impossible : {e}"),
            UpStatus::Disabled => "mises à jour désactivées".into(),
        }
    );
    if t.0 != s {
        t.0 = s;
    }
}

/// Mode test : lance une partie automatiquement (BRASIER_AUTOPLAY=mode,carte,perso).
#[allow(clippy::too_many_arguments)]
fn test_autostart(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<Screen>>,
    mut set: ResMut<Settings>,
    mut next: ResMut<NextState<Screen>>,
    mut load: EventWriter<LoadMap>,
    server: Res<AssetServer>,
    old: Query<Entity, With<InMatch>>,
    vmg: VmGroupQ,
    mut done: Local<bool>,
    prof: Res<Profile>,
) {
    if *done || *state.get() != Screen::Menu || time.elapsed_secs() < 2.0 {
        return;
    }
    let Ok(v) = std::env::var("BRASIER_AUTOPLAY") else { return };
    *done = true;
    let parts: Vec<&str> = v.split(',').collect();
    set.mode = parts.first().unwrap_or(&"ffa").to_string();
    set.map = parts.get(1).unwrap_or(&"cratere").to_string();
    set.ch = Ch::from_id(parts.get(2).unwrap_or(&"pyro"));
    if let Ok(vg) = vmg.0.single() {
        start_match(&mut commands, &server, &set, &mut load, &old, vg, &prof);
        next.set(Screen::Playing);
    }
}

/// Le menu et la pause disparaissent derrière l'écran des réglages.
fn hide_behind_settings(open: Res<crate::settings::SettingsOpen>, mut q: Query<&mut Visibility, Or<(With<MenuRoot>, With<PauseRoot>)>>) {
    let want = if open.0 { Visibility::Hidden } else { Visibility::Inherited };
    for mut v in &mut q {
        if *v != want {
            *v = want;
        }
    }
}

/// Mode test : ouvre une page du menu (BRASIER_MENU_PAGE=0, 1 ou 2 pour les onglets).
fn test_page(mut page: ResMut<Page>, time: Res<Time>, mut done: Local<bool>) {
    if *done || time.elapsed_secs() < 2.0 {
        return;
    }
    *done = true;
    if let Some(t) = std::env::var("BRASIER_MENU_PAGE").ok().and_then(|v| v.parse::<u8>().ok()) {
        page.play = true;
        page.tab = t;
    }
}
