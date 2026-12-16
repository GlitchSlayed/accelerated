use super::wire::{Header, Ledger, Sample, pack_snapshot, unpack_intent};
use super::{Invite, MAX_DGRAM, RoomKey, SNAP_INTERVAL, TIMEOUT};
use crate::format::Teams;
use crate::sim::{ATHLETES, DT, Input, Match, Mode};
use std::{
    collections::{BTreeMap, VecDeque},
    io,
    net::{IpAddr, SocketAddr, UdpSocket},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct Peer {
    ledger: Ledger,
    address: SocketAddr,
    nonce: u64,
    seen: u64,
    stamp: u32,
    ack: u32,
    last: Input,
    pending: BTreeMap<u32, Input>,
    idle: u8,
}
impl Peer {
    fn accept(&mut self, samples: Vec<Sample>) {
        for s in samples {
            if s.seq > self.ack && s.seq <= self.ack.saturating_add(512) {
                self.pending.entry(s.seq).or_insert(s.input);
            }
        }
        // Bound late work rather than letting a stalled connection build seconds of input lag.
        while self.pending.len() > 12 {
            self.pending.pop_first();
        }
    }
    fn advance(&mut self) -> Input {
        if let Some((seq, input)) = self.pending.pop_first() {
            self.ack = seq;
            self.idle = 0;
            // Never repeat edge-triggered actions while waiting for the next packet.
            self.last = Input {
                wish: input.wish,
                aim: input.aim,
                slide: input.slide,
                grapple: input.grapple,
                trigger: input.trigger,
                focus: input.focus,
                ..Default::default()
            };
            input
        } else {
            self.idle = self.idle.saturating_add(1);
            if self.idle > 12 {
                Input::default()
            } else {
                self.last
            }
        }
    }
}

/// A room runs exactly one simulation tick per step and never trusts client coordinates.
pub struct Server {
    socket: UdpSocket,
    invite: Invite,
    key: RoomKey,
    clients: [Option<Peer>; ATHLETES],
    retired: VecDeque<(u64, u64)>,
    tick: u64,
    restart: u16,
    pub game: Match,
    pub bytes_sent: u64,
    pub peak_datagram: usize,
    waiting: Arc<AtomicBool>,
}
impl Server {
    pub fn bind(address: SocketAddr, mode: Mode) -> io::Result<Self> {
        Self::with_teams(address, mode, Teams::default())
    }
    pub fn with_teams(address: SocketAddr, mode: Mode, teams: Teams) -> io::Result<Self> {
        if !teams.course().allows(mode) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "This court is not available for this playlist.",
            ));
        }
        if mode == Mode::Practice {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Free Run is a solo playlist",
            ));
        }
        let socket = UdpSocket::bind(address)?;
        socket.set_nonblocking(true)?;
        let invite = Invite::generate(socket.local_addr()?)?;
        Ok(Self {
            socket,
            key: invite.key(),
            invite,
            clients: std::array::from_fn(|_| None),
            retired: VecDeque::new(),
            tick: 0,
            restart: 0,
            game: Match::with_teams(mode, teams),
            bytes_sent: 0,
            peak_datagram: 0,
            waiting: Arc::new(AtomicBool::new(false)),
        })
    }
    pub fn invite(&self) -> Invite {
        self.invite.clone()
    }
    pub fn players(&self) -> usize {
        self.clients.iter().flatten().count()
    }
    fn receive(&mut self) -> io::Result<()> {
        let mut buf = [0u8; MAX_DGRAM + 1];
        for _ in 0..(self.game.count() * 2).max(48) {
            let (n, from) = match self.socket.recv_from(&mut buf) {
                Ok(x) => x,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::Interrupted | io::ErrorKind::ConnectionReset
                    ) =>
                {
                    continue;
                }
                Err(e) => return Err(e),
            };
            let Some(cmd) = unpack_intent(&buf[..n], &self.key) else {
                continue;
            };
            let id = self.clients.iter().position(|p| {
                p.as_ref()
                    .is_some_and(|p| p.address == from && p.nonce == cmd.nonce)
            });
            if cmd.leave {
                if let Some(i) = id {
                    self.disconnect(i);
                }
                continue;
            }
            let index = if let Some(i) = id {
                i
            } else {
                if self.retired.iter().any(|(nonce, _)| *nonce == cmd.nonce)
                    || self
                        .clients
                        .iter()
                        .flatten()
                        .any(|p| p.nonce == cmd.nonce || p.address == from)
                {
                    continue;
                }
                let Some(i) = (0..self.game.count()).find(|&k| self.clients[k].is_none()) else {
                    continue;
                };
                self.clients[i] = Some(Peer {
                    ledger: Ledger::default(),
                    address: from,
                    nonce: cmd.nonce,
                    seen: self.tick,
                    stamp: 0,
                    ack: 0,
                    last: Input::default(),
                    pending: BTreeMap::new(),
                    idle: 0,
                });
                i
            };
            let p = self.clients[index].as_mut().expect("assigned peer");
            p.seen = self.tick;
            if p.stamp <= cmd.stamp {
                self.game.kits[index] = cmd.suit;
                p.stamp = cmd.stamp;
            }
            p.accept(cmd.samples);
        }
        Ok(())
    }
    fn disconnect(&mut self, i: usize) {
        if let Some(p) = self.clients[i].take() {
            self.game.kits[i] = crate::equipment::Suit::preset(i);
            self.retired.push_back((p.nonce, self.tick + TIMEOUT * 6));
            if self.retired.len() > 128 {
                self.retired.pop_front();
            }
        }
    }
    pub fn step(&mut self) -> io::Result<()> {
        self.tick += 1;
        self.receive()?;
        while self
            .retired
            .front()
            .is_some_and(|(_, end)| *end < self.tick)
        {
            self.retired.pop_front();
        }
        for i in 0..self.game.count() {
            if self.clients[i]
                .as_ref()
                .is_some_and(|p| self.tick - p.seen > TIMEOUT)
            {
                self.disconnect(i);
            }
        }
        if self.players() == 0 {
            if self.game.tick != 0 {
                self.game = Match::with_teams(self.game.mode, self.game.teams);
                self.restart = 0;
            }
            return Ok(());
        }
        let slots = std::array::from_fn(|i| self.clients[i].as_mut().map(Peer::advance));
        let waiting = self.waiting.load(Ordering::Acquire);
        if !waiting {
            self.game.tick_inputs(slots);
        }
        if self.game.winner.is_some() {
            self.restart += 1;
            if self.restart >= 6 * 120 {
                self.game = Match::with_teams(self.game.mode, self.game.teams);
                self.restart = 0;
            }
        }
        if self.tick.is_multiple_of(SNAP_INTERVAL) {
            let mask = self
                .clients
                .iter()
                .enumerate()
                .fold(0u128, |m, (i, p)| m | (u128::from(p.is_some()) << i));
            for (i, slot) in self.clients.iter_mut().enumerate() {
                let Some(p) = slot else { continue };
                let packet = pack_snapshot(
                    &self.game,
                    Header {
                        session: p.nonce,
                        tick: self.tick,
                        slot: i,
                        ack: p.ack,
                        echoed: p.stamp,
                        peers: mask,
                        waiting,
                    },
                    &self.key,
                    &mut p.ledger,
                );
                self.peak_datagram = self.peak_datagram.max(packet.len());
                match self.socket.send_to(&packet, p.address) {
                    Ok(bytes) => self.bytes_sent += bytes as u64,
                    Err(e)
                        if matches!(
                            e.kind(),
                            io::ErrorKind::WouldBlock
                                | io::ErrorKind::ConnectionRefused
                                | io::ErrorKind::ConnectionReset
                        ) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(())
    }
    pub fn run(mut self, stop: &AtomicBool) -> io::Result<()> {
        let dt = Duration::from_secs_f32(DT);
        let mut next = Instant::now();
        while !stop.load(Ordering::Relaxed) {
            self.step()?;
            next += dt;
            let now = Instant::now();
            if next > now {
                thread::sleep(next - now);
            } else if now.duration_since(next) > dt * 12 {
                next = now;
            }
        }
        Ok(())
    }
}
/// A listen server uses the identical wire path as a standalone server; no host-only privileges.
pub struct ServerThread {
    pub invite: Invite,
    stop: Arc<AtomicBool>,
    waiting: Arc<AtomicBool>,
    thread: Option<JoinHandle<io::Result<()>>>,
}
impl ServerThread {
    pub fn start(address: SocketAddr, mode: Mode) -> io::Result<Self> {
        Self::create(address, mode, false, Teams::default())
    }
    pub fn lobby(address: SocketAddr, mode: Mode) -> io::Result<Self> {
        Self::lobby_with_teams(address, mode, Teams::default())
    }
    pub fn lobby_with_teams(address: SocketAddr, mode: Mode, teams: Teams) -> io::Result<Self> {
        Self::create(address, mode, true, teams)
    }
    pub fn launch(&self) {
        self.waiting.store(false, Ordering::Release);
    }
    fn create(address: SocketAddr, mode: Mode, lobby: bool, teams: Teams) -> io::Result<Self> {
        let server = Server::with_teams(address, mode, teams)?;
        let invite = server.invite();
        let waiting = server.waiting.clone();
        waiting.store(lobby, Ordering::Release);
        let stop = Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let thread = thread::Builder::new()
            .name("orbitbreak-room".into())
            .spawn(move || server.run(&signal))?;
        Ok(Self {
            invite,
            stop,
            thread: Some(thread),
            waiting,
        })
    }
    pub fn is_running(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}
impl Drop for ServerThread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}
impl Invite {
    pub fn advertised(&self) -> Self {
        let mut out = self.clone();
        // UDP connect selects a local route without transmitting a packet. TEST-NET-1
        // is used only for the OS routing lookup, never as a game endpoint.
        if self.address.ip().is_unspecified() {
            let ip = UdpSocket::bind("0.0.0.0:0")
                .and_then(|s| {
                    s.connect("192.0.2.1:9")?;
                    s.local_addr()
                })
                .map(|a| a.ip())
                .unwrap_or(IpAddr::from([127, 0, 0, 1]));
            out.address.set_ip(ip);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{circuit::PULSE_CONTACT_TICKS, sim::Rig};
    #[test]
    fn repeated_and_reordered_edges_do_not_replay_a_contact() {
        let mut p = Peer {
            ledger: Ledger::default(),
            address: "127.0.0.1:0".parse().unwrap(),
            nonce: 1,
            seen: 0,
            stamp: 0,
            ack: 0,
            last: Input::default(),
            pending: BTreeMap::new(),
            idle: 0,
        };
        let edge = Sample {
            seq: 2,
            input: Input {
                strike: true,
                ..Default::default()
            },
        };
        p.accept(vec![
            edge,
            Sample {
                seq: 1,
                input: Input::default(),
            },
            edge,
        ]);
        let mut g = Match::with_teams(Mode::Break, Teams::new(1).unwrap());
        let mut count = 0;
        for tick in 0..210 {
            if tick == 3 || tick == 140 {
                // Even a packet arriving long after cooldown can't rewind ack.
                p.accept(vec![edge, edge]);
            }
            let mut controls = [Some(Input::default()); ATHLETES];
            controls[0] = Some(p.advance());
            g.tick_inputs(controls);
            if g.impacts.iter().any(|b| b.t == 0.) {
                assert_eq!(tick, 1 + PULSE_CONTACT_TICKS as usize);
                count += 1;
            }
        }
        assert_eq!(count, 1);
        assert_eq!(p.ack, 2);
        assert_eq!(g.runners[0].rig, Rig::Pulse);
    }
}
