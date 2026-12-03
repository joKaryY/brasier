//! Parties en ligne : salon (créer / rejoindre avec un code), lancement de la
//! partie et échange des messages avec la simulation.

use crate::game::{rand, FlagState, Fx, Game, MatchCfg, NetSide, Winner, P, PK, W};
use crate::net::{self, NetEv, NetLink, Role, LP, MState, Msg, PState};
use crate::play::{InMatch, Paused, Screen, Settings, VmGroupQ};
use crate::progress::Profile;
use crate::stage::LoadMap;
use bevy::prelude::*;

pub struct OnlinePlugin;

impl Plugin for OnlinePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Online>().add_systems(PreUpdate, pump).add_systems(PostUpdate, (send_out, share_profile)).add_systems(Update, test_net);
    }
}

/// État de la connexion et du salon.
#[derive(Resource, Default)]
pub struct Online {
    pub link: Option<NetLink>,
    pub code: String,
    /// Code en cours de saisie pour rejoindre.
    pub typing: String,
    pub status: String,
    pub err: bool,
    pub lobby: Vec<LP>,
    pub mode: String,
    pub map: String,
    pub in_match: bool,
    /// Incrémenté à chaque changement du salon (pour rafraîchir le menu).
    pub rev: u32,
    st_t: f32,
    ms_t: f32,
    sent_me: Option<LP>,
}

impl Online {
    pub fn role(&self) -> Option<Role> {
        self.link.as_ref().map(|l| l.role)
    }
    pub fn is_host(&self) -> bool {
        self.role() == Some(Role::Host)
    }
    pub fn connected(&self) -> bool {
        self.link.is_some()
    }
    fn set_status(&mut self, s: &str, err: bool) {
        self.status = s.into();
        self.err = err;
        self.rev += 1;
    }
    pub fn host(&mut self, set: &Settings, prof: &Profile) {
        self.leave();
        match net::host(my_name(set)) {
            Ok(l) => {
                self.link = Some(l);
                self.lobby = vec![my_lp(set, prof, 0)];
                self.set_status("Création de la partie…", false);
            }
            Err(e) => self.set_status(&format!("Impossible d’ouvrir le réseau : {e}"), true),
        }
    }
    pub fn join(&mut self, set: &Settings) {
        let code = net::clean_code(&self.typing);
        if code.len() != 4 {
            self.set_status("Le code fait 4 caractères.", true);
            return;
        }
        self.leave();
        match net::join(&code, my_name(set)) {
            Ok(l) => {
                self.link = Some(l);
                self.code = code;
                self.set_status("Recherche de la partie…", false);
            }
            Err(e) => self.set_status(&format!("Impossible d’ouvrir le réseau : {e}"), true),
        }
    }
    pub fn leave(&mut self) {
        if let Some(l) = self.link.take() {
            l.close();
        }
        self.lobby.clear();
        self.code.clear();
        self.in_match = false;
        self.sent_me = None;
        self.status.clear();
        self.err = false;
        self.rev += 1;
    }
    fn send(&self, to: Option<u8>, rel: bool, m: &Msg) {
        if let Some(l) = &self.link {
            l.send(to, rel, m);
        }
    }
    /// L'hôte lance la partie avec le mode et la carte choisis.
    pub fn start(&mut self, set: &Settings) -> Option<(String, String, Vec<LP>)> {
        if !self.is_host() {
            return None;
        }
        let n = self.lobby.len();
        if n < 2 {
            self.set_status("Il faut au moins 2 joueurs. Donne le code à tes amis !", true);
            return None;
        }
        let mode = if set.mode == "training" { "ffa".to_string() } else { set.mode.clone() };
        if mode == "duel" && n != 2 {
            self.set_status("Le duel se joue à 2. Choisis un autre mode pour 3 ou 4 joueurs.", true);
            return None;
        }
        let map = if set.map == "random" { crate::data::MAP_IDS[fastrand::usize(0..crate::data::MAP_IDS.len())].to_string() } else { set.map.clone() };
        let mut pl = self.lobby.clone();
        pl.sort_by_key(|p| p.slot);
        self.send(None, true, &Msg::Start { mode: mode.clone(), map: map.clone(), players: pl.clone() });
        if let Some(l) = &self.link {
            l.set_open(false);
        }
        self.set_status("", false);
        Some((mode, map, pl))
    }
    /// Retour au salon après une partie.
    pub fn back_to_lobby(&mut self) {
        self.in_match = false;
        if self.is_host() {
            self.send(None, true, &Msg::Back);
            if let Some(l) = &self.link {
                l.set_open(true);
            }
        }
        self.rev += 1;
    }
}

