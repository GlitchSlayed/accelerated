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

/// One snapshot of travel, independent from authoritative event fields.
/// Tame the velocity tangents per axis: a turn, stop or sudden collision
/// cannot curl this presentation curve past either received end point.
#[derive(Clone, Copy, Default)]
struct Path {
    from: Vec3,
    to: Vec3,
    enter: Vec3,
    exit: Vec3,
}
impl Path {
    fn segment(a: Vec3, b: Vec3, va: Vec3, vb: Vec3, snap: bool) -> Self {
        if snap || a.distance_squared(b) > 9. {
            return Self {
                from: b,
                to: b,
                ..default()
            };
        }
        let limit = 2. * (b - a);
        let tangent = |v: Vec3| {
            (v * (DT * SNAP_INTERVAL as f32)).clamp(limit.min(Vec3::ZERO), limit.max(Vec3::ZERO))
        };
        Self {
            from: a,
            to: b,
            enter: tangent(va),
            exit: tangent(vb),
        }
    }
    fn at(self, t: f32) -> Vec3 {
        if t >= 1. {
            return self.to;
        }
        let u = 1. - t;
        self.from.lerp(self.to, t * t * (3. - 2. * t)) + (self.enter * u - self.exit * t) * (t * u)
    }
}
#[derive(Clone, Copy, Default)]
struct Facing {
    from: Vec3,
    to: Vec3,
}
impl Facing {
    fn at(self, t: f32) -> Vec3 {
        if t >= 1. {
            return self.to;
        }
        if t <= 0. || self.from == self.to {
            return self.from;
        }
        let dot = self.from.dot(self.to);
        if dot > 0.9995 {
            return self.from.lerp(self.to, t).normalize_or_zero();
        }
        // An about-face needs a stable yaw, not a zero vector halfway
        // through a linear blend or a 180 degree trip over the pole.
        let a = self.from.x.atan2(-self.from.z);
        let b = self.to.x.atan2(-self.to.z);
        let yaw = a + t * ((b - a).sin().atan2((b - a).cos()));
        let pitch = self
            .from
            .y
            .clamp(-1., 1.)
            .asin()
            .lerp(self.to.y.clamp(-1., 1.).asin(), t);
        let (x, z) = yaw.sin_cos();
        let (y, h) = pitch.sin_cos();
        Vec3::new(h * x, y, -h * z)
    }
}

