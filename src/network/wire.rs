//! Small little-endian wire format. Never deserialize memory layouts or accept client transforms.
use super::{MAX_DGRAM, REDUNDANCY, ROOM_FORMAT, RoomKey};
use crate::sim::{ATHLETES, Burst, Hook, Input, Match, Mode, Rig, Runner};
use bevy::prelude::*;
const INTENT: u8 = 1;
const FRAME: u8 = 2;
const TAG: usize = 32;
const POS: f32 = 192.;
const DIR: f32 = 32760.;
const SEC: f32 = 1000.;

#[derive(Copy, Clone, Debug)]
pub(super) struct Sample {
    pub seq: u32,
    pub input: Input,
}

pub(super) struct Intent {
    pub nonce: u64,
    pub stamp: u32,
    pub suit: crate::equipment::Suit,
    pub samples: Vec<Sample>,
    pub leave: bool,
}
pub(super) struct Snapshot {
    pub session: u64,
    pub tick: u64,
    pub slot: usize,
    pub ack: u32,
    pub echoed: u32,
    pub peers: u128,
    pub waiting: bool,
    pub game: Match,
    pub updated: u128,
    pub motion: u128,
}
struct W(Vec<u8>);
impl W {
    fn header(kind: u8, session: u64) -> Self {
        let mut w = Self(Vec::with_capacity(MAX_DGRAM));
        w.0.extend(ROOM_FORMAT);
        w.u8(kind);
        w.u64(session);
        w
    }
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.0.extend(v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend(v.to_le_bytes());
    }
    fn quant(&mut self, n: f32, k: f32) {
        self.u16((n * k).round() as u16);
    }
    fn vec(&mut self, v: Vec3, k: f32) {
        for x in v.to_array() {
            self.u16(((x * k).round() as i16) as u16);
        }
    }
    fn index(&mut self, who: Option<usize>) {
        self.u8(who.map_or(255, |i| i as u8));
    }
    fn sign(mut self, key: &RoomKey) -> Vec<u8> {
        let mac = blake3::keyed_hash(key, &self.0);
        self.0.extend(mac.as_bytes());
        assert!(self.0.len() <= MAX_DGRAM, "format exceeds datagram budget");
        self.0
    }
}
struct R<'a>(&'a [u8]);
impl<'a> R<'a> {
    fn open(bytes: &'a [u8], key: &RoomKey, kind: u8) -> Option<Self> {
        if !(TAG + 13..=MAX_DGRAM).contains(&bytes.len())
            || &bytes[..4] != ROOM_FORMAT
            || bytes[4] != kind
        {
            return None;
        }
        let (body, tag) = bytes.split_at(bytes.len() - TAG);
        let expected = blake3::Hash::from_bytes(tag.try_into().ok()?);
        if blake3::keyed_hash(key, body) != expected {
            return None;
        }
        Some(Self(&body[5..]))
    }
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_at_checked(N)?;
        self.0 = rest;
        head.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take()?))
    }
    fn quant(&mut self, k: f32) -> Option<f32> {
        Some(self.u16()? as f32 / k)
    }
    fn vec(&mut self, k: f32) -> Option<Vec3> {
        Some(
            Vec3::new(
                self.u16()? as i16 as f32,
                self.u16()? as i16 as f32,
                self.u16()? as i16 as f32,
            ) / k,
        )
    }
    fn index(&mut self, count: usize) -> Option<Option<usize>> {
        let who = self.u8()? as usize;
        match who {
            255 => Some(None),
            i if i < count => Some(Some(i)),
            _ => None,
        }
    }
}
pub(super) fn pack_intent(intent: &Intent, key: &RoomKey) -> Vec<u8> {
    let mut w = W::header(INTENT, intent.nonce);
    w.u32(intent.stamp);
    w.u32(intent.suit.pack());
    w.u8(u8::from(intent.leave));
    w.u8(intent.samples.len() as u8);
    for s in &intent.samples {
        let i = s.input;
        w.u32(s.seq);
        w.vec(i.aim, DIR);
        w.vec(i.wish, DIR);
        let mut flags = 0;
        for (k, enabled) in [
            i.jump, i.slide, i.grapple, i.dash, i.strike, i.pass, i.switch, i.trigger,
        ]
        .iter()
        .enumerate()
        {
            flags |= u8::from(*enabled) << k;
        }
        w.u8(flags);
        w.u8(i.slot.min(10) | (u8::from(i.focus) << 7));
    }
    w.sign(key)
}
pub(super) fn unpack_intent(bytes: &[u8], key: &RoomKey) -> Option<Intent> {
    let mut r = R::open(bytes, key, INTENT)?;
    let nonce = r.u64()?;
    let stamp = r.u32()?;
    let suit = crate::equipment::Suit::unpack(r.u32()?)?;
    let leave = r.u8()? == 1;
    let n = r.u8()? as usize;
    if n > REDUNDANCY {
        return None;
    }
    let mut samples = Vec::with_capacity(n);
    let mut last = 0;
    for _ in 0..n {
        let seq = r.u32()?;
        if seq <= last {
            return None;
        }
        last = seq;
        let aim = r.vec(DIR)?.normalize_or_zero();
        let wish = r.vec(DIR)?.clamp_length_max(1.);
        let f = r.u8()?;
        let extra = r.u8()?;
        if extra & 127 > 10 {
            return None;
        }
        let input = Input {
            slot: extra & 127,
            focus: extra & 128 != 0,
            trigger: f & 128 != 0,
            aim,
            wish,
            jump: f & 1 != 0,
            slide: f & 2 != 0,
            grapple: f & 4 != 0,
            dash: f & 8 != 0,
            strike: f & 16 != 0,
            pass: f & 32 != 0,
            switch: f & 64 != 0,
        };
        samples.push(Sample { seq, input });
    }
    r.0.is_empty().then_some(Intent {
        nonce,
        stamp,
        suit,
        leave,
        samples,
    })
}

