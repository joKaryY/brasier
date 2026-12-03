//! Parties en ligne avec un code.
//!
//! L'hôte reçoit un code de 4 lettres. Les autres joueurs le tapent :
//! - en réseau local, le jeu trouve l'hôte par diffusion UDP ;
//! - par internet, les deux PC s'échangent leurs adresses grâce au serveur de
//!   rendez-vous public de PeerJS (le même que la version web), puis se
//!   parlent directement en UDP (perçage de NAT avec STUN).
//! Tout passe ensuite par l'hôte (topologie en étoile, 4 joueurs au plus).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const LAN_PORT: u16 = 47777;
pub const MAX_PLAYERS: usize = 4;
const PROTO: u32 = 1;
const SIGNAL_URL: &str = "wss://0.peerjs.com/peerjs";
const ID_PREFIX: &str = "brasier-pc-";
const STUN: &[&str] = &["stun.l.google.com:19302", "stun1.l.google.com:19302"];

/// Un joueur du salon.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LP {
    pub slot: u8,
    pub name: String,
    pub ch: String,
    pub abil: String,
    pub ult: String,
    #[serde(default)]
    pub skin: String,
    #[serde(default)]
    pub trail: String,
}

/// État d'un joueur envoyé en continu.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct PState {
    pub p: [f32; 3],
    pub v: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub hp: f32,
    pub mhp: f32,
    pub w: String,
    pub sp: Option<String>,
    /// 1 bouclier, 2 invisible, 4 blizzard, 8 lunette, 16 au sol, 32 coup, 64 sort, 128 ruée
    pub fl: u16,
    pub ult: f32,
}

/// État de partie décidé par l'hôte.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct MState {
    pub round: u32,
    pub ro: bool,
    pub rw: Vec<u32>,
    pub zr: f32,
    pub caps: [u32; 2],
    /// (état 0 base / 1 porté / 2 au sol, porteur, position)
    pub flags: Vec<(u8, Option<u8>, [f32; 3])>,
    pub hill: (u32, f32, Option<u8>, bool),
    pub kp: Vec<f32>,
    pub kills: Vec<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "ty")]
pub enum Msg {
    Me { p: LP },
    Lobby { players: Vec<LP>, mode: String, map: String },
    Start { mode: String, map: String, players: Vec<LP> },
    Back,
    St { s: PState },
    Shot { w: String, a: [f32; 3], b: Vec<[f32; 3]> },
    Proj { k: String, o: [f32; 3], d: [f32; 3] },
    Hurt { t: u8, amt: f32, kind: String, w: Option<String>, from: Option<[f32; 3]> },
    Kick { t: u8, dx: f32, dz: f32, up: f32, add: bool },
    Died { by: Option<u8>, how: String },
    Resp { p: [f32; 3] },
    Pick { k: u8, i: u16 },
    Brk { i: u16 },
    Ult,
    Zap { k: u8, a: [f32; 3], b: [f32; 3] },
    Ms { s: MState },
    RoundEnd { w: Option<u8> },
    RoundStart { n: u32 },
    End { kind: u8, v: i32 },
    FlagEv { fi: u8, kind: String, who: Option<u8> },
    Left { slot: u8 },
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "k")]
enum Pkt {
    Punch { code: String },
    PunchOk { code: String },
    Hello { code: String, name: String, ver: String, proto: u32 },
    Welcome { slot: u8 },
    Reject { why: String },
    Rel { s: u32, from: u8, to: Option<u8>, m: Msg },
    Ack { s: u32 },
    Un { from: u8, to: Option<u8>, m: Msg },
    Ping,
    Bye,
}

#[derive(Debug)]
pub enum NetEv {
    /// L'hôte est prêt : code de la partie (et si internet est joignable).
    Ready { code: String, online: bool },
    /// Le client a rejoint : sa place.
    Joined { slot: u8 },
    PeerIn { slot: u8, name: String },
    PeerOut { slot: u8 },
    Msg { from: u8, m: Msg },
    Error(String),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Host,
    Guest,
}

