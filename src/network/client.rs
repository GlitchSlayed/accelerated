use super::wire::{Intent, Sample, pack_intent, unpack_snapshot};
use super::{Invite, MAX_DGRAM, REDUNDANCY, RoomKey, SNAP_INTERVAL};
use crate::sim::{ATHLETES, DT, Input, Match, Rig, Runner};
use bevy::prelude::*;
use std::{
    collections::VecDeque,
    io,
    net::UdpSocket,
    time::{Duration, Instant},
};

pub struct Client {
    socket: UdpSocket,
    key: RoomKey,
    nonce: u64,
    start: Instant,
    last: Instant,
    history: VecDeque<Sample>,
    sequence: u32,
    server_tick: u64,
    pub ack: u32,
    pub slot: Option<usize>,
    pub peers: u128,
    pub suit: crate::equipment::Suit,
    pub waiting: bool,
    pub snapshots: u64,
    pub missing: u64,
    pub rtt_ms: f32,
    pub last_correction: f32,
    pub max_correction: f32,
    start_pose: [Vec3; ATHLETES],
    end_pose: [Vec3; ATHLETES],
    start_ball: Vec3,
    end_ball: Vec3,
    alpha: f32,
    offset: Vec3,
}
fn predict(g: &mut Match, slot: usize, i: Input) {
    if g.winner.is_some() || g.countdown > 0. || !g.active(slot) {
        return;
    }
    let has = g.ball.holder == Some(slot);
    if g.mode == crate::sim::Mode::Convoy
        && (i.slot > 0 || i.switch)
        && !g.runners[..g.count()]
            .iter()
            .any(|p| p.ride.driver == Some(slot))
    {
        g.runners[slot].select_frame(slot, g.teams, i, has);
    }
    let player = &mut g.runners[slot];

    player.step(&g.arena, i, g.mode, has);
    let due = player.cue(i, g.mode, has);
    if due && player.rig == Rig::Pulse && player.aim.y < -0.32 {
        player.v.y = player.v.y.max(10.);
    } else if !has && i.strike && player.strike_cd <= 0. && player.rig == Rig::Shear {
        player.swing = 0.28;
        player.strike_cd = 0.49;
        player.v += player.aim * 8.9;
    }
}
impl Client {
    pub fn connect(invite: &Invite) -> io::Result<Self> {
        let socket = UdpSocket::bind(if invite.address.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        })?;
        socket.connect(invite.address)?;
        socket.set_nonblocking(true)?;
        let nonce = getrandom::u64().map_err(|_| io::Error::other("OS entropy unavailable"))?;
        let now = Instant::now();
        let c = Self {
            socket,
            key: invite.key(),
            nonce,
            start: now,
            last: now,
            history: VecDeque::with_capacity(128),
            sequence: 0,
            server_tick: 0,
            ack: 0,
            slot: None,
            peers: 0,
            suit: crate::equipment::Suit::default(),
            waiting: false,
            snapshots: 0,
            missing: 0,
            rtt_ms: 0.,
            last_correction: 0.,
            max_correction: 0.,
            start_pose: [Vec3::ZERO; ATHLETES],
            end_pose: [Vec3::ZERO; ATHLETES],
            start_ball: Vec3::ZERO,
            end_ball: Vec3::ZERO,
            alpha: 1.,
            offset: Vec3::ZERO,
        };
        c.send(false)?;
        Ok(c)
    }
    pub fn timed_out(&self) -> bool {
        self.last.elapsed() > Duration::from_secs(5)
    }
    pub fn visual_offset(&self) -> Vec3 {
        self.offset
    }
    fn stamp(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }
    fn send(&self, leave: bool) -> io::Result<()> {
        let n = self.history.len().saturating_sub(REDUNDANCY);
        let packet = pack_intent(
            &Intent {
                nonce: self.nonce,
                stamp: self.stamp(),
                suit: self.suit,
                leave,
                samples: self.history.iter().skip(n).copied().collect(),
            },
            &self.key,
        );
        match self.socket.send(&packet) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(()),
            Err(e) => Err(e),
        }
    }
    /// Poll before reading the next input. Reordered or old snapshots are never applied twice.
    pub fn poll(&mut self, g: &mut Match) -> io::Result<()> {
        let mut buf = [0u8; MAX_DGRAM + 1];
        for _ in 0..32 {
            let n = match self.socket.recv(&mut buf) {
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            self.receive(g, &buf[..n]);
        }
        Ok(())
    }
    fn receive(&mut self, g: &mut Match, bytes: &[u8]) {
        let Some(frame) = unpack_snapshot(bytes, &self.key) else {
            return;
        };
        if frame.session != self.nonce
            || frame.tick <= self.server_tick
            || frame.ack > self.sequence
        {
            return;
        }
        let i = frame.slot;
        let new = self.slot.is_none() || self.slot != Some(i) || g.tick > frame.game.tick;
        let first_round = frame.game.countdown == 0. && g.countdown > 0.;
        if self.server_tick > 0 {
            self.missing += ((frame.tick - self.server_tick) / SNAP_INTERVAL).saturating_sub(1);
        }
        self.server_tick = frame.tick;
        self.ack = frame.ack;
        self.slot = Some(i);
        self.peers = frame.peers;
        self.waiting = frame.waiting;
        self.snapshots += 1;
        self.last = Instant::now();
        let sample = self.stamp().wrapping_sub(frame.echoed).min(5000) as f32;
        self.rtt_ms = if new {
            sample
        } else {
            self.rtt_ms * 0.84 + 0.16 * sample
        };
        while self.history.front().is_some_and(|s| s.seq <= frame.ack) {
            self.history.pop_front();
        }
        let old = g.runners[i];
        let previous = g.stats[i];
        let old_score = g.score;
        let old_holder = g.ball.holder;
        let old_charge = g.ball.charged;
        let mut next = frame.game;
        // A missing low-priority pose is not a respawn. Preserve the previous remote
        // state and coast briefly toward the next fresh sample, never through a reset.
        if !new && !first_round && next.teams == g.teams {
            for j in 0..next.count() {
                if frame.updated & (1u128 << j) == 0 {
                    next.runners[j] = g.runners[j];
                    next.runners[j].p = self.end_pose[j];
                    if next.runners[j].down <= 0. && !self.waiting && next.countdown <= 0. {
                        next.runners[j].p += next.runners[j].v * (DT * SNAP_INTERVAL as f32);
                    }
                    next.stats[j] = g.stats[j];
                    next.kits[j] = g.kits[j];
                }
            }
        }
        next.arena.shards = std::mem::take(&mut g.arena.shards);
        if !new && !first_round {
            for (old_t, new_t) in g.arena.tiles.iter().zip(&next.arena.tiles) {
                if old_t.active() && !new_t.active() {
                    next.arena
                        .shards
                        .extend(crate::arena::debris(*new_t, old_t.at, 0, 0));
                }
            }
            next.arena.shards.truncate(crate::arena::SHARD_LIMIT);
        }
        for j in 0..next.count() {
            let a = g.runners[j].p;
            let b = next.runners[j].p;
            self.start_pose[j] = if new || first_round || a.distance(b) > 3. {
                b
            } else {
                a
            };
            self.end_pose[j] = b;
        }
        self.start_ball = if new
            || first_round
            || old_holder != next.ball.holder
            || g.ball.pos.distance(next.ball.pos) > 3.
        {
            next.ball.pos
        } else {
            g.ball.pos
        };
        self.end_ball = next.ball.pos;
        self.alpha = 0.;
        if !self.waiting {
            for s in &self.history {
                predict(&mut next, i, s.input);
            }
        }
        let p = next.runners[i];
        let error = old.p - p.p;
        if !new && !first_round && old.down <= 0. && p.down <= 0. {
            self.last_correction = error.length();
            self.max_correction = self.last_correction.max(self.max_correction);
            self.offset = if self.last_correction < 1.5 {
                (self.offset + error).clamp_length_max(0.45)
            } else {
                Vec3::ZERO
            };
        } else {
            self.offset = Vec3::ZERO;
        }
        next.announcement = g.announcement;
        next.announcement_left = g.announcement_left;
        next.shake = g.shake;
        next.hit_marker = g.hit_marker;
        next.hurt_marker = g.hurt_marker;
        if !new {
            if old.shield > p.shield + 0.09 || old.health > p.health + 0.001 {
                next.hurt_marker = 0.32;
                next.shake = 0.16;
            }
            if old.rhythm.confirm != next.runners[i].rhythm.confirm
                || previous.tags < next.stats[i].tags
                || previous.takeaways < next.stats[i].takeaways
            {
                next.hit_marker = 0.21;
            }
            if old_score != next.score {
                next.announce(
                    if old_score[0] < next.score[0] {
                        "TIDE SCORES"
                    } else {
                        "EMBER SCORES"
                    },
                    1.8,
                );
            } else if old_holder != Some(i) && next.ball.holder == Some(i) {
                next.announce("CARRYING  /  LMB TO PASS", 1.);
            } else if old_charge != next.ball.charged && next.ball.charged.is_some() {
                next.announce("CORE CHARGED", 1.);
            }
        }
        *g = next;
    }
    /// Local movement never waits for the server. Gameplay-changing contacts remain authoritative.
    pub fn step(&mut self, g: &mut Match, input: Input) -> io::Result<()> {
        self.sequence += 1;
        self.history.push_back(Sample {
            seq: self.sequence,
            input,
        });
        while self.history.len() > 180 {
            self.history.pop_front();
        }
        if self.sequence.is_multiple_of(2)
            || input.jump
            || input.dash
            || input.switch
            || input.slot != 0
            || input.pass
            || input.strike
        {
            self.send(false)?;
        }
        let Some(i) = self.slot else { return Ok(()) };
        if self.waiting {
            return Ok(());
        }
        predict(g, i, input);
        self.alpha = (self.alpha + 1. / SNAP_INTERVAL as f32).min(1.);
        for j in 0..g.count() {
            if j != i {
                let p = &mut g.runners[j];
                p.p = self.start_pose[j].lerp(self.end_pose[j], self.alpha);
                // Coast a missing pose without simulating anyone else's hit.
                // The next fresh state corrects both fields, including cancels.
                if p.rig == Rig::Pulse && p.down <= 0. && g.countdown <= 0. {
                    p.swing = (p.swing - DT).max(0.);
                    p.rhythm.wind = p.rhythm.wind.saturating_sub(1);
                }
            }
        }
        g.mount_crew();
        g.ball.pos = self.start_ball.lerp(self.end_ball, self.alpha);
        self.offset *= 0.8;
        g.arena.advance_debris();
        for b in &mut g.impacts {
            b.t += DT;
        }
        g.impacts.retain(|b| b.t < 0.36);
        for ribbon in &mut g.ribbons {
            ribbon.age += DT;
        }
        g.ribbons.retain(|b| b.age < 0.095);
        for t in [
            &mut g.hurt_marker,
            &mut g.hit_marker,
            &mut g.shake,
            &mut g.announcement_left,
        ] {
            *t = (*t - DT).max(0.);
        }
        Ok(())
    }
    pub fn controlled<'a>(&self, g: &'a Match) -> Option<&'a Runner> {
        self.slot.map(|i| &g.runners[i])
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.send(true);
    }
}