fn write_runner(w: &mut W, r: &Runner) {
    // Preserve the exact contact plane for prediction. A rounded-up boot edge can
    // otherwise overlap a wall and trigger a spurious correction on the next tick.
    for value in r.p.to_array().into_iter().chain(r.v.to_array()) {
        w.u32(value.to_bits());
    }
    w.vec(r.aim, DIR);
    w.vec(r.surface, DIR);
    let mut flags = 0;
    for (k, b) in [
        r.rig == Rig::Shear,
        r.wall_running,
        r.grounded,
        r.can_air_jump,
        r.duck,
    ]
    .iter()
    .enumerate()
    {
        flags |= u8::from(*b) << k;
    }
    w.u8(flags);
    w.u8(r.chain);
    w.u8(r.rig as u8);
    let c = r.rhythm;
    for byte in [
        c.heat,
        c.wind,
        c.beats,
        c.flash,
        c.sequence,
        u8::from(c.focus),
    ] {
        w.u8(byte);
    }
    w.u16(c.confirm);
    w.index(r.hook.map(|h| h.tile));
    if let Some(h) = r.hook {
        w.vec(h.at, POS);
        w.quant(h.length, SEC);
        w.quant(h.ttl, SEC);
    }
    for f in [
        r.hook_cd,
        r.dash_cd,
        r.swing,
        r.strike_cd,
        r.down,
        r.guard,
        r.wall_time,
        r.slide_t,
        r.regrab,
        r.last_jump,
        r.jump_buf,
        r.coyote,
        r.strafe_lock,
        r.shield,
        r.health,
        r.recover,
    ] {
        w.quant(f, SEC);
    }
}
fn read_runner(rd: &mut R<'_>, r: &mut Runner, tile_count: usize) -> Option<()> {
    for vector in [&mut r.p, &mut r.v] {
        for axis in 0..3 {
            let x = f32::from_bits(rd.u32()?);
            if !x.is_finite() || x.abs() > 128. {
                return None;
            }
            vector[axis] = x;
        }
    }
    r.aim = rd.vec(DIR)?.normalize_or_zero();
    r.surface = rd.vec(DIR)?;
    let f = rd.u8()?;

    r.wall_running = f & 2 != 0;
    r.grounded = f & 4 != 0;
    r.can_air_jump = f & 8 != 0;
    r.duck = f & 16 != 0;
    r.chain = rd.u8()?;
    r.rig = Rig::from_index(rd.u8()?)?;
    r.rhythm = crate::circuit::Rhythm {
        heat: rd.u8()?,
        wind: rd.u8()?,
        beats: rd.u8()?,
        flash: rd.u8()?,
        sequence: rd.u8()?,
        focus: rd.u8()? != 0,
        confirm: rd.u16()?,
    };
    if let Some(tile) = rd.index(tile_count)? {
        r.hook = Some(Hook {
            tile,
            at: rd.vec(POS)?,
            length: rd.quant(SEC)?,
            ttl: rd.quant(SEC)?,
        });
    }
    for x in [
        &mut r.hook_cd,
        &mut r.dash_cd,
        &mut r.swing,
        &mut r.strike_cd,
        &mut r.down,
        &mut r.guard,
        &mut r.wall_time,
        &mut r.slide_t,
        &mut r.regrab,
        &mut r.last_jump,
        &mut r.jump_buf,
        &mut r.coyote,
        &mut r.strafe_lock,
        &mut r.shield,
        &mut r.health,
        &mut r.recover,
    ] {
        *x = rd.quant(SEC)?;
    }
    ((0.0..=1.).contains(&r.health) && (0.0..=1.).contains(&r.shield)).then_some(())
}
#[derive(Clone, Copy)]
pub(super) struct Header {
    pub session: u64,
    pub tick: u64,
    pub slot: usize,
    pub ack: u32,
    pub echoed: u32,
    pub peers: u128,
    pub waiting: bool,
}
const REMOTE_BUDGET: usize = 15;
/// Guarantee the carrier, retain the closest opponents and rotate an independent
/// absolute sample through every other slot. No update depends on a missing packet.
fn interests(g: &Match, h: Header) -> Vec<usize> {
    let count = g.count();
    let mut ids = Vec::with_capacity(REMOTE_BUDGET);
    let mut chosen = 1u128 << h.slot;
    if let Some(j) = g.ball.holder
        && j != h.slot
    {
        ids.push(j);
        chosen |= 1u128 << j;
    }
    // A player's own driver or passenger must never be a stale, coasting
    // remote. Keep the carrier first and the rotating eight samples intact.
    if g.mode == Mode::Convoy {
        for j in 0..count {
            let driver = g.runners[h.slot].ride.driver == Some(j);
            let passenger = g.runners[j].ride.driver == Some(h.slot);
            if (driver || passenger) && chosen & (1u128 << j) == 0 {
                ids.push(j);
                chosen |= 1u128 << j;
                break;
            }
        }
    }
    if count > REMOTE_BUDGET + 1 {
        let pos = g.runners[h.slot].p;
        let mut nearest = [(f32::INFINITY, 0usize); 7];
        for (i, runner) in g.runners.iter().enumerate().take(count) {
            if chosen & (1u128 << i) != 0 {
                continue;
            }
            let d = runner.p.distance_squared(pos);
            if d < nearest[6].0 {
                let at = nearest.partition_point(|pair| pair.0 < d);
                nearest.copy_within(at..6, at + 1);
                nearest[at] = (d, i);
            }
        }
        for (_, i) in nearest {
            if ids.len() == 7 {
                break;
            }
            ids.push(i);
            chosen |= 1u128 << i;
        }
    }
    let base = (h.tick / super::SNAP_INTERVAL) as usize * 8;
    for offset in 0..count {
        let i = (base + offset) % count;
        if ids.len() == REMOTE_BUDGET {
            break;
        }
        if chosen & (1u128 << i) == 0 {
            ids.push(i);
        }
    }
    ids
}
fn put_identity(w: &mut W, g: &Match, j: usize) {
    w.u32(g.kits[j].pack());
    if g.mode == Mode::Convoy {
        w.u8(g.runners[j].ride.pack());
        w.index(g.runners[j].ride.driver);
    }
    let s = g.stats[j];
    for n in [s.scores, s.takeaways, s.tags, s.passes, s.changes] {
        w.u16(n);
    }
}
fn get_identity(r: &mut R<'_>, g: &mut Match, j: usize) -> Option<()> {
    g.kits[j] = crate::equipment::Suit::unpack(r.u32()?)?;
    if g.mode == Mode::Convoy {
        let ride = crate::convoy::Ride::unpack(r.u8()?, r.index(g.count())?)?;
        if ride
            .driver
            .is_some_and(|k| k == j || crate::sim::team(k) != crate::sim::team(j))
        {
            return None;
        }
        g.runners[j].ride = ride;
    }
    let s = &mut g.stats[j];
    s.scores = r.u16()?;
    s.takeaways = r.u16()?;
    s.tags = r.u16()?;
    s.passes = r.u16()?;
    s.changes = r.u16()?;
    Some(())
}
fn write_remote(w: &mut W, g: &Match, j: usize) {
    w.u8(j as u8);
    put_identity(w, g, j);
    let p = g.runners[j];
    w.vec(p.p, POS);
    w.vec(p.v, POS);
    for a in p.aim.to_array() {
        w.u8((a * 127.).round() as i8 as u8);
    }
    let flags = (p.rig as u8) << 5
        | (u8::from(p.wall_running) << 1)
        | (u8::from(p.grounded) << 2)
        | (u8::from(p.duck) << 3)
        | (u8::from(p.hook.is_some()) << 4);
    w.u8(flags);
    w.u8(p.rhythm.wind);
    w.u8((p.down * 50.).ceil() as u8);
    w.u8((p.shield * 255.).round() as u8);
    w.u8((p.health * 255.).round() as u8);
    w.u8((p.swing * 240.).round() as u8);
    if let Some(h) = p.hook {
        w.u8(h.tile as u8);
        w.vec(h.at, POS);
    }
}
fn read_remote(r: &mut R<'_>, g: &mut Match, j: usize) -> Option<()> {
    get_identity(r, g, j)?;
    let p = &mut g.runners[j];
    p.p = r.vec(POS)?;
    p.v = r.vec(POS)?;
    p.aim = Vec3::new(
        r.u8()? as i8 as f32,
        r.u8()? as i8 as f32,
        r.u8()? as i8 as f32,
    )
    .normalize_or_zero();
    let flags = r.u8()?;
    p.rig = Rig::from_index(flags >> 5)?;
    p.rhythm.wind = r.u8()?;
    p.wall_running = flags & 2 != 0;
    p.grounded = flags & 4 != 0;
    p.duck = flags & 8 != 0;
    p.down = r.u8()? as f32 / 50.;
    p.shield = r.u8()? as f32 / 255.;
    p.health = r.u8()? as f32 / 255.;
    p.swing = r.u8()? as f32 / 240.;
    if p.rig.emitter() {
        p.rhythm.flash = (p.swing * crate::sim::HZ).round().min(9.) as u8;
    }
    if flags & 16 != 0 {
        let tile = r.index(g.arena.tiles.len())??;
        let at = r.vec(POS)?;
        p.hook = Some(Hook {
            tile,
            at,
            length: at.distance(p.p),
            ttl: 0.5,
        });
    }
    Some(())
}
// Reserve every full pose, tether, tile and event first. Spend only the
// remaining bytes on movements that diverge from their last sent trajectory.
// These are absolute poses; losing one cannot corrupt a later packet.
const MOTION_BYTES: usize = 10;
#[derive(Default, Clone, Copy)]
struct Sent {
    at: u64,
    pos: Vec3,
    v: Vec3,
    down: bool,
}
#[derive(Default)]
pub(super) struct Ledger(Vec<Sent>);
impl Ledger {
    fn append(&mut self, w: &mut W, g: &Match, h: Header, full: u128) {
        if g.count() <= REMOTE_BUDGET + 1 || h.waiting {
            return;
        }
        self.0.resize(g.count(), Sent::default());
        let cap = MAX_DGRAM.saturating_sub(w.0.len() + TAG) / MOTION_BYTES;
        let mut ranked = [(0f32, 0usize); ATHLETES];
        let mut n = 0;
        let eye = g.runners[h.slot].p;
        for (id, last) in self.0.iter_mut().enumerate() {
            let p = &g.runners[id];
            let down = p.down > 0.;
            if full & (1u128 << id) != 0 {
                *last = Sent {
                    at: h.tick,
                    pos: p.p,
                    v: p.v,
                    down,
                };
            } else if last.at > 0 {
                let age = h.tick.saturating_sub(last.at) as f32 * crate::sim::DT;
                let predicted = last.pos + last.v * age;
                let err = predicted.distance_squared(p.p) + 0.004 * p.v.distance_squared(last.v);
                let priority = if last.down != down {
                    1e6
                } else if down {
                    continue;
                } else {
                    err / (1. + eye.distance_squared(p.p) / 441.)
                };
                if priority > 0.0006 {
                    ranked[n] = (priority, id);
                    n += 1;
                }
            }
        }
        if n > cap {
            ranked[..n].select_nth_unstable_by(cap, |a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        }
        for &(_, id) in &ranked[..n.min(cap)] {
            let p = &g.runners[id];
            let down = p.down > 0.;
            w.u8(id as u8 | (u8::from(down) << 7));
            w.vec(p.p, POS);
            let v = (p.v * 2.)
                .round()
                .clamp(Vec3::splat(-128.), Vec3::splat(127.));
            for x in v.to_array() {
                w.u8(x as i8 as u8);
            }
            self.0[id] = Sent {
                at: h.tick,
                pos: p.p,
                v: v * 0.5,
                down,
            };
        }
    }
}

pub(super) fn pack_snapshot(g: &Match, h: Header, key: &RoomKey, ledger: &mut Ledger) -> Vec<u8> {
    let mut w = W::header(FRAME, h.session);
    w.u64(h.tick);
    w.u8(h.slot as u8);
    w.u32(h.ack);
    w.u32(h.echoed);
    w.0.extend(h.peers.to_le_bytes());
    w.u8(u8::from(h.waiting));
    w.u8(g.teams.size() as u8);
    w.u8(match g.teams.course() {
        crate::format::Course::Standard => 0,
        crate::format::Course::Fusebox => 1,
        crate::format::Course::Ravel => 2,
        crate::format::Course::Perihelion => 3,
        crate::format::Course::Siltglass => 4,
        crate::format::Course::LanternCut => 5,
        crate::format::Course::BellThroat => 6,
    });
    w.u8(match g.mode {
        Mode::Break => 0,
        Mode::Relay => 1,
        Mode::Slipstream => 2,
        Mode::Practice => 3,
        Mode::Circuit => 4,
        Mode::Convoy => 5,
    });
    w.u64(g.tick);
    w.u8(g.score[0]);
    w.u8(g.score[1]);
    w.index(g.winner);
    w.quant(g.clock, 120.);
    w.quant(g.countdown, SEC);
    w.u8(u8::from(g.sudden_death));
    put_identity(&mut w, g, h.slot);
    write_runner(&mut w, &g.runners[h.slot]);
    let mut full = 1u128 << h.slot;
    let remote = interests(g, h);
    w.u8(remote.len() as u8);
    for j in remote {
        full |= 1u128 << j;
        write_remote(&mut w, g, j);
    }
    w.vec(g.ball.pos, POS);
    w.vec(g.ball.vel, POS);
    w.index(g.ball.holder);
    w.index(g.ball.previous);
    w.index(g.ball.charged);
    w.quant(g.ball.reset, SEC);
    w.u32(g.arena.broken);
    // Full topology + remaining repair time, not an unreliable stream of break events.
    for t in &g.arena.tiles {
        let b = if t.active() {
            (127. * t.hp / t.hp_max()).round().clamp(0., 127.) as u8
        } else {
            128 + (127. * t.timer / 9.).round().clamp(1., 127.) as u8
        };
        w.u8(b);
    }
    w.u8(g.impacts.len().min(4) as u8);
    for b in g.impacts.iter().rev().take(4) {
        w.vec(b.p, POS);
        w.quant(b.t, SEC);
        w.quant(b.radius, SEC);
        w.u8(b.side as u8);
    }
    w.u8(g.ribbons.len().min(4) as u8);
    for b in g.ribbons.iter().rev().take(4) {
        w.vec(b.start, POS);
        w.vec(b.end, POS);
        w.u8((b.age * 240.).round() as u8);
        w.u8((b.rig as u8) << 1 | b.side as u8);
    }
    ledger.append(&mut w, g, h, full);
    w.sign(key)
}
pub(super) fn unpack_snapshot(bytes: &[u8], key: &RoomKey) -> Option<Snapshot> {
    let mut r = R::open(bytes, key, FRAME)?;
    let session = r.u64()?;
    let tick = r.u64()?;
    let slot = r.u8()? as usize;
    if slot >= ATHLETES {
        return None;
    }
    let ack = r.u32()?;
    let echoed = r.u32()?;
    let peers = u128::from_le_bytes(r.take()?);
    let waiting = r.u8()? != 0;
    let teams = crate::format::Teams::new(r.u8()? as usize)?.on(match r.u8()? {
        0 => crate::format::Course::Standard,
        1 => crate::format::Course::Fusebox,
        2 => crate::format::Course::Ravel,
        3 => crate::format::Course::Perihelion,
        4 => crate::format::Course::Siltglass,
        5 => crate::format::Course::LanternCut,
        6 => crate::format::Course::BellThroat,
        _ => return None,
    })?;
    if slot >= teams.slots()
        || peers & (1u128 << slot) == 0
        || (teams.slots() < 128 && peers >> teams.slots() != 0)
    {
        return None;
    }
    let mut g = Match::with_teams(
        match r.u8()? {
            0 => Mode::Break,
            1 => Mode::Relay,
            2 => Mode::Slipstream,
            4 => Mode::Circuit,
            5 => Mode::Convoy,
            _ => return None,
        },
        teams,
    );
    if g.teams != teams {
        return None;
    }
    g.tick = r.u64()?;
    g.score = [r.u8()?, r.u8()?];
    g.winner = r.index(2)?;
    g.clock = r.quant(120.)?;
    g.countdown = r.quant(SEC)?;
    g.sudden_death = r.u8()? == 1;
    get_identity(&mut r, &mut g, slot)?;
    read_runner(&mut r, &mut g.runners[slot], g.arena.tiles.len())?;
    let n = r.u8()? as usize;
    if n > REMOTE_BUDGET || n >= g.count() {
        return None;
    }
    let mut updated = 1u128 << slot;
    for _ in 0..n {
        let j = r.index(g.count())??;
        if updated & (1u128 << j) != 0 {
            return None;
        }
        read_remote(&mut r, &mut g, j)?;
        updated |= 1u128 << j;
    }
    g.ball.pos = r.vec(POS)?;
    g.ball.vel = r.vec(POS)?;
    g.ball.holder = r.index(g.count())?;
    g.ball.previous = r.index(g.count())?;
    g.ball.charged = r.index(2)?;
    g.ball.reset = r.quant(SEC)?;
    g.arena.broken = r.u32()?;
    for t in &mut g.arena.tiles {
        let b = r.u8()?;
        if b < 128 {
            t.hp = t.hp_max() * b as f32 / 127.;
        } else {
            t.timer = (b - 128) as f32 * 9. / 127.;
            t.hp = 0.;
        }
    }
    let n = r.u8()? as usize;
    if n > 4 {
        return None;
    }
    for _ in 0..n {
        let p = r.vec(POS)?;
        let t = r.quant(SEC)?;
        let radius = r.quant(SEC)?;
        let side = r.u8()? as usize;
        if side >= 2 {
            return None;
        }
        g.impacts.push(Burst { p, t, radius, side });
    }
    let count = r.u8()?;
    if count > 4 {
        return None;
    }
    for _ in 0..count {
        let start = r.vec(POS)?;
        let end = r.vec(POS)?;
        let age = r.u8()? as f32 / 240.;
        let tag = r.u8()?;
        g.ribbons.push(crate::circuit::Ribbon {
            start,
            end,
            age,
            side: (tag & 1) as usize,
            rig: Rig::from_index(tag >> 1)?,
        });
    }
    if !r.0.len().is_multiple_of(MOTION_BYTES) {
        return None;
    }
    let mut motion = 0u128;
    while !r.0.is_empty() {
        let code = r.u8()?;
        let id = (code & 127) as usize;
        let bit = 1u128 << id;
        if id >= g.count() || (updated | motion) & bit != 0 {
            return None;
        }
        let p = &mut g.runners[id];
        p.p = r.vec(POS)?;
        p.v = Vec3::new(
            r.u8()? as i8 as f32,
            r.u8()? as i8 as f32,
            r.u8()? as i8 as f32,
        ) * 0.5;
        p.down = if code & 128 != 0 { crate::sim::DT } else { 0. };
        motion |= bit;
    }
    Some(Snapshot {
        motion,
        session,
        tick,
        slot,
        ack,
        echoed,
        peers,
        waiting,
        updated,
        game: g,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Teams;
    #[test]
    fn a_lost_motion_record_never_becomes_a_position_baseline() {
        let mut g = Match::with_teams(Mode::Break, Teams::new(64).unwrap());
        let mut ledger = Ledger::default();
        let key = [23u8; 32];
        let header = |n| Header {
            tick: n * super::super::SNAP_INTERVAL,
            session: 7,
            slot: 0,
            ack: 0,
            echoed: 0,
            peers: u128::MAX,
            waiting: false,
        };
        let a = interests(&g, header(1));
        let b = interests(&g, header(2));
        let c = interests(&g, header(3));
        let id = *a.iter().find(|x| !b.contains(x) && !c.contains(x)).unwrap();
        let first = pack_snapshot(&g, header(1), &key, &mut ledger);
        let mut partial = first[..first.len() - TAG].to_vec();
        partial.push(1);
        assert!(unpack_snapshot(&W(partial).sign(&key), &key).is_none());
        let mut duplicate = first[..first.len() - TAG].to_vec();
        duplicate.extend([0; MOTION_BYTES]);
        assert!(unpack_snapshot(&W(duplicate).sign(&key), &key).is_none());
        g.runners[id].p.x += 1.;
        let second = pack_snapshot(&g, header(2), &key, &mut ledger);
        assert_ne!(
            unpack_snapshot(&second, &key).unwrap().motion & (1u128 << id),
            0
        );
        g.runners[id].p.x += 2.;
        g.runners[id].down = 0.5;
        let third = pack_snapshot(&g, header(3), &key, &mut ledger);
        let standalone = unpack_snapshot(&third, &key).unwrap();
        assert_ne!(standalone.motion & (1u128 << id), 0);
        assert!(!standalone.game.active(id));
        assert!(standalone.game.runners[id].p.distance(g.runners[id].p) < 0.005);
    }
    #[test]
    fn a_full_court_fits_with_all_tethers_and_bursts_and_eventually_visits_every_seat() {
        for mode in [Mode::Break, Mode::Convoy] {
            let mut g = Match::with_teams(mode, Teams::new(64).unwrap());
            for p in &mut g.runners {
                p.hook = Some(Hook {
                    tile: 2,
                    at: p.p + Vec3::Y,
                    length: 1.,
                    ttl: 0.25,
                });
            }
            for i in 0..9 {
                g.impacts.push(Burst {
                    p: Vec3::ZERO,
                    t: 0.12,
                    radius: 4.,
                    side: i % 2,
                });
            }
            for n in 0..8 {
                g.ribbons.push(crate::circuit::Ribbon {
                    start: Vec3::Y,
                    end: Vec3::X,
                    age: 0.02,
                    rig: Rig::Chorus,
                    side: n % 2,
                });
            }
            g.runners[127].shield = 0.;
            g.runners[127].health = 0.67;
            g.runners[0].shield = 0.8;
            g.runners[0].health = 0.3;
            g.ball.holder = Some(127);
            let key = [51u8; 32];
            let mut sampled = 0;
            let mut peak = 0;
            let mut ledger = Ledger::default();
            let mut anchors = 0;
            for n in 1..=16 {
                for (id, runner) in g.runners.iter_mut().enumerate() {
                    runner.v =
                        Vec3::new(if n % 2 == 0 { 8.25 } else { -8.25 }, id as f32 / 4., -7.9);
                }
                let header = Header {
                    session: 1,
                    tick: n * super::super::SNAP_INTERVAL,
                    slot: 0,
                    ack: 0,
                    echoed: 0,
                    peers: u128::MAX,
                    waiting: false,
                };
                let packet = pack_snapshot(&g, header, &key, &mut ledger);
                peak = peak.max(packet.len());
                let s = unpack_snapshot(&packet, &key).unwrap();
                assert_eq!(s.updated & s.motion, 0);
                anchors += s.motion.count_ones();
                for i in 0..g.count() {
                    if s.motion & (1u128 << i) != 0 {
                        assert!(s.game.runners[i].p.distance(g.runners[i].p) < 0.005);
                        assert!(s.game.runners[i].v.distance(g.runners[i].v) < 0.434);
                    }
                }
                sampled |= s.updated;
                assert!(s.updated & (1u128 << 127) != 0);
                assert_eq!(s.game.ball.holder, Some(127));
                assert_eq!(s.updated.count_ones(), 16);
                assert!(s.game.runners[127].p.distance(g.runners[127].p) < 0.01);
                assert_eq!(s.game.runners[0].p, g.runners[0].p);
                for i in [0, 127] {
                    assert!((s.game.runners[i].health - g.runners[i].health).abs() < 0.003);
                    assert!((s.game.runners[i].shield - g.runners[i].shield).abs() < 0.003);
                }
            }
            println!(
                "{} max sampled frame with tethers: {peak} bytes",
                mode.title()
            );
            assert!(anchors > 0);
            assert!(peak <= MAX_DGRAM && peak + MOTION_BYTES > MAX_DGRAM);
            assert_eq!(sampled, u128::MAX);
        }
    }
}
