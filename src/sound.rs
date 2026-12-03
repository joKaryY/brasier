//! Sons et musique synthétisés, comme dans le jeu web (Web Audio) : mêmes
//! oscillateurs, mêmes filtres, mêmes enveloppes. Rien n'est stocké en fichier :
//! tout est calculé au lancement puis joué par le moteur audio de Bevy.

use bevy::audio::{AudioSource, PlaybackMode, PlaybackSettings, Volume};
use bevy::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, Mutex};

const SR: f32 = 44100.0;

static QUEUE: Mutex<Vec<(&'static str, f32)>> = Mutex::new(Vec::new());

/// Demande un bruitage (appelable depuis n'importe où).
pub fn play(name: &'static str, vol: f32) {
    if let Ok(mut q) = QUEUE.lock() {
        if q.len() < 32 {
            q.push((name, vol));
        }
    }
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Tri,
    Saw,
    Square,
}

#[derive(Clone, Copy)]
enum Filt {
    Low,
    High,
    Band,
}

/// Petit tampon de mixage : on y ajoute des voix, puis on l'encode en WAV.
struct Buf(Vec<f32>);

impl Buf {
    fn new(secs: f32) -> Self {
        Buf(vec![0.0; (secs * SR) as usize + 1])
    }
    /// tn() du jeu web : oscillateur avec glissement de fréquence et chute exponentielle.
    fn tn(&mut self, f0: f32, f1: f32, dur: f32, v: f32, w: Wave, delay: f32) {
        self.osc(f0, f1.max(1.0), dur, v, w, delay, false);
    }
    fn osc(&mut self, f0: f32, f1: f32, dur: f32, v: f32, w: Wave, delay: f32, attack: bool) {
        let start = (delay * SR) as usize;
        let n = ((dur + 0.05) * SR) as usize;
        let mut ph = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR;
            let k = (t / dur).min(1.0);
            let f = f0 * (f1 / f0).powf(k);
            ph = (ph + f / SR) % 1.0;
            let s = match w {
                Wave::Sine => (ph * TAU).sin(),
                Wave::Tri => 1.0 - 4.0 * (ph - 0.5).abs(),
                Wave::Saw => 2.0 * ph - 1.0,
                Wave::Square => {
                    if ph < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
            };
            let g = if attack && t < 0.012 { 0.0001 * (v / 0.0001).powf(t / 0.012) } else { v * (0.001 / v).powf(k) };
            if let Some(o) = self.0.get_mut(start + i) {
                *o += s * g;
            }
        }
    }
    /// nz() du jeu web : bruit blanc filtré (fréquence de coupure qui glisse).
    fn nz(&mut self, dur: f32, v: f32, f0: f32, filt: Filt, q: f32, f1: Option<f32>, delay: f32, rng: &mut fastrand::Rng) {
        let start = (delay * SR) as usize;
        let n = ((dur + 0.05) * SR) as usize;
        let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for i in 0..n {
            let t = i as f32 / SR;
            let k = (t / dur).min(1.0);
            let f = match f1 {
                Some(f1) => f0 * (f1 / f0).powf(k),
                None => f0,
            }
            .clamp(20.0, SR * 0.45);
            let w0 = TAU * f / SR;
            let (sw, cw) = (w0.sin(), w0.cos());
            let (b0, b1, b2, a0, a1, a2) = match filt {
                Filt::Low | Filt::High => {
                    // Web Audio : Q des filtres passe-bas/haut exprimé en dB
                    let alpha = sw / (2.0 * 10f32.powf(q / 20.0));
                    if matches!(filt, Filt::Low) {
                        ((1.0 - cw) / 2.0, 1.0 - cw, (1.0 - cw) / 2.0, 1.0 + alpha, -2.0 * cw, 1.0 - alpha)
                    } else {
                        ((1.0 + cw) / 2.0, -(1.0 + cw), (1.0 + cw) / 2.0, 1.0 + alpha, -2.0 * cw, 1.0 - alpha)
                    }
                }
                Filt::Band => {
                    let alpha = sw / (2.0 * q.max(0.01));
                    (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cw, 1.0 - alpha)
                }
            };
            let x = rng.f32() * 2.0 - 1.0;
            let y = (b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0;
            x2 = x1;
            x1 = x;
            y2 = y1;
            y1 = y;
            let g = v * (0.001 / v).powf(k);
            if let Some(o) = self.0.get_mut(start + i) {
                *o += y * g;
            }
        }
    }
    fn wav(&self, gain: f32) -> Vec<u8> {
        let n = self.0.len();
        let mut out = Vec::with_capacity(44 + n * 2);
        let data_len = (n * 2) as u32;
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&(SR as u32).to_le_bytes());
        out.extend_from_slice(&((SR as u32) * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for s in &self.0 {
            // limiteur doux pour éviter la saturation
            let v = (s * gain).tanh();
            out.extend_from_slice(&((v * 32000.0) as i16).to_le_bytes());
        }
        out
    }
}

fn sfx(name: &str) -> Option<Buf> {
    use Filt::*;
    use Wave::*;
    let mut r = fastrand::Rng::with_seed(name.len() as u64 * 7919);
    let mut b = Buf::new(1.2);
    match name {
        "pistol" => {
            b.nz(0.13, 0.5, 2600.0, Low, 0.7, Some(500.0), 0.0, &mut r);
            b.tn(170.0, 45.0, 0.12, 0.45, Tri, 0.0);
        }
        "shotgun" => {
            b.nz(0.3, 0.8, 1800.0, Low, 0.7, Some(200.0), 0.0, &mut r);
            b.tn(120.0, 35.0, 0.25, 0.6, Tri, 0.0);
        }
        "sniper" => {
            b.nz(0.5, 0.8, 4000.0, Low, 0.6, Some(300.0), 0.0, &mut r);
            b.tn(240.0, 40.0, 0.4, 0.6, Saw, 0.0);
        }
        "launcher" | "grenade" => {
            b.tn(200.0, 80.0, 0.18, 0.4, Square, 0.0);
            b.nz(0.15, 0.3, 900.0, Low, 1.0, None, 0.0, &mut r);
        }
        "smg" => {
            b.nz(0.08, 0.4, 3000.0, Low, 0.7, Some(600.0), 0.0, &mut r);
            b.tn(200.0, 60.0, 0.07, 0.3, Tri, 0.0);
        }
        "crossbow" => {
            b.tn(300.0, 120.0, 0.12, 0.25, Tri, 0.0);
            b.nz(0.15, 0.25, 1800.0, Band, 2.0, Some(400.0), 0.0, &mut r);
        }
        "flamer" => b.nz(0.14, 0.16, 700.0, Low, 1.0, Some(1400.0), 0.0, &mut r),
        "hit" => b.tn(1250.0, 950.0, 0.07, 0.22, Square, 0.0),
        "head" => {
            b.tn(1900.0, 1600.0, 0.08, 0.22, Square, 0.0);
            b.tn(2600.0, 2400.0, 0.07, 0.14, Sine, 0.04);
        }
        "punch" => {
            b.nz(0.12, 0.7, 800.0, Low, 1.0, Some(120.0), 0.0, &mut r);
            b.tn(120.0, 40.0, 0.16, 0.6, Sine, 0.0);
        }
        "whiff" => b.nz(0.14, 0.18, 1600.0, Band, 2.0, Some(500.0), 0.0, &mut r),
        "whoosh" => {
            b.nz(0.45, 0.35, 300.0, Band, 3.0, Some(1800.0), 0.0, &mut r);
            b.tn(110.0, 320.0, 0.35, 0.12, Saw, 0.0);
        }
        "ice" => {
            b.tn(1800.0, 900.0, 0.25, 0.18, Tri, 0.0);
            b.nz(0.2, 0.15, 5000.0, High, 1.0, None, 0.0, &mut r);
        }
        "shur" => b.nz(0.12, 0.25, 5000.0, Band, 4.0, Some(2500.0), 0.0, &mut r),
        "boom" => {
            b.nz(1.0, 0.9, 1400.0, Low, 0.8, Some(50.0), 0.0, &mut r);
            b.tn(95.0, 28.0, 0.7, 0.7, Sine, 0.0);
        }
        "crack" => {
            b.nz(0.25, 0.6, 1200.0, Band, 1.0, Some(300.0), 0.0, &mut r);
            b.tn(160.0, 60.0, 0.2, 0.3, Square, 0.0);
        }
        "dash" => b.nz(0.25, 0.4, 500.0, Band, 1.5, Some(3200.0), 0.0, &mut r),
        "shield" => {
            b.tn(300.0, 900.0, 0.35, 0.2, Sine, 0.0);
            b.tn(450.0, 1350.0, 0.35, 0.1, Tri, 0.0);
        }
        "ult" => {
            b.tn(200.0, 800.0, 0.6, 0.25, Saw, 0.0);
            b.tn(300.0, 1200.0, 0.6, 0.15, Square, 0.05);
            b.nz(0.6, 0.3, 600.0, Band, 2.0, Some(3000.0), 0.0, &mut r);
        }
        "zap" => {
            b.nz(0.25, 0.5, 6000.0, High, 1.0, Some(1500.0), 0.0, &mut r);
            b.tn(1600.0, 300.0, 0.22, 0.25, Saw, 0.0);
            b.tn(2400.0, 500.0, 0.15, 0.12, Square, 0.03);
        }
        "quake" => {
            b.nz(1.1, 0.9, 500.0, Low, 0.9, Some(40.0), 0.0, &mut r);
            b.tn(60.0, 22.0, 0.9, 0.8, Sine, 0.0);
            b.nz(0.4, 0.4, 1600.0, Band, 1.0, Some(300.0), 0.05, &mut r);
        }
        "blink" => {
            b.tn(400.0, 1800.0, 0.18, 0.2, Sine, 0.0);
            b.nz(0.2, 0.2, 3000.0, Band, 3.0, Some(800.0), 0.0, &mut r);
        }
        "bite" => {
            b.nz(0.12, 0.4, 1500.0, Band, 1.5, Some(400.0), 0.0, &mut r);
            b.tn(260.0, 90.0, 0.2, 0.3, Saw, 0.0);
        }
        "pickup" => {
            b.tn(620.0, 620.0, 0.08, 0.18, Square, 0.0);
            b.tn(930.0, 930.0, 0.12, 0.18, Square, 0.08);
        }
        "weapon" => {
            b.tn(400.0, 400.0, 0.06, 0.2, Square, 0.0);
            b.tn(600.0, 600.0, 0.06, 0.2, Square, 0.07);
            b.tn(900.0, 900.0, 0.1, 0.2, Square, 0.14);
        }
        "reload" => {
            b.nz(0.05, 0.3, 3200.0, High, 1.0, None, 0.0, &mut r);
            b.nz(0.06, 0.35, 2400.0, High, 1.0, None, 0.55, &mut r);
        }
        "hurt" => b.tn(230.0, 110.0, 0.18, 0.28, Saw, 0.0),
        "jump" => b.nz(0.1, 0.12, 900.0, Low, 1.0, None, 0.0, &mut r),
        "pad" => b.tn(220.0, 900.0, 0.32, 0.22, Tri, 0.0),
        "go" => {
            b.tn(520.0, 520.0, 0.1, 0.2, Square, 0.0);
            b.tn(780.0, 780.0, 0.25, 0.2, Square, 0.12);
        }
        "kill" => {
            b.tn(500.0, 500.0, 0.1, 0.22, Square, 0.0);
            b.tn(750.0, 750.0, 0.12, 0.22, Square, 0.1);
            b.tn(1000.0, 1000.0, 0.3, 0.22, Square, 0.22);
        }
        "lose" => b.tn(420.0, 180.0, 0.6, 0.25, Saw, 0.0),
        "pump" => {
            b.nz(0.06, 0.35, 2600.0, Band, 2.0, None, 0.0, &mut r);
            b.nz(0.07, 0.4, 1800.0, Band, 2.0, None, 0.16, &mut r);
            b.tn(300.0, 180.0, 0.05, 0.15, Square, 0.16);
        }
        "bolt" => {
            b.nz(0.05, 0.3, 3000.0, Band, 2.0, None, 0.0, &mut r);
            b.nz(0.06, 0.35, 2200.0, Band, 2.0, None, 0.2, &mut r);
        }
        "drum" => {
            b.nz(0.04, 0.35, 2400.0, Band, 3.0, None, 0.09, &mut r);
            b.tn(260.0, 160.0, 0.05, 0.18, Square, 0.09);
        }
        "tink" => {
            b.tn(1800.0, 1400.0, 0.05, 0.12, Tri, 0.0);
            b.nz(0.03, 0.1, 4000.0, High, 1.0, None, 0.0, &mut r);
        }
        _ => return None,
    }
    // on coupe le silence de fin
    let last = b.0.iter().rposition(|s| s.abs() > 1e-4).unwrap_or(0);
    b.0.truncate(last + 64);
    Some(b)
}

pub const NAMES: &[&str] = &[
    "pistol", "shotgun", "sniper", "launcher", "smg", "crossbow", "flamer", "hit", "head", "punch", "whiff", "whoosh", "ice", "shur", "boom", "crack", "dash", "shield", "ult", "pickup", "weapon",
    "reload", "hurt", "jump", "pad", "go", "kill", "lose", "pump", "bolt", "drum", "tink", "zap", "quake", "blink", "bite",
];

/// Boucle de musique (64 pas à 112 BPM), version calme ou intense.
fn music(root: f32, intense: bool) -> Buf {
    let sps = 60.0 / 112.0 / 4.0;
    let mut b = Buf::new(sps * 64.0 + 1.5);
    let mut r = fastrand::Rng::with_seed(42);
    const PROG: [f32; 4] = [0.0, 8.0, 3.0, 10.0];
    const BASS: [i32; 16] = [0, -1, 0, 12, 7, -1, 0, -1, 0, -1, 3, -1, 7, -1, 5, -1];
    for s in 0..64usize {
        let t = s as f32 * sps;
        let st = s % 16;
        let ch = PROG[(s / 16) % 4];
        if st % 4 == 0 {
            b.osc(150.0, 42.0, 0.16, 0.5, Wave::Sine, t, true);
        }
        if intense && (st == 4 || st == 12) {
            b.nz(0.14, 0.2, 1900.0, Filt::Band, 1.0, None, t, &mut r);
        }
        if st % 2 == 1 {
            b.nz(0.035, if intense { 0.08 } else { 0.045 }, 7500.0, Filt::High, 1.0, None, t, &mut r);
        }
        if BASS[st] >= 0 {
            let f = root * 2f32.powf((ch + BASS[st] as f32) / 12.0);
            // basse en dents de scie filtrée (approximation du filtre qui se ferme)
            let mut tmp = Buf::new(sps * 1.7 + 0.1);
            tmp.osc(f, f, sps * 1.7, 0.16, Wave::Saw, 0.0, true);
            let mut y = 0.0f32;
            for (i, v) in tmp.0.iter().enumerate() {
                let k = (i as f32 / SR / (sps * 1.7)).min(1.0);
                let fc = 900.0 * (180.0f32 / 900.0).powf(k);
                let a = 1.0 - (-TAU * fc / SR).exp();
                y += a * (v - y);
                if let Some(o) = b.0.get_mut((t * SR) as usize + i) {
                    *o += y;
                }
            }
        }
        if st == 0 {
            for iv in [0.0, 3.0, 7.0] {
                b.osc(root * 4.0 * 2f32.powf((ch + iv) / 12.0), root * 4.0 * 2f32.powf((ch + iv) / 12.0), sps * 16.0, 0.03, Wave::Tri, t, true);
            }
        }
        if intense && st % 2 == 0 {
            let iv = [0.0, 3.0, 7.0, 12.0][(st / 2) % 4];
            let f = root * 4.0 * 2f32.powf((ch + iv) / 12.0);
            b.osc(f, f, sps * 0.9, 0.016, Wave::Square, t, true);
        }
    }
    // boucle : on replie la queue sur le début
    let loop_n = (sps * 64.0 * SR) as usize;
    let tail: Vec<f32> = b.0[loop_n..].to_vec();
    b.0.truncate(loop_n);
    for (i, v) in tail.iter().enumerate() {
        if let Some(o) = b.0.get_mut(i) {
            *o += v;
        }
    }
    b
}

#[derive(Resource)]
pub struct Sounds {
    sfx: HashMap<&'static str, Handle<AudioSource>>,
    music: HashMap<(String, bool), Handle<AudioSource>>,
    playing: Option<(String, bool)>,
}

#[derive(Component)]
struct Music;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, (drain, music_sys));
    }
}