#[derive(Default)]
struct Rel {
    next: u32,
    pending: BTreeMap<u32, (Vec<u8>, Instant)>,
    seen: HashSet<u32>,
}

struct Peer {
    slot: u8,
    last_rx: Instant,
    rel: Rel,
}

struct Core {
    sock: UdpSocket,
    role: Role,
    code: String,
    name: String,
    my_slot: u8,
    host_addr: Option<SocketAddr>,
    peers: HashMap<SocketAddr, Peer>,
    punch: Vec<(SocketAddr, Instant)>,
    srflx: Option<SocketAddr>,
    last_punch: Instant,
    ev: Sender<NetEv>,
    closed: bool,
    joined: bool,
    t0: Instant,
    last_tick: Instant,
    last_ping: Instant,
    last_hello: Instant,
    last_lan: Instant,
    open: bool,
}

/// Lien vers le fil réseau, gardé par le jeu.
pub struct NetLink {
    core: Arc<Mutex<Core>>,
    pub rx: Mutex<Receiver<NetEv>>,
    pub role: Role,
}

impl NetLink {
    /// Envoie un message à tous (`to = None`) ou à une place précise.
    pub fn send(&self, to: Option<u8>, rel: bool, m: &Msg) {
        if let Ok(mut c) = self.core.lock() {
            c.send_msg(to, rel, m);
        }
    }
    pub fn my_slot(&self) -> u8 {
        self.core.lock().map(|c| c.my_slot).unwrap_or(0)
    }
    /// Le salon accepte-t-il encore des joueurs ?
    pub fn set_open(&self, open: bool) {
        if let Ok(mut c) = self.core.lock() {
            c.open = open;
        }
    }
    pub fn close(&self) {
        if let Ok(mut c) = self.core.lock() {
            let addrs: Vec<SocketAddr> = c.peers.keys().copied().collect();
            for a in addrs {
                c.raw(a, &Pkt::Bye);
            }
            c.closed = true;
        }
    }
}

impl Drop for NetLink {
    fn drop(&mut self) {
        self.close();
    }
}

fn enc(p: &Pkt) -> Vec<u8> {
    let mut v = b"BZ".to_vec();
    v.extend(serde_json::to_vec(p).unwrap_or_default());
    v
}

impl Core {
    fn raw(&self, a: SocketAddr, p: &Pkt) {
        let _ = self.sock.send_to(&enc(p), a);
    }

    fn send_to_peer(&mut self, a: SocketAddr, from: u8, to: Option<u8>, rel: bool, m: &Msg) {
        if rel {
            let Some(peer) = self.peers.get_mut(&a) else { return };
            let s = peer.rel.next;
            peer.rel.next += 1;
            let bytes = enc(&Pkt::Rel { s, from, to, m: m.clone() });
            let _ = self.sock.send_to(&bytes, a);
            peer.rel.pending.insert(s, (bytes, Instant::now()));
        } else {
            self.raw(a, &Pkt::Un { from, to, m: m.clone() });
        }
    }

    fn send_msg(&mut self, to: Option<u8>, rel: bool, m: &Msg) {
        let from = self.my_slot;
        match self.role {
            Role::Guest => {
                if let Some(h) = self.host_addr.filter(|_| self.joined) {
                    self.send_to_peer(h, from, to, rel, m);
                }
            }
            Role::Host => {
                let dests: Vec<SocketAddr> = self.peers.iter().filter(|(_, p)| to.is_none() || to == Some(p.slot)).map(|(a, _)| *a).collect();
                for a in dests {
                    self.send_to_peer(a, from, to, rel, m);
                }
            }
        }
    }

    fn emit(&self, e: NetEv) {
        let _ = self.ev.send(e);
    }