fn my_name(set: &Settings) -> String {
    if set.nick.trim().is_empty() {
        "Joueur".into()
    } else {
        set.nick.trim().chars().take(16).collect()
    }
}

fn my_lp(set: &Settings, prof: &Profile, slot: u8) -> LP {
    LP {
        slot,
        name: my_name(set),
        ch: set.ch.id().into(),
        abil: set.abil.unwrap_or(set.ch).id().into(),
        ult: set.ult.unwrap_or(set.ch).id().into(),
        skin: prof.skin.clone(),
        trail: prof.trail.clone(),
    }
}

/// Lance une partie en ligne sur ce PC.
#[allow(clippy::too_many_arguments)]
pub fn launch(commands: &mut Commands, server: &AssetServer, load: &mut EventWriter<LoadMap>, old: &Query<Entity, With<InMatch>>, vmg: &VmGroupQ, prof: &Profile, set: &Settings, mode: String, map: String, pl: Vec<LP>, me: u8, side: NetSide, next: &mut NextState<Screen>, paused: &mut Paused) {
    let Ok(vg) = vmg.0.single() else { return };
    let cfg = MatchCfg { mode, map, ch: set.ch, diff: set.diff.clone(), nick: set.nick.clone(), abil: set.abil, ult: set.ult, train_inf: false, online: Some((pl, me, side)) };
    crate::play::start_match_cfg(commands, server, cfg, load, old, vg, prof);
    paused.0 = false;
    next.set(Screen::Playing);
}