fn setup(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut sfx_map = HashMap::new();
    for n in NAMES {
        if let Some(b) = sfx(n) {
            sfx_map.insert(*n, sources.add(AudioSource { bytes: Arc::from(b.wav(1.0)) }));
        }
    }
    commands.insert_resource(Sounds { sfx: sfx_map, music: HashMap::new(), playing: None });
}

fn drain(mut commands: Commands, snd: Option<Res<Sounds>>, vol: Res<crate::play::Settings>) {
    let Some(snd) = snd else { return };
    let list: Vec<_> = QUEUE.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
    for (name, v) in list {
        let key = if name == "grenade" { "launcher" } else { name };
        if let Some(h) = snd.sfx.get(key) {
            commands.spawn((AudioPlayer(h.clone()), PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(v * vol.sfx * vol.vol * 0.6), ..default() }));
        }
    }
}

/// Musique : la carte choisit la tonalité ; elle s'intensifie pendant les combats.
fn music_sys(
    mut commands: Commands,
    snd: Option<ResMut<Sounds>>,
    vol: Res<crate::play::Settings>,
    mut sinks: Query<&mut AudioSink, With<Music>>,
    stage: Res<crate::stage::Stage>,
    game: Option<Res<crate::game::Game>>,
    state: Res<State<crate::play::Screen>>,
    playing: Query<Entity, With<Music>>,
    mut sources: ResMut<Assets<AudioSource>>,
) {
    let Some(mut snd) = snd else { return };
    let mv = vol.music * 0.55 * vol.vol * 0.6;
    for mut sk in &mut sinks {
        if (sk.volume().to_linear() - mv).abs() > 1e-3 {
            sk.set_volume(Volume::Linear(mv));
        }
    }
    if stage.id.is_empty() {
        return;
    }
    let intense = *state.get() == crate::play::Screen::Playing && game.is_some_and(|g| !g.m.over);
    let want = (stage.id.clone(), intense);
    if snd.playing.as_ref() == Some(&want) {
        return;
    }
    let root = match stage.id.as_str() {
        "glacier" => 73.42,
        "station" => 61.74,
        "desert" => 65.41,
        "jungle" => 73.42,
        "neon" => 61.74,
        _ => 55.0,
    };
    let h = snd.music.entry(want.clone()).or_insert_with(|| sources.add(AudioSource { bytes: Arc::from(music(root, intense).wav(1.0)) })).clone();
    for e in &playing {
        commands.entity(e).despawn();
    }
    commands.spawn((AudioPlayer(h), PlaybackSettings { mode: PlaybackMode::Loop, volume: Volume::Linear(mv), ..default() }, Music));
    snd.playing = Some(want);
    let _ = PI;
}