    fn on_packet(&mut self, a: SocketAddr, data: &[u8]) {
        // réponse STUN
        if data.len() >= 20 && data[0] == 1 && data[1] == 1 && data[4..8] == [0x21, 0x12, 0xa4, 0x42] {
            if let Some(sa) = parse_stun(data) {
                self.srflx = Some(sa);
            }
            return;
        }
        if data.len() > 3 && &data[..3] == b"BZ?" {
            return;
        }
        if data.len() < 3 || &data[..2] != b"BZ" {
            return;
        }
        let Ok(p) = serde_json::from_slice::<Pkt>(&data[2..]) else { return };
        if let Some(peer) = self.peers.get_mut(&a) {
            peer.last_rx = Instant::now();
        }
        match p {
            Pkt::Punch { code } => {
                if code == self.code {
                    self.raw(a, &Pkt::PunchOk { code });
                    if self.role == Role::Guest && self.host_addr.is_none() {
                        self.found_host(a);
                    }
                }
            }
            Pkt::PunchOk { code } => {
                if code == self.code && self.role == Role::Guest && self.host_addr.is_none() {
                    self.found_host(a);
                }
            }
            Pkt::Hello { code, name, ver, proto } => {
                if self.role != Role::Host || code != self.code {
                    return;
                }
                if let Some(p) = self.peers.get(&a) {
                    let slot = p.slot;
                    self.raw(a, &Pkt::Welcome { slot });
                    return;
                }
                if proto != PROTO || ver != crate::update::VERSION {
                    self.raw(a, &Pkt::Reject { why: format!("Versions différentes (hôte {}, toi {}). Relancez le jeu pour le mettre à jour.", crate::update::VERSION, ver) });
                    return;
                }
                if !self.open {
                    self.raw(a, &Pkt::Reject { why: "La partie a déjà commencé. Attends la fin de la manche en cours.".into() });
                    return;
                }
                let used: HashSet<u8> = self.peers.values().map(|p| p.slot).collect();
                let Some(slot) = (1..MAX_PLAYERS as u8).find(|s| !used.contains(s)) else {
                    self.raw(a, &Pkt::Reject { why: "La partie est complète (4 joueurs).".into() });
                    return;
                };
                self.peers.insert(a, Peer { slot, last_rx: Instant::now(), rel: Rel::default() });
                self.raw(a, &Pkt::Welcome { slot });
                let name: String = name.chars().filter(|c| !c.is_control()).take(16).collect();
                self.emit(NetEv::PeerIn { slot, name });
            }
            Pkt::Welcome { slot } => {
                if self.role == Role::Guest && !self.joined && Some(a) == self.host_addr {
                    self.joined = true;
                    self.my_slot = slot;
                    self.peers.insert(a, Peer { slot: 0, last_rx: Instant::now(), rel: Rel::default() });
                    self.emit(NetEv::Joined { slot });
                }
            }
            Pkt::Reject { why } => {
                if self.role == Role::Guest && !self.joined {
                    self.emit(NetEv::Error(why));
                    self.closed = true;
                }
            }
            Pkt::Rel { s, from, to, m } => {
                if !self.peers.contains_key(&a) {
                    return;
                }
                self.raw(a, &Pkt::Ack { s });
                let peer = self.peers.get_mut(&a).unwrap();
                if !peer.rel.seen.insert(s) {
                    return;
                }
                if peer.rel.seen.len() > 4000 {
                    let lim = s.saturating_sub(2000);
                    peer.rel.seen.retain(|&x| x >= lim);
                }
                self.deliver(a, from, to, m, true);
            }
            Pkt::Ack { s } => {
                if let Some(peer) = self.peers.get_mut(&a) {
                    peer.rel.pending.remove(&s);
                }
            }
            Pkt::Un { from, to, m } => {
                if self.peers.contains_key(&a) {
                    self.deliver(a, from, to, m, false);
                }
            }
            Pkt::Ping => {}
            Pkt::Bye => self.drop_peer(a, true),
        }
    }

    fn found_host(&mut self, a: SocketAddr) {
        self.host_addr = Some(a);
        let hello = Pkt::Hello { code: self.code.clone(), name: self.name.clone(), ver: crate::update::VERSION.into(), proto: PROTO };
        self.raw(a, &hello);
        self.last_hello = Instant::now();
    }