#[allow(clippy::too_many_arguments)]
fn pump(
    mut commands: Commands,
    mut on: ResMut<Online>,
    mut game: Option<ResMut<Game>>,
    set: Res<Settings>,
    prof: Res<Profile>,
    server: Res<AssetServer>,
    mut load: EventWriter<LoadMap>,
    old: Query<Entity, With<InMatch>>,
    vmg: VmGroupQ,
    mut next: ResMut<NextState<Screen>>,
    mut paused: ResMut<Paused>,
    mut page: ResMut<crate::menu::Page>,
) {
    let Some(link) = &on.link else { return };
    let evs: Vec<NetEv> = link.rx.lock().map(|r| r.try_iter().collect()).unwrap_or_default();
    let me = link.my_slot();
    for ev in evs {
        match ev {
            NetEv::Ready { code, online } => {
                on.code = code;
                let s = if online { "Partie créée. Donne le code à tes amis." } else { "Partie créée, visible seulement en réseau local (internet indisponible)." };
                on.set_status(s, false);
            }
            NetEv::Joined { slot } => {
                let lp = my_lp(&set, &prof, slot);
                on.send(Some(0), true, &Msg::Me { p: lp.clone() });
                on.sent_me = Some(lp);
                on.set_status("Connecté ! En attente du lancement par l’hôte…", false);
            }
            NetEv::PeerIn { slot, name } => {
                on.lobby.retain(|p| p.slot != slot);
                on.lobby.push(LP { slot, name: name.clone(), ch: "pyro".into(), abil: "pyro".into(), ult: "pyro".into(), skin: String::new(), trail: String::new() });
                on.lobby.sort_by_key(|p| p.slot);
                on.set_status(&format!("{name} a rejoint la partie."), false);
                broadcast_lobby(&on, &set);
            }
            NetEv::PeerOut { slot } => {
                let name = on.lobby.iter().find(|p| p.slot == slot).map(|p| p.name.clone()).unwrap_or_default();
                on.lobby.retain(|p| p.slot != slot);
                on.set_status(&format!("{name} a quitté la partie."), false);
                broadcast_lobby(&on, &set);
                if on.in_match {
                    on.send(None, true, &Msg::Left { slot });
                    if let Some(g) = game.as_mut() {
                        player_left(g, slot);
                    }
                }
            }
            NetEv::Error(e) => {
                let was = on.in_match;
                on.leave();
                on.set_status(&e, true);
                if was {
                    for e in &old {
                        commands.entity(e).despawn();
                    }
                    commands.remove_resource::<Game>();
                    page.play = true;
                    page.tab = 4;
                    next.set(Screen::Menu);
                }
                return;
            }
            NetEv::Msg { from, m } => match m {
                Msg::Me { mut p } => {
                    if on.is_host() {
                        p.slot = from;
                        p.name = p.name.chars().take(16).collect();
                        if let Some(x) = on.lobby.iter_mut().find(|x| x.slot == from) {
                            *x = p;
                        }
                        on.rev += 1;
                        broadcast_lobby(&on, &set);
                    }
                }
                Msg::Lobby { players, mode, map } => {
                    on.lobby = players;
                    on.mode = mode;
                    on.map = map;
                    on.rev += 1;
                }
                Msg::Start { mode, map, players } => {
                    if !on.is_host() {
                        on.in_match = true;
                        on.set_status("", false);
                        launch(&mut commands, &server, &mut load, &old, &vmg, &prof, &set, mode, map, players, me, NetSide::Guest, &mut next, &mut paused);
                        return;
                    }
                }
                Msg::Back => {
                    if !on.is_host() && on.in_match {
                        on.in_match = false;
                        for e in &old {
                            commands.entity(e).despawn();
                        }
                        commands.remove_resource::<Game>();
                        page.play = true;
                        page.tab = 4;
                        on.set_status("L’hôte est revenu au salon. En attente du lancement…", false);
                        next.set(Screen::Menu);
                        return;
                    }
                }
                Msg::Left { slot } => {
                    if let Some(g) = game.as_mut() {
                        player_left(g, slot);
                    }
                }
                m => {
                    if let Some(g) = game.as_mut() {
                        if g.net != NetSide::Off {
                            apply(g, from, me, m);
                        }
                    }
                }
            },
        }
    }
}

/// Mode test : BRASIER_NET=host ou join (avec BRASIER_CODE), lance tout seul.
#[allow(clippy::too_many_arguments)]
fn test_net(
    mut commands: Commands,
    mut on: ResMut<Online>,
    time: Res<Time>,
    set: Res<Settings>,
    prof: Res<Profile>,
    server: Res<AssetServer>,
    mut load: EventWriter<LoadMap>,
    old: Query<Entity, With<InMatch>>,
    vmg: VmGroupQ,
    mut next: ResMut<NextState<Screen>>,
    mut paused: ResMut<Paused>,
    mut step: Local<u8>,
    game: Option<Res<Game>>,
    mut log_t: Local<f32>,
) {
    let Ok(mode) = std::env::var("BRASIER_NET") else { return };
    let t = time.elapsed_secs();
    if let Some(g) = game {
        if t - *log_t > 2.0 {
            *log_t = t;
            let s: Vec<String> = g.f.iter().map(|f| format!("{}[{}] k{} d{} pv{:.0}{}", f.name, f.slot, f.kills, f.deaths, f.hp, if f.dead { " mort" } else { "" })).collect();
            eprintln!("NET {mode} t={t:.0} {} over={}", s.join(" | "), g.m.over);
        }
    }
    match (*step, mode.as_str()) {
        (0, "host" | "hostonly") if t > 2.0 => {
            on.host(&set, &prof);
            *step = 1;
        }
        (1, "host") if on.lobby.len() >= 2 && !on.code.is_empty() => {
            if let Some((mode, map, pl)) = on.start(&set) {
                on.in_match = true;
                launch(&mut commands, &server, &mut load, &old, &vmg, &prof, &set, mode, map, pl, 0, NetSide::Host, &mut next, &mut paused);
                *step = 2;
            }
        }
        (0, "join") if t > 4.0 => {
            on.typing = std::env::var("BRASIER_CODE").unwrap_or_default();
            on.join(&set);
            *step = 1;
        }
        _ => {}
    }
}