/// Allow an unobstructed, freshly observed runner one extra interval of
/// cosmetic travel if a packet is late. Do not advance time, resolve contact,
/// change ownership or keep simulating through a longer outage.
fn late_pose(p: &Runner, arena: &crate::arena::Arena, intervals: f32) -> Vec3 {
    let d = (p.v * (intervals.clamp(0., 1.) * SNAP_INTERVAL as f32 * DT)).clamp_length_max(0.75);
    let Some(dir) = d.try_normalize() else {
        return p.p;
    };
    let origin = p.mid();
    if arena.clear(origin, origin + d + dir * crate::arena::R) {
        p.p + d
    } else {
        p.p
    }
}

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
    last_pose: [u64; ATHLETES],
    path: [Path; ATHLETES],
    facing: [Facing; ATHLETES],
    core: Path,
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
            last_pose: [0; ATHLETES],
            path: [Path::default(); ATHLETES],
            facing: [Facing::default(); ATHLETES],
            core: Path::default(),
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
        let elapsed = frame.tick - self.server_tick;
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
        // Do not invent actors at spawn while the 128-seat rotation warms
        // up. A runner not present in this sample can coast for one full
        // rotation, never forever after a burst of losses.
        if new || first_round || next.teams != g.teams || next.mode != g.mode {
            self.last_pose.fill(0);
        }
        for j in 0..next.count() {
            if frame.updated & (1u128 << j) != 0 {
                self.last_pose[j] = frame.tick;
            } else if self.last_pose[j] == 0 {
                next.runners[j].down = DT;
            } else {
                let p = &mut next.runners[j];
                let anchor = (p.p, p.v, p.down);
                *p = g.runners[j];
                p.p = self.path[j].to;
                p.aim = self.facing[j].to;
                if frame.motion & (1u128 << j) != 0 {
                    self.last_pose[j] = frame.tick;
                    (p.p, p.v, p.down) = anchor;
                } else if frame.tick - self.last_pose[j] >= SNAP_INTERVAL * 16 {
                    p.v = Vec3::ZERO;
                    p.hook = None;
                    p.wall_running = false;
                } else if p.down <= 0.
                    && !self.waiting
                    && next.countdown <= 0.
                    && next.winner.is_none()
                {
                    p.p += p.v * (DT * elapsed.min(SNAP_INTERVAL * 2) as f32);
                }
                next.stats[j] = g.stats[j];
                next.kits[j] = g.kits[j];
            }
            if j == i {
                continue;
            }
            let p = &mut next.runners[j];
            if p.hook.is_some_and(|h| !next.arena.tiles[h.tile].active()) {
                p.hook = None;
            }
            // Compact remote records include a wall-run flag, not the normal.
            // Reconstruct it against the fully decoded, current tile topology.
            if p.wall_running {
                p.surface = next.arena.wall_normal(p.mid());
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
        // Publishing the raw endpoint on poll, then interpolating from the
        // previous frame on step, produces a visible rewind at render rates
        // above the simulation rate. Keep painting from the current pose.
        // Scores, gear, state changes and the local runner never wait on this.
        let reset = new
            || first_round
            || self.waiting
            || next.countdown > 0.
            || next.winner.is_some()
            || next.teams != g.teams
            || next.mode != g.mode;
        for j in 0..next.count() {
            if j == i {
                continue;
            }
            let a = g.runners[j];
            let b = &mut next.runners[j];
            let snap = reset
                || a.down > 0.
                || b.down > 0.
                || a.ride.driver != b.ride.driver
                || a.p.distance_squared(b.p) > 9.;
            self.path[j] = Path::segment(a.p, b.p, a.v, b.v, snap);
            self.facing[j] = Facing {
                from: if snap { b.aim } else { a.aim },
                to: b.aim,
            };
            b.p = self.path[j].from;
            b.aim = self.facing[j].from;
        }
        self.core = Path::segment(
            g.ball.pos,
            next.ball.pos,
            g.ball.vel,
            next.ball.vel,
            reset || old_holder != next.ball.holder || next.ball.holder.is_some(),
        );
        next.ball.pos = self.core.from;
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
        let advance = self.alpha < 2.;
        self.alpha = (self.alpha + 1. / SNAP_INTERVAL as f32).min(2.);
        for j in 0..g.count() {
            if j != i {
                let p = &mut g.runners[j];
                if advance {
                    p.p = self.path[j].at(self.alpha);
                    p.aim = self.facing[j].at(self.alpha);
                }
                // Coast a missing pose without simulating anyone else's hit.
                // The next fresh state corrects both fields, including cancels.
                if p.down <= 0. && g.countdown <= 0. && g.winner.is_none() {
                    if advance
                        && self.alpha > 1.
                        && self.last_pose[j] == self.server_tick
                        && p.ride.driver.is_none()
                    {
                        p.p = late_pose(p, &g.arena, self.alpha - 1.);
                    }
                    p.swing = (p.swing - DT).max(0.);
                    p.rhythm.wind = p.rhythm.wind.saturating_sub(1);
                    p.rhythm.flash = p.rhythm.flash.saturating_sub(1);
                }
            }
        }
        g.mount_crew();
        g.ball.pos = self.core.at(self.alpha);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        format::Teams,
        network::{
            Server,
            wire::{Header, pack_snapshot},
        },
        sim::{HALF_X, Hook, Mode},
    };
    fn frame(c: &Client, g: &Match, index: u64) -> Vec<u8> {
        pack_snapshot(
            g,
            Header {
                session: c.nonce,
                tick: index * SNAP_INTERVAL,
                slot: 0,
                ack: 0,
                echoed: 0,
                peers: 1,
                waiting: false,
            },
            &c.key,
            &mut super::super::wire::Ledger::default(),
        )
    }
    #[test]
    fn rotations_do_not_conjure_unseen_teammates_or_coast_forever() {
        let room = Server::with_teams(
            "127.0.0.1:0".parse().unwrap(),
            Mode::Slipstream,
            Teams::new(64).unwrap(),
        )
        .unwrap();
        let mut src = Match::with_teams(Mode::Slipstream, Teams::new(64).unwrap());
        let mut client = Client::connect(&room.invite()).unwrap();
        let mut view = Match::new(Mode::Break);
        let first = unpack_snapshot(&frame(&client, &src, 1), &client.key)
            .unwrap()
            .updated;
        let second = unpack_snapshot(&frame(&client, &src, 2), &client.key)
            .unwrap()
            .updated;
        let id = (first & !second).trailing_zeros() as usize;
        assert!(id < 128);
        src.runners[id].v = Vec3::X * 11.;
        client.receive(&mut view, &frame(&client, &src, 1));
        assert_eq!((0..128).filter(|i| view.active(*i)).count(), 16);
        // Skip an entire schedule except remote group two. Its other peers
        // may appear, but the missing player must stop rather than drift.
        for n in [2, 18, 34] {
            client.receive(&mut view, &frame(&client, &src, n));
        }
        assert_eq!(view.runners[id].v, Vec3::ZERO);
        assert!(view.runners[id].p.distance(src.runners[id].p) < 0.42);
        for n in 35..=50 {
            client.receive(&mut view, &frame(&client, &src, n));
        }
        assert_eq!((0..128).filter(|i| view.active(*i)).count(), 128);
        assert!(view.runners[id].v.x > 10.);
    }
    #[test]
    fn compact_poses_recover_wall_banks_and_cut_a_broken_tether() {
        let mut room = Server::bind("127.0.0.1:0".parse().unwrap(), Mode::Circuit).unwrap();
        let mut client = Client::connect(&room.invite()).unwrap();
        let mut view = Match::new(Mode::Break);
        let src = &mut room.game;
        let p = &mut src.runners[1];
        p.p = Vec3::new(HALF_X - crate::arena::R, 1.3, 8.);
        p.rig = Rig::Glint;
        p.swing = 0.073;
        p.wall_running = true;
        p.grounded = false;
        let (tile, at) = src.arena.ray(p.mid(), Vec3::X, 2.).unwrap();
        p.hook = Some(Hook {
            tile,
            at,
            length: 2.,
            ttl: 1.,
        });
        client.receive(&mut view, &frame(&client, src, 1));
        assert_eq!(view.runners[1].surface, Vec3::NEG_X);
        assert_eq!(view.runners[1].rhythm.flash, 9);
        assert!(view.runners[1].hook.is_some());
        src.arena.tiles[tile].hp = 0.;
        src.arena.tiles[tile].timer = 8.;
        client.receive(&mut view, &frame(&client, src, 2));
        assert!(view.runners[1].hook.is_none());
        assert_eq!(view.runners[1].surface, Vec3::ZERO);
    }
    #[test]
    fn late_motion_stops_at_solid_walls_and_cannot_run_off_on_its_own() {
        let g = Match::new(Mode::Break);
        let mut p = g.runners[0];
        p.p = Vec3::ZERO;
        p.v = Vec3::X * 12.;
        assert!(late_pose(&p, &g.arena, 0.25).distance(Vec3::X * 0.1) < 0.0001);
        assert!(late_pose(&p, &g.arena, 100.).distance(Vec3::X * 0.4) < 0.0001);
        p.v = Vec3::X * 37.;
        assert!(late_pose(&p, &g.arena, 1.).length() <= 0.7501);
        p.p = Vec3::new(HALF_X - crate::arena::R, 0., 7.);
        assert_eq!(late_pose(&p, &g.arena, 1.), p.p);
    }
    #[test]
    fn reversing_velocities_cannot_bend_outside_received_endpoints() {
        let a = Vec3::new(1., 2., 0.4);
        let b = Vec3::new(2., 1.8, 0.4);
        for x in [-60., -0.1, 0., 30., 90.] {
            for y in [-50., -0.02, 0., 26., 55.] {
                let curve = Path::segment(a, b, Vec3::splat(x), Vec3::splat(y), false);
                let mut prev = a;
                for tick in 0..=120 {
                    let p = curve.at(tick as f32 / 120.);
                    assert!(
                        p.x + 0.00001 >= prev.x
                            && p.y <= prev.y + 0.00001
                            && (p.z - 0.4).abs() < 0.00001
                    );
                    prev = p;
                }
                assert_eq!(prev, b);
            }
        }
    }
}