    fn deliver(&mut self, a: SocketAddr, from: u8, to: Option<u8>, m: Msg, rel: bool) {
        match self.role {
            Role::Guest => self.emit(NetEv::Msg { from, m }),
            Role::Host => {
                let Some(src) = self.peers.get(&a).map(|p| p.slot) else { return };
                if to.is_none() || to == Some(0) {
                    self.emit(NetEv::Msg { from: src, m: m.clone() });
                }
                if to != Some(0) {
                    let dests: Vec<SocketAddr> = self.peers.iter().filter(|(pa, p)| **pa != a && (to.is_none() || to == Some(p.slot))).map(|(pa, _)| *pa).collect();
                    for d in dests {
                        self.send_to_peer(d, src, to, rel, &m);
                    }
                }
            }
        }
    }

    fn drop_peer(&mut self, a: SocketAddr, bye: bool) {
        let Some(p) = self.peers.remove(&a) else { return };
        match self.role {
            Role::Host => self.emit(NetEv::PeerOut { slot: p.slot }),
            Role::Guest => {
                self.emit(NetEv::Error(if bye { "L’hôte a fermé la partie.".into() } else { "Connexion perdue avec l’hôte.".into() }));
                self.closed = true;
            }
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        // renvoi des messages importants non confirmés
        let mut resend = vec![];
        for (a, p) in self.peers.iter_mut() {
            for (b, t) in p.rel.pending.values_mut() {
                if now.duration_since(*t) > Duration::from_millis(140) {
                    *t = now;
                    resend.push((*a, b.clone()));
                }
            }
        }
        for (a, b) in resend {
            let _ = self.sock.send_to(&b, a);
        }
        if now.duration_since(self.last_ping) > Duration::from_millis(400) {
            self.last_ping = now;
            let addrs: Vec<SocketAddr> = self.peers.keys().copied().collect();
            for a in addrs {
                self.raw(a, &Pkt::Ping);
            }
        }
        let dead: Vec<SocketAddr> = self.peers.iter().filter(|(_, p)| now.duration_since(p.last_rx) > Duration::from_secs(8)).map(|(a, _)| *a).collect();
        for a in dead {
            self.drop_peer(a, false);
        }
        // perçage : on frappe à toutes les adresses connues de l'autre
        self.punch.retain(|(_, d)| *d > now);
        let connected = self.role == Role::Guest && self.joined;
        if !connected && now.duration_since(self.last_punch) > Duration::from_millis(150) {
            self.last_punch = now;
            let targets: Vec<SocketAddr> = self.punch.iter().map(|(a, _)| *a).filter(|a| !self.peers.contains_key(a)).collect();
            for a in targets {
                self.raw(a, &Pkt::Punch { code: self.code.clone() });
            }
        }
        if self.role == Role::Guest && !self.joined {
            if let Some(h) = self.host_addr {
                if now.duration_since(self.last_hello) > Duration::from_millis(300) {
                    self.found_host(h);
                }
            } else if now.duration_since(self.last_lan) > Duration::from_millis(300) && std::env::var("BRASIER_NO_LAN").is_err() {
                self.last_lan = now;
                let mut q = b"BZ?".to_vec();
                q.extend(self.code.as_bytes());
                let _ = self.sock.send_to(&q, ("255.255.255.255", LAN_PORT));
                let _ = self.sock.send_to(&q, ("127.0.0.1", LAN_PORT));
                for b in lan_broadcasts() {
                    let _ = self.sock.send_to(&q, (b, LAN_PORT));
                }
            }
            if now.duration_since(self.t0) > Duration::from_secs(14) {
                self.emit(NetEv::Error("Partie introuvable. Vérifie le code et que l’hôte attend dans le salon.".into()));
                self.closed = true;
            }
        }
    }

    fn add_punch(&mut self, addrs: &[SocketAddr]) {
        let d = Instant::now() + Duration::from_secs(12);
        for a in addrs {
            if !self.punch.iter().any(|(b, _)| b == a) {
                self.punch.push((*a, d));
            }
        }
    }
}

/// Adresses de diffusion des sous-réseaux /24 de ce PC.
fn lan_broadcasts() -> Vec<std::net::Ipv4Addr> {
    let mut v = vec![];
    if let Some(std::net::IpAddr::V4(ip)) = local_ip() {
        let o = ip.octets();
        v.push(std::net::Ipv4Addr::new(o[0], o[1], o[2], 255));
    }
    v
}

fn local_ip() -> Option<std::net::IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    Some(s.local_addr().ok()?.ip())
}