fn broadcast_lobby(on: &Online, set: &Settings) {
    if on.is_host() {
        on.send(None, true, &Msg::Lobby { players: on.lobby.clone(), mode: set.mode.clone(), map: set.map.clone() });
    }
}

/// Garde le salon à jour quand on change de personnage ou de pouvoirs.
fn share_profile(mut on: ResMut<Online>, set: Res<Settings>, prof: Res<Profile>, mut last: Local<(String, String)>) {
    if !on.connected() || on.in_match {
        return;
    }
    if on.is_host() {
        let lp = my_lp(&set, &prof, 0);
        let mm = (set.mode.clone(), set.map.clone());
        let changed = on.lobby.first().is_some_and(|x| x.slot == 0 && *x != lp) || *last != mm;
        if changed {
            *last = mm;
            if let Some(x) = on.lobby.iter_mut().find(|x| x.slot == 0) {
                *x = lp;
            }
            on.rev += 1;
            broadcast_lobby(&on, &set);
        }
    } else if let Some(s) = on.sent_me.clone() {
        let lp = my_lp(&set, &prof, s.slot);
        if lp != s {
            on.send(Some(0), true, &Msg::Me { p: lp.clone() });
            on.sent_me = Some(lp);
        }
    }
}

fn idx(g: &Game, slot: u8) -> Option<usize> {
    g.f.iter().position(|f| f.slot == slot)
}

fn player_left(g: &mut Game, slot: u8) {
    if let Some(i) = idx(g, slot) {
        if i == P {
            return;
        }
        let f = &mut g.f[i];
        if !f.gone {
            f.gone = true;
            f.dead = true;
            f.dead_t = 99.0;
            let t = format!("{} a quitté la partie", f.name);
            g.feed_text(t);
            for fl in &mut g.m.flags {
                if fl.state == FlagState::Carried(i) {
                    fl.state = FlagState::Base;
                    fl.pos = fl.base;
                }
            }
        }
    }
}