fn parse_stun(d: &[u8]) -> Option<SocketAddr> {
    let mut i = 20;
    while i + 4 <= d.len() {
        let ty = u16::from_be_bytes([d[i], d[i + 1]]);
        let len = u16::from_be_bytes([d[i + 2], d[i + 3]]) as usize;
        let v = d.get(i + 4..i + 4 + len)?;
        if (ty == 0x0020 || ty == 0x0001) && len >= 8 && v[1] == 1 {
            let mut port = u16::from_be_bytes([v[2], v[3]]);
            let mut ip = [v[4], v[5], v[6], v[7]];
            if ty == 0x0020 {
                port ^= 0x2112;
                for (k, b) in ip.iter_mut().enumerate() {
                    *b ^= [0x21, 0x12, 0xa4, 0x42][k];
                }
            }
            return Some(SocketAddr::from((ip, port)));
        }
        i += 4 + len.div_ceil(4) * 4;
    }
    None
}

fn new_code() -> String {
    if let Ok(c) = std::env::var("BRASIER_CODE") {
        return clean_code(&c);
    }
    // sans lettres ambiguës (O/0, I/1)
    const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    (0..4).map(|_| A[fastrand::usize(0..A.len())] as char).collect()
}

pub fn clean_code(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).take(4).collect()
}

fn start(role: Role, code: String, name: String) -> std::io::Result<NetLink> {
    let sock = UdpSocket::bind("0.0.0.0:0")?;
    sock.set_broadcast(true)?;
    sock.set_read_timeout(Some(Duration::from_millis(15)))?;
    let (tx, rx) = channel();
    let now = Instant::now();
    let core = Arc::new(Mutex::new(Core {
        sock: sock.try_clone()?,
        role,
        code,
        name,
        my_slot: 0,
        host_addr: None,
        peers: HashMap::new(),
        punch: vec![],
        srflx: None,
        last_punch: now,
        ev: tx,
        closed: false,
        joined: false,
        t0: now,
        last_tick: now,
        last_ping: now,
        last_hello: now,
        last_lan: now - Duration::from_secs(1),
        open: true,
    }));
    // fil de réception
    {
        let core = core.clone();
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            loop {
                let r = sock.recv_from(&mut buf);
                let Ok(mut c) = core.lock() else { return };
                if c.closed {
                    return;
                }
                if let Ok((n, a)) = r {
                    c.on_packet(a, &buf[..n]);
                }
                if c.last_tick.elapsed() > Duration::from_millis(10) {
                    c.last_tick = Instant::now();
                    c.tick();
                }
            }
        });
    }
    // STUN : notre adresse vue d'internet
    {
        let c = core.lock().unwrap();
        for s in STUN {
            if let Some(a) = s.to_socket_addrs().ok().and_then(|mut it| it.find(|a| a.is_ipv4())) {
                let mut req = vec![0u8, 1, 0, 0, 0x21, 0x12, 0xa4, 0x42];
                req.extend((0..12).map(|_| fastrand::u8(..)));
                let _ = c.sock.send_to(&req, a);
            }
        }
    }
    Ok(NetLink { core, rx: Mutex::new(rx), role })
}

/// Nos adresses à donner à l'autre joueur (réseau local + internet).
fn my_cands(core: &Arc<Mutex<Core>>) -> Vec<String> {
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(1500) {
        if core.lock().map(|c| c.srflx.is_some()).unwrap_or(true) {
            break;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    let c = core.lock().unwrap();
    let port = c.sock.local_addr().map(|a| a.port()).unwrap_or(0);
    let mut v = vec![];
    if let Some(ip) = local_ip() {
        v.push(format!("{ip}:{port}"));
    }
    if let Some(s) = c.srflx {
        v.push(s.to_string());
    }
    v
}

// ------------------------------------------------------------ rendez-vous

type Ws = tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>;

fn signal_connect(id: &str) -> Option<Ws> {
    let base = std::env::var("BRASIER_SIGNAL").unwrap_or_else(|_| SIGNAL_URL.into());
    let token: String = (0..10).map(|_| fastrand::alphanumeric()).collect();
    let url = format!("{base}?key=peerjs&id={id}&token={token}&version=1.5.4");
    let (mut ws, _) = tungstenite::connect(url).ok()?;
    let tcp = match ws.get_mut() {
        tungstenite::stream::MaybeTlsStream::Plain(s) => s,
        tungstenite::stream::MaybeTlsStream::Rustls(s) => s.get_mut(),
        _ => return None,
    };
    let _ = tcp.set_read_timeout(Some(Duration::from_millis(500)));
    Some(ws)
}

fn ws_read(ws: &mut Ws) -> Option<Result<serde_json::Value, ()>> {
    match ws.read() {
        Ok(tungstenite::Message::Text(t)) => Some(Ok(serde_json::from_str(&t).unwrap_or_default())),
        Ok(_) => None,
        Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => None,
        Err(_) => Some(Err(())),
    }
}

fn ws_send(ws: &mut Ws, v: serde_json::Value) {
    let _ = ws.send(tungstenite::Message::Text(v.to_string()));
}

fn parse_cands(v: &serde_json::Value) -> Vec<SocketAddr> {
    v["payload"]["brz"].as_array().map(|a| a.iter().filter_map(|s| s.as_str()?.parse().ok()).collect()).unwrap_or_default()
}

/// Crée une partie. Le code arrive dans `NetEv::Ready`.
pub fn host(name: String) -> std::io::Result<NetLink> {
    let link = start(Role::Host, new_code(), name)?;
    // écoute de la diffusion locale
    {
        let core = link.core.clone();
        let lan = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None)?;
        lan.set_reuse_address(true)?;
        #[cfg(unix)]
        lan.set_reuse_port(true)?;
        let _ = lan.bind(&SocketAddr::from(([0, 0, 0, 0], LAN_PORT)).into());
        let lan: UdpSocket = lan.into();
        lan.set_read_timeout(Some(Duration::from_millis(500)))?;
        std::thread::spawn(move || {
            let mut buf = [0u8; 64];
            loop {
                let r = lan.recv_from(&mut buf);
                let Ok(c) = core.lock() else { return };
                if c.closed {
                    return;
                }
                if let Ok((n, a)) = r {
                    if n > 3 && &buf[..3] == b"BZ?" && buf[3..n] == *c.code.as_bytes() && c.open {
                        c.raw(a, &Pkt::PunchOk { code: c.code.clone() });
                    }
                }
            }
        });
    }
    // rendez-vous internet
    {
        let core = link.core.clone();
        std::thread::spawn(move || {
            let cands = my_cands(&core);
            let mut tries = 0;
            let mut ws = loop {
                let code = core.lock().unwrap().code.clone();
                let Some(mut ws) = signal_connect(&format!("{ID_PREFIX}{}", code.to_lowercase())) else {
                    core.lock().unwrap().emit(NetEv::Ready { code, online: false });
                    return;
                };
                let t = Instant::now();
                let mut ok = None;
                while t.elapsed() < Duration::from_secs(6) && ok.is_none() {
                    match ws_read(&mut ws) {
                        Some(Ok(v)) => match v["type"].as_str() {
                            Some("OPEN") => ok = Some(true),
                            Some("ID-TAKEN") | Some("ERROR") => ok = Some(false),
                            _ => {}
                        },
                        Some(Err(())) => ok = Some(false),
                        None => {}
                    }
                }
                match ok {
                    Some(true) => {
                        core.lock().unwrap().emit(NetEv::Ready { code, online: true });
                        break ws;
                    }
                    _ if tries < 4 => {
                        tries += 1;
                        core.lock().unwrap().code = new_code();
                    }
                    _ => {
                        core.lock().unwrap().emit(NetEv::Ready { code, online: false });
                        return;
                    }
                }
            };
            let mut hb = Instant::now();
            loop {
                if core.lock().map(|c| c.closed).unwrap_or(true) {
                    let _ = ws.close(None);
                    return;
                }
                if hb.elapsed() > Duration::from_secs(15) {
                    hb = Instant::now();
                    ws_send(&mut ws, serde_json::json!({"type": "HEARTBEAT"}));
                }
                match ws_read(&mut ws) {
                    Some(Ok(v)) => {
                        if v["type"] == "OFFER" {
                            let open = core.lock().map(|c| c.open).unwrap_or(false);
                            if !open {
                                continue;
                            }
                            let theirs = parse_cands(&v);
                            core.lock().unwrap().add_punch(&theirs);
                            let src = v["src"].as_str().unwrap_or("").to_string();
                            ws_send(&mut ws, serde_json::json!({"type": "ANSWER", "dst": src, "payload": {"brz": cands}}));
                        }
                    }
                    Some(Err(())) => {
                        // coupure : on retente plus tard
                        std::thread::sleep(Duration::from_secs(2));
                        let code = core.lock().unwrap().code.clone();
                        match signal_connect(&format!("{ID_PREFIX}{}", code.to_lowercase())) {
                            Some(w) => ws = w,
                            None => std::thread::sleep(Duration::from_secs(5)),
                        }
                    }
                    None => {}
                }
            }
        });
    }
    Ok(link)
}

/// Rejoint la partie d'un code.
pub fn join(code: &str, name: String) -> std::io::Result<NetLink> {
    let code = clean_code(code);
    let link = start(Role::Guest, code.clone(), name)?;
    let core = link.core.clone();
    std::thread::spawn(move || {
        let cands = my_cands(&core);
        let me: String = (0..12).map(|_| fastrand::alphanumeric().to_ascii_lowercase()).collect();
        let Some(mut ws) = signal_connect(&format!("brasier-j-{me}")) else { return };
        let dst = format!("{ID_PREFIX}{}", code.to_lowercase());
        let mut last = Instant::now() - Duration::from_secs(10);
        let mut opened = false;
        loop {
            let (closed, joined) = core.lock().map(|c| (c.closed, c.joined)).unwrap_or((true, true));
            if closed || joined {
                let _ = ws.close(None);
                return;
            }
            if opened && last.elapsed() > Duration::from_secs(3) {
                last = Instant::now();
                ws_send(&mut ws, serde_json::json!({"type": "OFFER", "dst": dst, "payload": {"brz": cands}}));
            }
            match ws_read(&mut ws) {
                Some(Ok(v)) => match v["type"].as_str() {
                    Some("OPEN") => opened = true,
                    Some("ANSWER") => {
                        let theirs = parse_cands(&v);
                        core.lock().unwrap().add_punch(&theirs);
                    }
                    _ => {}
                },
                Some(Err(())) => return,
                None => {}
            }
        }
    });
    Ok(link)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait<F: FnMut(&NetEv) -> bool>(l: &NetLink, mut f: F) -> bool {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(10) {
            if let Ok(e) = l.rx.lock().unwrap().recv_timeout(Duration::from_millis(50)) {
                if f(&e) {
                    return true;
                }
            }
        }
        false
    }

    /// Faux serveur PeerJS : relaie les messages entre identifiants.
    fn fake_signal() -> u16 {
        use std::net::TcpListener;
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let clients: Arc<Mutex<HashMap<String, Sender<String>>>> = Arc::default();
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let clients = clients.clone();
                std::thread::spawn(move || {
                    let mut id = String::new();
                    let cb = |req: &tungstenite::handshake::server::Request, resp| {
                        let q = req.uri().query().unwrap_or("");
                        id = q.split('&').find_map(|kv| kv.strip_prefix("id=")).unwrap_or("").to_string();
                        Ok(resp)
                    };
                    let mut ws = tungstenite::accept_hdr(s.try_clone().unwrap(), cb).unwrap();
                    s.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
                    let (tx, rx) = channel::<String>();
                    clients.lock().unwrap().insert(id.clone(), tx);
                    ws.send(tungstenite::Message::Text(r#"{"type":"OPEN"}"#.into())).unwrap();
                    loop {
                        while let Ok(m) = rx.try_recv() {
                            if ws.send(tungstenite::Message::Text(m)).is_err() {
                                return;
                            }
                        }
                        match ws.read() {
                            Ok(tungstenite::Message::Text(t)) => {
                                let mut v: serde_json::Value = serde_json::from_str(&t).unwrap();
                                let dst = v["dst"].as_str().unwrap_or("").to_string();
                                v["src"] = id.clone().into();
                                if let Some(c) = clients.lock().unwrap().get(&dst) {
                                    let _ = c.send(v.to_string());
                                }
                            }
                            Ok(_) => {}
                            Err(tungstenite::Error::Io(_)) => {}
                            Err(_) => return,
                        }
                    }
                });
            }
        });
        port
    }

    #[test]
    fn code_signal() {
        let port = fake_signal();
        std::env::set_var("BRASIER_SIGNAL", format!("ws://127.0.0.1:{port}/peerjs"));
        std::env::set_var("BRASIER_NO_LAN", "1");
        let h = host("Hôte".into()).unwrap();
        let mut code = String::new();
        let mut online = false;
        assert!(wait(&h, |e| if let NetEv::Ready { code: c, online: o } = e { code = c.clone(); online = *o; true } else { false }));
        assert!(online, "le serveur de rendez-vous doit répondre");
        let g = join(&code, "Invité".into()).unwrap();
        assert!(wait(&g, |e| matches!(e, NetEv::Joined { slot: 1 })));
        g.send(None, true, &Msg::Ult);
        assert!(wait(&h, |e| matches!(e, NetEv::Msg { from: 1, m: Msg::Ult })));
        std::env::remove_var("BRASIER_NO_LAN");
    }

    #[test]
    fn code_lan() {
        std::env::set_var("BRASIER_SIGNAL", "ws://127.0.0.1:1/peerjs");
        let h = host("Hôte".into()).unwrap();
        let mut code = String::new();
        assert!(wait(&h, |e| if let NetEv::Ready { code: c, .. } = e { code = c.clone(); true } else { false }));
        let g = join(&code.to_lowercase(), "Invité".into()).unwrap();
        assert!(wait(&g, |e| matches!(e, NetEv::Joined { slot: 1 })));
        assert!(wait(&h, |e| matches!(e, NetEv::PeerIn { slot: 1, .. })));
        let g2 = join(&code, "Trois".into()).unwrap();
        assert!(wait(&g2, |e| matches!(e, NetEv::Joined { slot: 2 })));
        // message fiable relayé par l'hôte vers l'autre invité
        g.send(None, true, &Msg::Died { by: Some(2), how: "pistol".into() });
        assert!(wait(&g2, |e| matches!(e, NetEv::Msg { from: 1, m: Msg::Died { .. } })));
        assert!(wait(&h, |e| matches!(e, NetEv::Msg { from: 1, m: Msg::Died { .. } })));
        // message ciblé
        h.send(Some(2), true, &Msg::Hurt { t: 2, amt: 10.0, kind: "body".into(), w: None, from: None });
        assert!(wait(&g2, |e| matches!(e, NetEv::Msg { from: 0, m: Msg::Hurt { .. } })));
        // mauvais code
        drop(g2);
        assert!(wait(&h, |e| matches!(e, NetEv::PeerOut { slot: 2 })));
    }
}