fn arr(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}
fn v3(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

fn pk(id: &str) -> Option<PK> {
    [PK::Fb, PK::Ice, PK::Shur, PK::Gren, PK::Met, PK::Bolt, PK::Blood].into_iter().find(|k| k.id() == id)
}

/// Applique un message d'un autre joueur à la simulation locale.
pub fn apply(g: &mut Game, from: u8, me: u8, m: Msg) {
    let Some(e) = idx(g, from) else { return };
    if e == P {
        return;
    }
    match m {
        Msg::St { s } => {
            let f = &mut g.f[e];
            if f.gone {
                return;
            }
            f.net_tgt = arr(s.p);
            f.vel = arr(s.v);
            f.yaw = s.yaw;
            f.pitch = s.pitch;
            if !f.dead {
                f.hp = s.hp;
            }
            f.max_hp = s.mhp;
            f.weapon = W::from_id(&s.w);
            f.special = s.sp.as_deref().map(W::from_id);
            let fl = |b: u16| s.fl & b != 0;
            f.shield_t = if fl(1) { f.shield_t.max(0.15) } else { 0.0 };
            f.invis_t = if fl(2) { f.invis_t.max(0.15) } else { 0.0 };
            f.bliz_t = if fl(4) { f.bliz_t.max(0.15) } else { 0.0 };
            f.zoom = fl(8);
            f.on_ground = fl(16);
            if fl(32) && f.punch_t <= 0.0 {
                f.punch_t = 0.3;
            }
            if fl(64) && f.cast_t <= 0.0 {
                f.cast_t = 0.35;
            }
            f.dash_t = if fl(128) { 0.05 } else { 0.0 };
            f.ghost_t = if fl(256) { f.ghost_t.max(0.15) } else { 0.0 };
            f.bat_t = if fl(512) { f.bat_t.max(0.15) } else { 0.0 };
            f.ult = s.ult;
        }
        Msg::Shot { w, a, b } => {
            let w = W::from_id(&w);
            let mz = arr(a);
            g.f[e].shots += 1;
            if w == W::Flamer {
                for end in &b {
                    for k in 1..=4 {
                        let p = mz + (arr(*end) - mz) * (k as f32 / 4.0) + Vec3::new(rand(-0.15, 0.15), rand(-0.1, 0.2), rand(-0.15, 0.15));
                        g.fx.push(Fx::Burst { p, color: if k % 2 == 0 { 0xffb347 } else { 0xff5a20 }, n: 2, speed: 1.5, life: 0.35, grav: -3.0 });
                    }
                }
            } else {
                let sniper = w == W::Sniper;
                for end in &b {
                    g.fx.push(Fx::Tracer { a: mz, b: arr(*end), color: if sniper { 0xff6a8a } else { 0xff5577 }, thick: if sniper { 2.2 } else { 1.0 }, life: if sniper { 0.25 } else { 0.09 } });
                }
            }
            g.fx.push(Fx::Flash { p: mz, color: 0xffb060, intensity: 2.5, dur: 0.06, dist: 8.0 });
            g.fx.push(Fx::Smoke { p: mz, n: 2, size: 0.22, color: 0xb8b0a8 });
            g.fx.push(Fx::Sound(w.id(), 0.6));
        }
        Msg::Proj { k, o, d } => {
            if let Some(k) = pk(&k) {
                g.spawn_proj(k, arr(o), arr(d), Some(e));
            }
        }
        Msg::Hurt { t, amt, kind, w, from: fp } => {
            if t == me {
                g.net_in = true;
                g.damage(P, amt, Some(e), &kind, fp.map(arr), w.as_deref());
                g.net_in = false;
            }
        }
        Msg::Kick { t, dx, dz, up, add } => {
            if t == me && !g.f[P].dead {
                g.kick(P, dx, dz, up, add);
            }
        }
        Msg::Died { by, how } => {
            if !g.f[e].dead {
                let k = by.and_then(|b| idx(g, b));
                g.f[e].hp = 0.0;
                g.net_in = true;
                g.kill(e, k, &how);
                g.net_in = false;
            }
        }
        Msg::Resp { p } => {
            let f = &mut g.f[e];
            let ult = f.ult;
            f.reset_state();
            f.ult = ult;
            f.pos = arr(p);
            f.net_tgt = f.pos;
            f.shield_t = 1.2;
        }
        Msg::Pick { k, i } => {
            let i = i as usize;
            if k == 0 {
                if let Some(pk) = g.packs.get_mut(i) {
                    pk.active = false;
                    pk.t = 15.0;
                    let p = pk.pos;
                    g.fx.push(Fx::Burst { p: p + Vec3::Y * 0.8, color: 0x5dff9a, n: 14, speed: 4.0, life: 0.6, grav: 2.0 });
                }
            } else if let Some(ws) = g.wsp.get_mut(i) {
                ws.active = false;
                ws.t = 20.0;
                let (p, c) = (ws.pos, ws.w.def().color);
                g.fx.push(Fx::Burst { p: p + Vec3::Y, color: c, n: 14, speed: 4.0, life: 0.6, grav: 2.0 });
            }
        }
        Msg::Brk { i } => {
            let i = i as usize;
            if i < g.world.obs.len() {
                g.net_in = true;
                g.hit_crate(i, 9999.0);
                g.net_in = false;
            }
        }
        Msg::Zap { k, a, b } => g.zap_visual(k, arr(a), arr(b)),
        Msg::Ult => {
            let t = format!("{} lance son ultime : {}", g.f[e].name, g.f[e].ultk.def().ult);
            g.feed_text(t);
            g.fx.push(Fx::Sound("ult", 0.6));
        }
        Msg::Ms { s } => {
            if g.net == NetSide::Guest {
                apply_ms(g, s);
            }
        }
        Msg::RoundEnd { w } => {
            if g.net == NetSide::Guest {
                let w = w.and_then(|w| idx(g, w));
                g.round_end(w);
            }
        }
        Msg::RoundStart { n } => {
            if g.net == NetSide::Guest {
                g.start_round(n);
            }
        }
        Msg::End { kind, v } => {
            if g.net == NetSide::Guest {
                let w = match kind {
                    1 => idx(g, v as u8).map(Winner::Fighter).unwrap_or(Winner::None),
                    2 => Winner::Team(v),
                    _ => Winner::None,
                };
                g.end_match(w);
            }
        }
        Msg::FlagEv { fi, kind, who } => {
            if g.net == NetSide::Guest && (fi as usize) < g.m.flags.len() {
                let who = who.and_then(|w| idx(g, w));
                let fi = fi as usize;
                match kind.as_str() {
                    "take" => {
                        if let Some(w) = who {
                            g.m.flags[fi].state = FlagState::Carried(w);
                        }
                    }
                    "drop" => g.m.flags[fi].state = FlagState::Dropped,
                    _ => {
                        let fl = &mut g.m.flags[fi];
                        fl.state = FlagState::Base;
                        fl.pos = fl.base;
                    }
                }
                g.flag_event(fi, &kind, who);
            }
        }
        _ => {}
    }
}

fn apply_ms(g: &mut Game, s: MState) {
    let n = g.f.len();
    for i in 0..n {
        let sl = g.f[i].slot as usize;
        if let Some(r) = s.rw.get(sl) {
            g.m.round_wins[i] = *r;
        }
        if let Some(k) = s.kp.get(sl) {
            g.m.kp[i] = *k;
        }
        if let Some(k) = s.kills.get(sl) {
            g.f[i].kills = *k;
        }
    }
    g.m.zone_r = s.zr;
    g.m.caps = s.caps;
    for (fi, (st, c, p)) in s.flags.iter().enumerate() {
        if let Some(fl) = g.m.flags.get_mut(fi) {
            fl.state = match st {
                1 => c.and_then(|c| g.f.iter().position(|f| f.slot == c)).map(FlagState::Carried).unwrap_or(FlagState::Base),
                2 => FlagState::Dropped,
                _ => FlagState::Base,
            };
            fl.pos = arr(*p);
        }
    }
    let (hi, ht, ho, hc) = s.hill;
    if g.m.koth && g.m.hill.idx != hi as usize {
        g.banner("LA COLLINE BOUGE", "Nouvelle zone : suis le marqueur doré", 1.6, 3);
        g.fx.push(Fx::Sound("go", 1.0));
    }
    g.m.hill.idx = hi as usize;
    g.m.hill.t = ht;
    g.m.hill.owner = ho.and_then(|o| g.f.iter().position(|f| f.slot == o));
    g.m.hill.contested = hc;
}

fn make_ms(g: &Game) -> MState {
    let ns = g.f.iter().map(|f| f.slot as usize + 1).max().unwrap_or(1);
    let mut rw = vec![0; ns];
    let mut kp = vec![0.0; ns];
    let mut kills = vec![0; ns];
    for (i, f) in g.f.iter().enumerate() {
        rw[f.slot as usize] = g.m.round_wins[i];
        kp[f.slot as usize] = g.m.kp[i];
        kills[f.slot as usize] = f.kills;
    }
    MState {
        round: g.m.round,
        ro: g.m.round_over,
        rw,
        zr: g.m.zone_r,
        caps: g.m.caps,
        flags: g
            .m
            .flags
            .iter()
            .map(|fl| match fl.state {
                FlagState::Base => (0, None, v3(fl.pos)),
                FlagState::Carried(c) => (1, Some(g.f[c].slot), v3(fl.pos)),
                FlagState::Dropped => (2, None, v3(fl.pos)),
            })
            .collect(),
        hill: (g.m.hill.idx as u32, g.m.hill.t, g.m.hill.owner.map(|o| g.f[o].slot), g.m.hill.contested),
        kp,
        kills,
    }
}

fn my_state(g: &Game) -> PState {
    let f = &g.f[P];
    let mut fl = 0u16;
    let mut b = |c: bool, v: u16| {
        if c {
            fl |= v;
        }
    };
    b(f.shield_t > 0.0, 1);
    b(f.invis_t > 0.0, 2);
    b(f.bliz_t > 0.0, 4);
    b(f.zoom, 8);
    b(f.on_ground, 16);
    b(f.punch_t > 0.0, 32);
    b(f.cast_t > 0.0, 64);
    b(f.dash_t > 0.0, 128);
    b(f.ghost_t > 0.0, 256);
    b(f.bat_t > 0.0, 512);
    PState { p: v3(f.pos), v: v3(f.vel), yaw: f.yaw, pitch: f.pitch, hp: f.hp, mhp: f.max_hp, w: f.weapon.id().into(), sp: f.special.map(|s| s.id().into()), fl, ult: f.ult }
}

fn send_out(mut on: ResMut<Online>, game: Option<ResMut<Game>>, time: Res<Time>) {
    let Some(mut g) = game else { return };
    if g.net == NetSide::Off {
        g.out.clear();
        return;
    }
    let out: Vec<Msg> = g.out.drain(..).collect();
    if on.link.is_none() {
        return;
    }
    for m in out {
        match &m {
            Msg::Hurt { t, .. } | Msg::Kick { t, .. } => on.send(Some(*t), true, &m),
            Msg::Shot { .. } => on.send(None, false, &m),
            _ => on.send(None, true, &m),
        }
    }
    let dt = time.delta_secs();
    on.st_t -= dt;
    if on.st_t <= 0.0 {
        on.st_t = 1.0 / 30.0;
        on.send(None, false, &Msg::St { s: my_state(&g) });
    }
    if g.net == NetSide::Host {
        on.ms_t -= dt;
        if on.ms_t <= 0.0 {
            on.ms_t = 0.1;
            on.send(None, false, &Msg::Ms { s: make_ms(&g) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Input, MatchCfg};

    fn lp(slot: u8, ch: &str) -> LP {
        LP { slot, name: format!("J{slot}"), ch: ch.into(), abil: ch.into(), ult: ch.into(), skin: String::new(), trail: String::new() }
    }

    fn new_game(mode: &str, pl: &[LP], me: u8, side: NetSide) -> Game {
        Game::new(&MatchCfg { mode: mode.into(), map: "cratere".into(), ch: crate::game::Ch::Pyro, diff: "normal".into(), nick: String::new(), abil: None, ult: None, train_inf: false, online: Some((pl.to_vec(), me, side)) })
    }

    /// Envoie les messages de `a` (place `sa`) à tous les autres jeux.
    fn route(games: &mut [(Game, u8)], from: usize) {
        let sa = games[from].1;
        let out: Vec<Msg> = games[from].0.out.drain(..).collect();
        let st = my_state(&games[from].0);
        let ms = (games[from].0.net == NetSide::Host).then(|| make_ms(&games[from].0));
        for (k, (g, sb)) in games.iter_mut().enumerate() {
            if k == from {
                continue;
            }
            for m in &out {
                if let Msg::Hurt { t, .. } | Msg::Kick { t, .. } = m {
                    if t != sb {
                        continue;
                    }
                }
                apply(g, sa, *sb, m.clone());
            }
            apply(g, sa, *sb, Msg::St { s: st.clone() });
            if let Some(ms) = &ms {
                apply(g, sa, *sb, Msg::Ms { s: ms.clone() });
            }
        }
    }

    fn aim(g: &mut Game, target: Vec3) {
        let d = (target + Vec3::Y * 1.1 - g.cam_pos()).normalize();
        g.f[P].yaw = (-d.x).atan2(-d.z);
        g.f[P].pitch = d.y.asin();
    }

    #[test]
    fn duel_en_ligne() {
        let pl = vec![lp(0, "pyro"), lp(1, "givre")];
        let mut games = vec![(new_game("ffa", &pl, 0, NetSide::Host), 0u8), (new_game("ffa", &pl, 1, NetSide::Guest), 1u8)];
        for (g, _) in games.iter_mut() {
            g.m.win = 3;
        }
        // l'autre joueur est à l'indice 1 chez chacun
        assert!(games[0].0.f[1].remote && games[1].0.f[1].remote);
        assert_eq!(games[1].0.f[0].slot, 1);
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        while t < 90.0 && !(games[0].0.m.over && games[1].0.m.over) {
            t += dt;
            // l'invité se place devant l'hôte, l'hôte tire
            let hp = games[0].0.f[P].pos;
            let fw = games[0].0.f[P].forward();
            if !games[1].0.f[P].dead {
                games[1].0.f[P].pos = hp + fw * 6.0;
            }
            let target = games[0].0.f[1].pos;
            aim(&mut games[0].0, target);
            let mut inp = Input { mouse_down: true, ..default() };
            games[0].0.update(dt, &mut inp);
            let mut idle = Input::default();
            games[1].0.update(dt, &mut idle);
            route(&mut games, 0);
            route(&mut games, 1);
        }
        let (h, g) = (&games[0].0, &games[1].0);
        assert!(h.m.over && g.m.over, "la partie doit finir des deux côtés ({t:.1}s)");
        assert_eq!(h.f[P].kills, 3);
        assert_eq!(g.f[1].kills, 3, "l'invité voit les éliminations de l'hôte");
        assert_eq!(g.f[P].deaths, 3);
        assert!(h.i_won() && !g.i_won());
        assert!(h.f[P].dealt > 200.0);
    }

    #[test]
    fn manches_en_ligne() {
        // duel en manches : l'hôte décide de la fin de manche, l'invité suit
        let pl = vec![lp(0, "ninja"), lp(1, "pyro")];
        let mut games = vec![(new_game("duel", &pl, 0, NetSide::Host), 0u8), (new_game("duel", &pl, 1, NetSide::Guest), 1u8)];
        for (g, _) in games.iter_mut() {
            g.m.win = 2;
        }
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        let mut rounds_seen = 0;
        let mut last_round = 1;
        while t < 120.0 && !(games[0].0.m.over && games[1].0.m.over) {
            t += dt;
            // l'invité tire sur l'hôte cette fois
            let gp = games[1].0.f[P].pos;
            let fw = games[1].0.f[P].forward();
            if !games[0].0.f[P].dead {
                games[0].0.f[P].pos = gp + fw * 6.0;
            }
            let target = games[1].0.f[1].pos;
            aim(&mut games[1].0, target);
            let mut inp = Input { mouse_down: true, ..default() };
            games[1].0.update(dt, &mut inp);
            let mut idle = Input::default();
            games[0].0.update(dt, &mut idle);
            route(&mut games, 0);
            route(&mut games, 1);
            if games[1].0.m.round != last_round {
                last_round = games[1].0.m.round;
                rounds_seen += 1;
            }
        }
        let (h, g) = (&games[0].0, &games[1].0);
        assert!(h.m.over && g.m.over, "fin des deux côtés ({t:.1}s)");
        assert!(rounds_seen >= 1, "l'invité doit passer à la manche suivante");
        assert!(g.i_won() && !h.i_won());
        assert_eq!(g.m.round_wins[P], 2);
        assert_eq!(h.m.round_wins[1], 2);
    }
}
