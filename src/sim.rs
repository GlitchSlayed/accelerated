//! Fixed-step play model. All positions are in metres, Y is up, Home attacks along -Z.
use crate::format::{MAX_TEAM, Teams};
use bevy::prelude::*;

pub const HZ: f32 = 120.0;
pub const DT: f32 = 1.0 / HZ;
pub const HALF_X: f32 = 18.0;
pub const HALF_Z: f32 = 30.0;
pub const ATHLETES: usize = 2 * MAX_TEAM;
pub const GOAL_Z: f32 = 26.5;
pub const CORE: Vec3 = Vec3::new(0., 1., 0.);
pub const WIN: u8 = 5;
/// Both reservoirs are normalized independently. Contacts use shield units.
pub const HEALTH_CAPACITY: f32 = 0.30;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Break,
    Relay,
    Slipstream,
    Circuit,
    Convoy,
    Practice,
}

impl Mode {
    pub fn title(self) -> &'static str {
        match self {
            Self::Break => "ORBITBREAK",
            Self::Relay => "PHASE RELAY",
            Self::Slipstream => "SLIPSTREAM",
            Self::Circuit => "CLOSED CIRCUIT",
            Self::Convoy => "FREIGHT RELAY",
            Self::Practice => "FREE RUN",
        }
    }
    pub fn rule(self) -> &'static str {
        match self {
            Self::Break => "Carry the core into the far gate. First to five.",
            Self::Relay => "Charge the core at a side relay, then breach the far gate.",
            Self::Slipstream => "Crouch on landing and jump to chain slides. Carry to score.",
            Self::Convoy => "Pick a ride. Charge at a side relay and breach the far gate.",
            Self::Circuit => "Energy tags and Nocturne. Carry to score.",
            Self::Practice => "Solo lab. Try every movement trick, including slide hops.",
        }
    }
    pub fn hops(self) -> bool {
        matches!(self, Self::Slipstream | Self::Practice)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Rig {
    #[default]
    Pulse,
    Shear,
    Glint,
    Chorus,
    Aureole,
    Nocturne,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub wish: Vec3,
    pub aim: Vec3,
    pub jump: bool,
    pub slide: bool,
    pub grapple: bool,
    pub dash: bool,
    pub strike: bool,
    pub pass: bool,
    pub switch: bool,
    pub focus: bool,
    pub trigger: bool,
    pub slot: u8,
}

pub fn attack(team: usize) -> f32 {
    if team == 0 { -1. } else { 1. }
}
pub fn team(i: usize) -> usize {
    i & 1
}
pub fn spawn_point(i: usize) -> Vec3 {
    Teams::default().spawn(i)
}
pub fn gate(side: usize) -> Vec3 {
    Vec3::new(0., 1., attack(side) * GOAL_Z)
}
pub fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0., v.z)
}
pub fn horizontal(v: Vec3) -> Vec3 {
    flat(v).normalize_or_zero()
}

use crate::arena::{Arena, HEIGHT, R};

#[derive(Clone, Copy, Debug)]
pub struct Hook {
    pub tile: usize,
    pub at: Vec3,
    pub length: f32,
    pub ttl: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Runner {
    pub rhythm: crate::circuit::Rhythm,
    pub ride: crate::convoy::Ride,
    pub p: Vec3,
    pub v: Vec3,
    pub aim: Vec3,
    pub rig: Rig,
    pub hook: Option<Hook>,
    pub hook_cd: f32,
    pub dash_cd: f32,
    pub swing: f32,
    pub strike_cd: f32,
    pub down: f32,
    pub guard: f32,
    pub surface: Vec3,
    pub wall_time: f32,
    pub wall_running: bool,
    pub grounded: bool,
    pub can_air_jump: bool,
    pub slide_t: f32,
    pub regrab: f32,
    pub chain: u8,
    pub last_jump: f32,
    pub jump_buf: f32,
    pub coyote: f32,
    pub strafe_lock: f32,
    pub duck: bool,
    pub shield: f32,
    pub health: f32,
    pub recover: f32,
}

impl Runner {
    pub fn spawn(i: usize, teams: Teams, mode: Mode) -> Self {
        let mut runner = Self {
            p: teams.layout(mode).spawn(i),
            ..Self::new(i)
        };
        runner.reset_kit(i, mode);
        if mode == Mode::Convoy {
            // Stagger rows enough to clear a frame on the 12..16 and
            // 17..32 courts, without moving the front row or the gate.
            let step = teams.layout(mode).scale() * 0.691;
            runner.p.z -= attack(team(i)) * (i / 22) as f32 * (2.08 - step).max(0.);
            runner.ride.frame = ((i / 2) % 10) as u8;
            runner.rig = runner.ride.spec().rig;
        }
        runner
    }
    pub fn new(i: usize) -> Self {
        Self {
            rhythm: Default::default(),
            ride: Default::default(),
            p: spawn_point(i),
            v: Vec3::ZERO,
            aim: Vec3::Z * attack(team(i)),
            rig: if (i / 2) % 3 == 2 {
                Rig::Shear
            } else {
                Rig::Pulse
            },
            hook: None,
            hook_cd: 0.,
            dash_cd: 0.,
            swing: 0.,
            strike_cd: 0.,
            down: 0.,
            guard: 0.9,
            surface: Vec3::ZERO,
            wall_time: 0.,
            wall_running: false,
            grounded: true,
            can_air_jump: true,
            slide_t: 0.,
            regrab: 0.,
            chain: 0,
            last_jump: 0.,
            jump_buf: 0.,
            coyote: 0.09,
            strafe_lock: 0.,
            duck: false,
            shield: 1.,
            health: 1.,
            recover: 0.,
        }
    }
    pub fn eye(self) -> Vec3 {
        self.p + Vec3::Y * if self.duck { 0.95 } else { 1.56 }
    }
    pub fn mid(self) -> Vec3 {
        self.p + Vec3::Y * if self.duck { 0.55 } else { 0.93 }
    }
    pub fn step(&mut self, arena: &Arena, input: Input, mode: Mode, holding: bool) {
        for cd in [
            &mut self.hook_cd,
            &mut self.dash_cd,
            &mut self.swing,
            &mut self.strike_cd,
            &mut self.guard,
            &mut self.regrab,
            &mut self.jump_buf,
            &mut self.coyote,
            &mut self.strafe_lock,
            &mut self.recover,
        ] {
            *cd = (*cd - DT).max(0.);
        }
        self.last_jump += DT;
        if self.recover == 0. {
            self.shield = (self.shield + 0.32 * DT).min(1.);
        }
        if input.aim.length_squared() > 0.2 {
            self.aim = input.aim.normalize();
        }
        if mode == Mode::Convoy {
            self.drive(arena, input, holding);
            return;
        }
        self.select(input, mode, holding);
        if input.jump {
            self.jump_buf = 0.115;
        }
        let wish = horizontal(input.wish);
        let speed = flat(self.v).length();
        let slide_possible = input.slide && self.grounded && speed > 5.;
        self.duck = input.slide
            || (self.duck
                && arena.tiles.iter().any(|t| {
                    t.active()
                        && t.overlaps(
                            self.p + Vec3::Y * (HEIGHT / 2.),
                            Vec3::new(R, HEIGHT / 2., R),
                        )
                }));
        if self.grounded {
            self.can_air_jump = true;
            self.coyote = 0.095;
            self.wall_time = 0.;
            if slide_possible {
                if self.slide_t == 0. && mode.hops() && self.last_jump > 0.12 {
                    self.v += horizontal(self.v) * 1.6;
                }
                self.slide_t += DT;
                self.v *= 1. - DT * (if mode.hops() { 0.28 } else { 1.45 });
            } else {
                self.slide_t = 0.;
                self.chain = 0;
                let target = if input.slide {
                    4.6
                } else if holding {
                    10.6
                } else {
                    12.4
                };
                self.v += (wish * target - flat(self.v)).clamp_length_max(75. * DT);
            }
        } else {
            self.slide_t = 0.;
            if self.strafe_lock == 0. {
                let boost = (11. - self.v.dot(wish)).clamp(0., 27. * DT);
                self.v += wish * boost;
            }
        }
        let wall = self.surface;
        self.wall_running = !self.grounded
            && self.wall_time < 1.72
            && wall.length_squared() > 0.5
            && self.strafe_lock == 0.
            && speed > 4.5
            && wish.dot(wall) < 0.43
            && wish.length_squared() > 0.2
            && !input.slide;
        if self.wall_running {
            self.wall_time += DT;
            let tangent = (wish - wall * wish.dot(wall)).normalize_or_zero();
            self.v += tangent * (15.8 - self.v.dot(tangent)).clamp(0., 30. * DT);
            self.v.y = self.v.y.max(-1.4);
            self.v -= wall * (self.v.dot(wall) + 2.1);
            self.can_air_jump = true;
        }
        if self.jump_buf > 0. {
            if self.coyote > 0. {
                if mode.hops() && self.slide_t > 0. && self.slide_t <= 0.24 && speed > 5. {
                    self.v += horizontal(self.v) * 3.9;
                    self.chain = self.chain.saturating_add(1);
                    self.v.y = 7.2;
                } else {
                    self.v.y = 10.2;
                    self.chain = 0;
                }
                self.coyote = 0.;
                self.jump_buf = 0.;
                self.last_jump = 0.;
            } else if self.wall_running {
                self.v += wall * 12.7;
                self.v.y = 11.5;
                self.jump_buf = 0.;
                self.last_jump = 0.;
                self.strafe_lock = 0.21;
                self.wall_time = 0.;
            } else if self.can_air_jump && self.last_jump > 0.115 {
                self.v.y = 9.2;
                self.v += wish * 2.5;
                self.jump_buf = 0.;
                self.can_air_jump = false;
                self.last_jump = 0.;
            }
        }
        if input.dash && self.dash_cd == 0. {
            let d = if wish.length_squared() > 0.1 {
                wish
            } else {
                horizontal(self.aim)
            };
            self.v += d * (17. - self.v.dot(d) * 0.30);
            self.v.y = self.v.y.max(1.25);
            self.dash_cd = 2.1;
        }
        if input.grapple
            && self.hook.is_none()
            && self.hook_cd == 0.
            && let Some((tile, at)) = arena.ray(self.eye(), self.aim, 32.)
        {
            let distance = self.eye().distance(at);
            if distance > 2. {
                self.hook = Some(Hook {
                    tile,
                    at,
                    length: distance,
                    ttl: 1.75,
                });
                self.v.y = self.v.y.max(4.);
            }
        }
        if let Some(mut hook) = self.hook {
            let tether = hook.at - self.eye();
            let dist = tether.length();
            hook.ttl -= DT;
            if !input.grapple || !arena.tiles[hook.tile].active() || dist < 1.75 || hook.ttl <= 0. {
                self.hook = None;
                self.hook_cd = 1.35;
            } else {
                let n = tether / dist;
                hook.length = (hook.length - 15.5 * DT).max(2.);
                // Only tension along the tether; tangential momentum stays available for a sling.
                let tension = (dist - hook.length).max(0.) * 38.0 + 21.;
                self.v += n * (tension * DT).min((26. - self.v.dot(n)).max(0.));
                self.hook = Some(hook);
            }
        }
        self.v.y -= DT * if self.wall_running { 3.2 } else { 26. };
        let horizontal_cap = if mode.hops() { 39. } else { 31. };
        self.v =
            flat(self.v).clamp_length_max(horizontal_cap) + Vec3::Y * self.v.y.clamp(-42., 26.);
        let hy = if self.duck { 0.56 } else { HEIGHT / 2. };
        let mut center = self.p + Vec3::Y * hy;
        let contact = arena.motion(&mut center, &mut self.v, Vec3::new(R, hy, R), 0.);
        self.p = center - Vec3::Y * hy;
        self.grounded = contact.ground;
        self.surface = contact.wall;
        if self.surface == Vec3::ZERO && !self.grounded && self.strafe_lock == 0. {
            // A tiny probe avoids dropping the run when moving parallel across tile seams.
            for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                if arena.ray(center, dir, R + 0.085).is_some() {
                    self.surface = -dir;
                    break;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Core {
    pub pos: Vec3,
    pub vel: Vec3,
    pub holder: Option<usize>,
    pub charged: Option<usize>,
    pub reset: f32,
    pub previous: Option<usize>,
}
impl Default for Core {
    fn default() -> Self {
        Self {
            pos: CORE,
            vel: Vec3::ZERO,
            holder: None,
            charged: None,
            reset: 0.,
            previous: None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Burst {
    pub p: Vec3,
    pub t: f32,
    pub radius: f32,
    pub side: usize,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub scores: u16,
    pub takeaways: u16,
    pub tags: u16,
    pub passes: u16,
    pub changes: u16,
}

#[derive(Resource)]
pub struct Match {
    pub teams: Teams,
    pub mode: Mode,
    pub arena: Arena,
    pub runners: [Runner; ATHLETES],
    pub kits: [crate::equipment::Suit; ATHLETES],
    pub ball: Core,
    pub score: [u8; 2],
    pub clock: f32,
    pub tick: u64,
    pub winner: Option<usize>,
    pub countdown: f32,
    pub announcement: &'static str,
    pub announcement_left: f32,
    pub impacts: Vec<Burst>,
    pub ribbons: Vec<crate::circuit::Ribbon>,
    pub stats: [Stats; ATHLETES],
    pub hit_marker: f32,
    pub hurt_marker: f32,
    pub shake: f32,
    pub sudden_death: bool,
}
impl Match {
    pub fn new(mode: Mode) -> Self {
        Self::with_teams(mode, Teams::default())
    }
    pub fn with_teams(mode: Mode, teams: Teams) -> Self {
        let teams = if mode == Mode::Practice && !teams.siltglass() {
            Teams::default()
        } else if !teams.course().allows(mode) {
            teams.standard()
        } else {
            teams
        };
        Self {
            mode,
            teams,
            arena: Arena::field(teams.layout(mode)),
            runners: std::array::from_fn(|i| Runner::spawn(i, teams, mode)),
            kits: std::array::from_fn(crate::equipment::Suit::preset),
            ball: Core::default(),
            score: [0; 2],
            clock: 300.,
            tick: 0,
            winner: None,
            countdown: 0.,
            announcement: "",
            announcement_left: 0.,
            impacts: Vec::new(),
            ribbons: Vec::new(),
            stats: [Stats::default(); ATHLETES],
            hit_marker: 0.,
            hurt_marker: 0.,
            shake: 0.,
            sudden_death: false,
        }
    }
    pub fn announce(&mut self, text: &'static str, duration: f32) {
        self.announcement = text;
        self.announcement_left = duration;
    }
    pub fn active(&self, i: usize) -> bool {
        i < self.count() && self.runners[i].down <= 0.
    }
    pub fn count(&self) -> usize {
        if self.mode == Mode::Practice {
            1
        } else {
            self.teams.slots()
        }
    }
    pub fn gate(&self, side: usize) -> Vec3 {
        gate(side) * self.field().stretch()
    }
    pub fn relay(&self, x: f32) -> Vec3 {
        let mut p = relay_for(x) * self.field().stretch();
        if let Some(id) = self.arena.dock(x) {
            let t = self.arena.tiles[id];
            if self.teams.lantern() || self.teams.bell() {
                p.x = t.at.x;
                p.z = t.at.z;
            }
            if t.active() {
                p.y += t.at.y + t.half.y;
            }
        }
        p
    }
    pub fn marker(&self, local: usize) -> Vec3 {
        if let Some(i) = self.ball.holder
            && team(i) == team(local)
        {
            if self.mode.relay() && self.ball.charged != Some(team(local)) {
                return self.relay(self.runners[i].p.x);
            }
            return self.gate(team(local));
        }
        self.ball.pos
    }
    pub fn eject(&mut self, i: usize, vel: Vec3) {
        self.ball.pos = self.runners[i].eye();
        self.ball.vel = vel;
        self.ball.holder = None;
        self.ball.previous = Some(i);
        self.runners[i].regrab = 0.45;
        self.ball.reset = 0.;
    }
    fn respawn(&mut self, i: usize) {
        let rig = self.runners[i].rig;
        let frame = self.runners[i].ride.frame;
        self.runners[i] = Runner::spawn(i, self.teams, self.mode);
        self.runners[i].ride.frame = frame;
        self.runners[i].rig = if self.mode == Mode::Convoy {
            self.runners[i].ride.spec().rig
        } else {
            rig
        };
        // Spawn pads can be destroyed; fall back to a nearby intact deck.
        let p = self.runners[i].p;
        if self.arena.ray(p + Vec3::Y, Vec3::NEG_Y, 1.5).is_none()
            && let Some(t) = self
                .arena
                .tiles
                .iter()
                .filter(|t| t.active() && t.kind == crate::arena::Kind::Deck)
                .min_by(|a, b| {
                    a.at.distance_squared(p)
                        .total_cmp(&b.at.distance_squared(p))
                })
        {
            self.runners[i].p = flat(t.at) + Vec3::Y * 0.04;
        }
    }
    pub(crate) fn tag_out(&mut self, victim: usize) {
        if self.ball.holder == Some(victim) {
            self.eject(victim, self.runners[victim].v * 0.5 + Vec3::Y * 4.);
        }
        self.runners[victim].cancel_pulse();
        self.runners[victim].shield = 0.;
        self.runners[victim].health = 0.;
        self.runners[victim].down = if self.mode == Mode::Practice {
            0.48
        } else {
            2.35
        };
        self.runners[victim].hook = None;
        if victim == 0 {
            self.announce("OUT  /  REPRINTING", 1.6);
        }
    }
    fn score_point(&mut self, i: usize) {
        let s = team(i);
        self.score[s] += 1;
        self.stats[i].scores += 1;
        self.countdown = 2.15;
        for r in &mut self.runners {
            r.cancel_pulse();
        }
        self.announce(
            if s == 0 {
                "TIDE SCORES"
            } else {
                "EMBER SCORES"
            },
            2.,
        );
        if self.score[s] >= WIN || self.sudden_death {
            self.winner = Some(s);
        }
    }
    fn reset_play(&mut self) {
        for (i, r) in self.runners.iter_mut().enumerate() {
            let frame = r.ride.frame;
            *r = Runner::spawn(i, self.teams, self.mode);
            if self.mode == Mode::Convoy {
                r.ride.frame = frame;
                r.rig = r.ride.spec().rig;
            }
        }
        self.arena = Arena::field(self.field());
        self.ball = Core::default();
        self.impacts.clear();
        self.ribbons.clear();
    }
}
pub fn relay_for(x: f32) -> Vec3 {
    Vec3::new(if x >= 0. { 10.8 } else { -10.8 }, 1.4, 0.)
}

impl Match {
    // The chase runner, a screen and a guard use the same movement inputs as the human.
    pub fn autopilot(&self, i: usize) -> Input {
        let r = self.runners[i];
        let side = team(i);
        let attack_dir = Vec3::Z * attack(side);
        let has = self.ball.holder == Some(i);
        let support = self.ball.holder.is_some_and(|j| team(j) == side && j != i);
        let phase = self.tick as f32 * DT + i as f32 * 2.1;
        let mut destination = if has {
            if self.mode.relay() && self.ball.charged != Some(side) {
                self.relay(r.p.x)
            } else {
                self.gate(side)
            }
        } else {
            let intercept = self
                .ball
                .holder
                .map(|j| flat(self.runners[j].v) * 0.23)
                .unwrap_or_default();
            self.ball.pos + intercept
        };
        let sign = if (i / 2) % 3 == 1 { -1. } else { 1. };
        if support {
            destination += attack_dir * 6.0 + Vec3::X * (sign * 3.8);
        } else if !has
            && (i / 2) % 3 == 2
            && self.ball.holder.is_none()
            && self.ball.pos.z.abs() < 6.5
        {
            destination += Vec3::X * 4. * attack(side) - attack_dir * 5.;
        } else if !has && (i / 2) % 3 == 1 && self.ball.holder.is_some() {
            destination -= attack_dir * 2.;
        }
        // Only the first pairs chase directly. Wing pairs fan out along the
        // current line of play; the remainder cover rotating sectors of the court.
        let rank = i / 2;
        if !has && rank >= 3 {
            let k = self.field().scale();
            let lane = if rank.is_multiple_of(2) { -1. } else { 1. };
            let reach = 7.5 + ((rank * 11) % 8) as f32;
            let sector = lane * reach * k;
            let stage = if rank < 7 {
                (rank as f32 - 4.) * 6.
            } else {
                (((rank * 7) % 13) as f32 - 6.) * 3.4 * k
            };
            let track = if rank < 7 { 0.79 } else { 0.36 };
            let shuttling = Vec3::new(
                (sector * (0.71 + phase.sin() * 0.14) + 0.19 * self.ball.pos.x)
                    .clamp(-15. * k, 15. * k),
                1.,
                (stage * attack(side) + track * self.ball.pos.z + 4. * (phase * 0.69).cos())
                    .clamp(-23. * k, 23. * k),
            );
            let chance = r.p.distance_squared(self.ball.pos) < 42. && self.ball.holder.is_none();
            if !chance {
                destination = shuttling;
                if self.teams.perihelion() {
                    // Distribute the wings across all three regions. Do not
                    // stack the entire defence underneath the active pad.
                    let band = (rank / 2) % 3;
                    let trace = if support { attack(side) * 4.8 } else { 0. };
                    let chute = match band {
                        0 => 15.86,
                        1 => 5.42,
                        _ => 1.15,
                    };
                    if band != 2 || rank > 11 {
                        destination.x = lane * (chute * k + phase.sin());
                        destination.z = (stage * attack(side) + trace + 0.24 * self.ball.pos.z)
                            .clamp(-23. * k, 23. * k);
                    }
                }
            }
        }
        if self.teams.perihelion() && has {
            let k = self.teams.scale();
            let x = r.p.x / k;
            let z = r.p.z / k;
            let side_sign = if x >= 0. { 1. } else { -1. };
            let v = |x: f32, z: f32| Vec3::new(x * k, 1.4, z * k);
            let route =
                if (rank + self.score[0] as usize + self.score[1] as usize).is_multiple_of(3) {
                    0.
                } else if (rank + self.score[0] as usize + self.score[1] as usize) % 3 == 1 {
                    attack(side)
                } else {
                    -attack(side)
                };
            if self.ball.charged != Some(side) {
                let below = r.p.y < 2.9;
                if x.abs() < 7.18 {
                    // A lateral transfer leads to the lower nose of a side
                    // ramp. A charged escort returns over one of the bridges.
                    let gate = if z.abs() > 4.0 {
                        z.signum()
                    } else if x.abs() < 1.6 {
                        route
                    } else {
                        0.
                    };
                    if gate != 0. {
                        if x * gate < 1.48 && (z - 11.4 * gate).abs() > 0.96 {
                            destination = v(gate * 0.58, gate * 11.4);
                        } else if x * gate < 6.96 {
                            destination = v(gate * 9.55, gate * 11.4);
                        }
                    } else if x.abs() < 1.64 && z.abs() > 1.02 {
                        destination = v(0., 0.);
                    } else if z.abs() > 1.7 && below {
                        destination = v(side_sign * 0.55, 0.);
                    }
                } else if below && destination.y > 5. && z.abs() < 7.57 {
                    // Below a live deck: commit to leaving the undercroft
                    // before climbing. The transverse route is not a wall.
                    destination = v(side_sign * 5.65, z.signum() * 4.8);
                }
            } else if x.abs() > 7.15 && z * attack(side) < 14.8 {
                // Run the outside shoulder of the elevated launch. Leave the
                // flank only after the next set of trench ribs is behind us.
                destination = v(side_sign * 13.71, attack(side) * 16.8);
            } else if x.abs() > 3.25 && z * attack(side) < 11.8 && r.p.y < 3.95 {
                destination = v(side_sign * 5.6, attack(side) * 13.35);
            }
        }
        if self.teams.bell() {
            let k = self.teams.scale();
            let x = r.p.x / k;
            let z = r.p.z / k;
            let v = |x: f32, z: f32| Vec3::new(x * k, 1., z * k);
            let end = z.signum();
            let wing = if x.abs() < 0.32 {
                attack(side)
            } else {
                x.signum()
            };
            // Direct arrivals head for the concourse. A rotating group
            // takes the longer, high return rather than crowding one entry.
            if z.abs() > 19.13 && x * end > 0.94 && x * end < 9.8 && destination.z * end < 18.9 * k
            {
                destination = if rank >= 3 && !has {
                    v(end * 11.97, end * 27.86)
                } else {
                    v(-0.21 * end, 21.32 * end)
                };
            } else if has && self.mode.relay() && self.ball.charged != Some(side) {
                let pad = self.relay(wing);
                if r.p.y > 3.79 || pad.y < 2. || (x.abs() > 1.16 && z.abs() < 1.66) {
                    destination = pad;
                } else if x.abs() > 9.55 && z.abs() < 2.8 {
                    destination = v(wing * 9.9, end * 4.77);
                } else if x.abs() > 2. && z.abs() < 2.5 {
                    destination = v(wing * 2.2, end * 3.61);
                } else {
                    destination = v(wing * 0.64, 0.);
                }
            } else if has {
                if z * attack(side) < 17. && x.abs() > 2. {
                    destination = v(-attack(side) * 2.9, attack(side) * 17.6);
                }
            } else if rank >= 3 && r.p.y > 3.8 {
                destination = self.relay(wing);
            } else if rank >= 3 && x * end > 9.68 && z.abs() > 17.2 {
                destination = if x.abs() < 10.12 && z.abs() < 26.34 {
                    v(9.98 * end, 27.42 * end)
                } else if x.abs() < 11.56 && z.abs() >= 26.12 {
                    v(12.45 * end, 26.85 * end)
                } else {
                    v(12.4 * end, 14.1 * end)
                };
            } else if rank < 2 && z.abs() > 9.4 && destination.z * end < 8. * k {
                destination = v(0., 0.);
            }
        }
        if self.teams.lantern() {
            let k = self.teams.scale();
            let here = r.p / k;
            let sign = if here.x.abs() < 0.4 {
                attack(side)
            } else {
                here.x.signum()
            };
            let x = here.x * sign;
            let z = here.z * sign;
            let v = |x: f32, z: f32| Vec3::new(sign * x * k, 1., sign * z * k);

            // Two points pressure the concourse. The remaining pairs take
            // opposite gates onto the high line instead of sending the whole
            // roster through one doorway and into an unclaimed core.
            if rank >= 2 && !has && self.ball.holder.is_none() && self.ball.pos.z.abs() < 9. * k {
                let high = if rank.is_multiple_of(2) {
                    attack(side)
                } else {
                    -attack(side)
                };
                let end = -attack(side);
                if here.z.abs() > 19.3 {
                    destination = Vec3::new(high * 0.8 * k, 1., end * 18. * k);
                } else if here.z * end > 10.6 && (here.x - high * 9.8).abs() > 1.8 {
                    destination = Vec3::new(high * 9.8 * k, 1., end * 19.08 * k);
                } else {
                    destination = self.relay(high) + Vec3::Z * end * (rank % 3) as f32 * 1.3;
                }
            }
            // Respect the screened exits instead of driving through a back wall.
            if z.abs() > 19.3 && x > 2.25 && destination.z * here.z.signum() < 19. * k {
                destination = v(1.75, z.signum() * 22.);
            } else if has && self.mode.relay() && self.ball.charged != Some(side) {
                if r.p.y >= 3.85 || self.relay(sign).y < 2. {
                    destination = self.relay(sign);
                } else if x > 6.6 && (z < -8.8 || z > 17.85 || r.p.y > 0.24) {
                    destination = v(9.8, 4.5);
                } else if x > 5.9 {
                    let approach = if z < 4.5 { -11.1 } else { 19.12 };
                    destination = if !(7.56..=12.02).contains(&x) && (z - approach).abs() > 0.58 {
                        v(6.42, approach)
                    } else {
                        v(9.8, approach)
                    };
                } else if x > 1.05 && z > 0.17 && r.p.y > 0.21 {
                    destination = v(3.18, 8.45);
                } else if z > 0.65 || x > 5.3 {
                    destination = v(if x > 5.3 { 5.9 } else { 0.64 }, -0.52);
                } else if x < 1.8 {
                    destination = v(3.18, 0.31);
                } else {
                    destination = v(3.18, 8.52);
                }
            } else if has && z * sign * attack(side) < 18.85 && x > 2.72 {
                destination = v(1.18, attack(side) * sign * 18.67);
            } else if !has
                && rank < 2
                && z.abs() > 11.1
                && destination.z * z.signum() * sign < 9. * k
                && x < 5.8
            {
                destination = v(0., 0.);
            }
        }
        if self.teams.siltglass() {
            // Keep the short and long lines distinct until the last baffle.
            // A carrier returning through the spillway goes around the lip
            // before turning back to the gate, not through a solid shutter.
            let k = self.teams.scale();
            let end = r.p.z.signum();
            let depth = r.p.z.abs() / k;
            let across = r.p.x * end / k;
            let goal = destination.z * end / k;
            let v = |x: f32, z: f32| Vec3::new(end * x * k, 1., end * z * k);
            let outside = across < 0.;
            let line = if outside { -8.76 } else { 5.45 };
            if depth > 17.65 && goal < 17. {
                destination = if across.abs() < 4.93 {
                    v(line, 20.64)
                } else {
                    v(line, 10.3)
                };
            } else if depth > 9. && goal < 6. {
                destination = if outside {
                    v(-8.9, 5.37)
                } else {
                    v(4.93, 4.03)
                };
            } else if goal > 20. && (4.15..19.87).contains(&depth) {
                destination = if depth < 11.95 {
                    v(line, 14.4)
                } else {
                    v(line, 21.18)
                };
            }
        }
        if self.teams.ravel() {
            // Exit each tunnel on its own ramp. The two inside runners cut
            // toward the open diamond while the wings keep the high lane.
            let k = self.teams.scale();
            let end = r.p.z.signum();
            let x = r.p.x.signum();
            let z = r.p.z.abs() / k;
            if z > 18.5 && r.p.x.abs() > 8. * k && destination.z * end < 12. * k {
                let lane = if rank < 2 { 10.1 } else { 13.8 };
                destination = Vec3::new(x * lane * k, 3., end * 15.85 * k);
            } else if has && r.p.x.abs() < 7.1 * k && z < 12. && r.p.y < 2.1 {
                // Underpass: don't weave straight into the flank ramp.
                destination.x = 0.;
            }
        }
        // Reserve a doorway until the entire body clears the shutter. A
        // direct ray through the gate is deliberately blocked on Fusebox.
        if self.teams.fusebox() {
            let k = self.teams.scale();
            let z = r.p.z / k;
            let goal = destination.z / k;
            for sign in [-1., 1.] {
                let from = z * sign;
                let to = goal * sign;
                let toward = if from > 13.0 && to < 13.0 {
                    -1.
                } else if from < 19.0 && to > 19.0 && from > 6.0 {
                    1.
                } else {
                    continue;
                };
                let lane = if r.p.x.abs() > k * 2. {
                    r.p.x.signum()
                } else {
                    attack(side) * if rank == 0 { -1. } else { 1. }
                };
                let exit = if r.p.x.abs() < 8.1 * k {
                    16. - toward * 2.6
                } else {
                    16. + toward * 4.0
                };
                destination = Vec3::new(lane * 9.55 * k, 1., sign * exit * k);
                break;
            }
        }
        let nearest = (0..self.count())
            .filter(|j| self.active(*j) && team(*j) != side)
            .min_by(|a, b| {
                r.p.distance_squared(self.runners[*a].p)
                    .total_cmp(&r.p.distance_squared(self.runners[*b].p))
            });
        let rival = nearest
            .map(|j| self.runners[j].mid() - r.mid())
            .unwrap_or(Vec3::splat(90.));
        let dist = rival.length();
        let mut to = flat(destination - r.p);
        // A moving carrier weaves across a pursuer's approach rather than running straight.
        if self.mode == Mode::Convoy && has {
            // Set up the turn before reaching a ring, rather than orbiting a
            // point that the forward-only drive cannot immediately face.
            let closing = flat(r.v);
            let lead = (closing.length() / r.ride.spec().response * 0.45).min(0.36);
            if to.length() > 2.8 {
                to -= closing * lead;
            }
        } else if has
            && dist < 6.
            && to.length() > 5.
            && !self.teams.perihelion()
            && !self.teams.lantern()
            && !self.teams.bell()
        {
            to.x += phase.sin().signum() * to.length() * 0.34;
        }
        let drive = self.mode == Mode::Convoy;
        let aircraft = drive && r.ride.spec().drive == crate::convoy::Drive::Air;
        let collect = aircraft && self.ball.holder.is_none() && to.length() < 12.;
        let wish = if drive && has && !aircraft {
            self.freight_line(&r, to)
        } else {
            horizontal(to)
        };
        let mut aim = if dist < 4.6 && !has {
            rival.normalize_or_zero()
        } else {
            wish
        };
        let obstacle = self.arena.ray(r.mid(), wish, 2.1).is_some();
        let ledge = self
            .arena
            .ray(r.p + wish * 2.0 + Vec3::Y, Vec3::NEG_Y, 1.45)
            .is_none();
        let hopping = self.mode == Mode::Slipstream && flat(r.v).length() > 7. && to.length() > 5.;
        let jump = (r.grounded && (obstacle || ledge || hopping || (has && dist < 3.7)))
            || (r.wall_running && r.wall_time > 0.32)
            || (!r.grounded && r.can_air_jump && r.v.y < -1. && (obstacle || r.p.y < -0.25));
        // Mirror the launch cadence across the two lift shutters. The second
        // seat takes the other door instead of following the first runner.
        let phase_slot = if self.teams.course() != crate::format::Course::Standard {
            rank
        } else {
            i
        };
        let dash = r.dash_cd == 0.
            && to.length() > 7.
            && (has || (self.tick + 47 * phase_slot as u64) % 257 == 31);
        let transfer = (self.teams.perihelion() || self.teams.lantern() || self.teams.bell())
            && has
            && !drive
            && self.ball.charged == Some(side);
        let jump =
            jump || (transfer && r.grounded && dist < 7.8 && dist > 3.6 && r.v.length() > 7.);
        let grapple = !transfer
            && (r.hook.is_some()
                || (to.length() > 12.
                    && !r.grounded
                    && r.p.y < 3.
                    && r.hook_cd == 0.
                    && (self.tick + i as u64 * 9).is_multiple_of(97)));
        if grapple && r.hook.is_none() {
            aim = (wish + Vec3::Y * 0.21).normalize_or_zero();
        }
        // Drivers alternate steering and tracking a rival. A perfectly aligned
        // shot from every bot on every tick leaves no room to play the relay.
        let in_arc = if self.mode == Mode::Convoy {
            // A driver checks the forward court rather than instantly
            // snapping to a passing opponent while moving the other way.
            let forward = horizontal(r.v).lerp(wish, 0.4);
            let interval = if rank < 3 { 182 } else { 247 };
            dist < 18.
                && (dist < 4.0 || forward.dot(horizontal(rival)) > 0.58)
                && (self.tick + i as u64 * 37) % interval < 47
        } else if self.teams.bell() {
            // On the drum, overlapping sightlines would let all 48 bots
            // instantly react to the same crossing. Stagger attention:
            // the low escorts prize possession, the high group looks up
            // from its assigned route for only part of each rotation.
            let follows = horizontal(rival).dot(wish) > 0.21 || dist < 4.8;
            let interval = if rank < 3 { 278 } else { 211 };
            let focus = (self.tick + 47 * i as u64) % interval;
            let crossing = if rank < 3 { 36 } else { 57 };
            follows && focus < crossing && dist < 24.
        } else {
            dist < 32.
        };
        // Wide port patrols need time to turn toward an approaching
        // runner. They no longer react to a full 360 degrees every step.
        let engaged = !(self.teams.perihelion() || self.teams.lantern() || self.teams.bell())
            || drive
            || (horizontal(rival).dot(horizontal(r.v)) > 0.08
                && (self.tick + 43 * i as u64) % 91 < 43)
            || (self.tick + 53 * i as u64) % 128 < 14;
        // Only contest possession inside the concourse. Blind strikes
        // at a loose core would bounce it out of the atrium before a pickup.
        let engaged = engaged
            && ((!self.teams.lantern() && !self.teams.bell())
                || self.ball.holder.is_some()
                || self.ball.pos.distance_squared(r.p) > 81.);
        let tag = r.rig.emitter() && !has && in_arc && self.arena.clear(r.eye(), r.mid() + rival);
        if tag {
            aim = (r.mid() + rival - r.eye() + Vec3::Y * phase.sin() * 0.61).normalize_or_zero();
        }
        let mut pass = false;
        if has
            && (!self.mode.relay() || self.ball.charged == Some(side))
            && self.teams.size() > 3
            && ((self.mode != Mode::Convoy
                && !self.teams.perihelion()
                && !self.teams.lantern()
                && !self.teams.bell())
                || r.shield < 0.28)
            && dist < 5.3
            && (self.tick + i as u64).is_multiple_of(7)
        {
            // Lead a teammate in an open lane. A throw still needs a live catch.
            let receiver = self
                .runners
                .iter()
                .enumerate()
                .take(self.count())
                .filter(|(j, p)| *j != i && team(*j) == side && p.down <= 0.)
                .map(|(_, p)| p.mid() - r.eye() + p.v * 0.18)
                .filter(|d| d.dot(attack_dir) > 4. && d.length_squared() < 225.)
                .max_by(|a, b| a.dot(attack_dir).total_cmp(&b.dot(attack_dir)));
            if let Some(d) = receiver
                && self.arena.ray(r.eye(), d.normalize(), d.length()).is_none()
            {
                pass = true;
                aim = (d + Vec3::Y * 0.82).normalize();
            }
        }
        Input {
            wish,
            aim,
            jump: if aircraft {
                !collect && (has || obstacle || ledge || r.p.y < 1.15)
            } else {
                jump
            },
            slide: hopping || collect,
            pass,
            focus: self.mode == Mode::Convoy
                && !has
                && r.dash_cd == 0.
                && (r.ride.frame == 5 && self.ball.pos.distance(self.relay(r.p.x)) < 6.
                    || r.ride.frame == 9 && r.ride.lost != 0),
            grapple: grapple && self.mode != Mode::Convoy,
            dash,
            strike: !has
                && (tag
                    || (dist < 3.5 && engaged && ((!drive && !self.teams.bell()) || in_arc))
                    || (obstacle
                        && !self.teams.perihelion()
                        && !self.teams.lantern()
                        && !self.teams.bell()
                        && r.v.length() < 2.
                        && (!drive || r.ride.frame != 4))),
            ..Default::default()
        }
    }
    pub fn tick_play(&mut self, local: Option<Input>) {
        let mut slots = [None; ATHLETES];
        slots[0] = local;
        self.tick_inputs(slots);
    }
    pub fn tick_inputs(&mut self, slots: [Option<Input>; ATHLETES]) {
        if self.winner.is_some() {
            return;
        }
        self.tick += 1;
        for t in [
            &mut self.hit_marker,
            &mut self.hurt_marker,
            &mut self.shake,
            &mut self.announcement_left,
        ] {
            *t = (*t - DT).max(0.);
        }
        for ribbon in &mut self.ribbons {
            ribbon.age += DT;
        }
        self.ribbons.retain(|b| b.age < 0.095);
        for burst in &mut self.impacts {
            burst.t += DT;
        }
        self.impacts.retain(|b| b.t < 0.36);
        if self.countdown > 0. {
            self.countdown = (self.countdown - DT).max(0.);
            if self.countdown == 0. {
                self.reset_play();
            }
            return;
        }
        if !self.sudden_death && self.mode != Mode::Practice {
            self.clock = (self.clock - DT).max(0.);
            if self.clock == 0. {
                if self.score[0] != self.score[1] {
                    for r in &mut self.runners {
                        r.cancel_pulse();
                    }
                    self.winner = Some(usize::from(self.score[1] > self.score[0]));
                    return;
                }
                self.sudden_death = true;
                self.announce("OVERTIME  /  NEXT GATE WINS", 2.);
            }
        }
        let mut occupied = [Vec3::ZERO; ATHLETES + 1];
        for (i, slot) in occupied.iter_mut().enumerate().take(self.count()) {
            *slot = self.runners[i].mid();
        }
        occupied[self.count()] = self.ball.pos;
        self.arena.update(&occupied[..=self.count()]);
        let mut inputs = [Input::default(); ATHLETES];
        for (i, input) in inputs.iter_mut().enumerate().take(self.count()) {
            if !self.active(i) {
                continue;
            }
            *input = slots[i].unwrap_or_else(|| self.autopilot(i));
        }
        let count = self.count();
        let field = self.field();
        if self.mode == Mode::Convoy {
            self.crew(&inputs);
        }
        // With mirrored routes, simultaneous contact on the first circuit
        // often lands on exactly the same tick. Alternate first-seat priority
        // after every point, independently of which side scored.
        let first = if self.teams.course() != crate::format::Course::Standard {
            (self.score[0] + self.score[1]) as usize % count
        } else {
            0
        };
        for seat in 0..count {
            let i = if seat + first >= count {
                seat + first - count
            } else {
                seat + first
            };
            let input = inputs[i];
            if self.runners[i].down > 0. {
                self.runners[i].down -= DT;
                if self.runners[i].down <= 0. {
                    self.respawn(i);
                }
                continue;
            }
            let holding = self.ball.holder == Some(i);
            if self.mode == Mode::Convoy {
                if (input.slot > 0 || input.switch)
                    && !self.runners[..count]
                        .iter()
                        .any(|p| p.ride.driver == Some(i))
                {
                    self.runners[i].select_frame(i, self.teams, input, holding);
                }
                if input.focus {
                    self.service(i);
                }
            }
            let r = &mut self.runners[i];
            let v0 = r.v;
            r.step(&self.arena, input, self.mode, holding);
            if field.outside(r.p) {
                self.tag_out(i);
                continue;
            }
            if r.grounded && v0.y < -22. {
                let n = self.arena.fracture(r.p, 2.0, 1.5, team(i));
                self.stats[i].changes += n as u16;
                self.impacts.push(Burst {
                    p: r.p,
                    t: 0.,
                    radius: 2.0,
                    side: team(i),
                });
            }
            if self.mode == Mode::Convoy {
                self.bump(i, v0);
            }
            let r = &mut self.runners[i];
            let cue = r.cue(input, self.mode, holding);
            if holding && (input.pass || input.strike) {
                let launch = r.aim * 26.0 + Vec3::Y * 2.9 + r.v * 0.6;
                self.eject(i, launch);
                if i == 0 {
                    self.announce("CORE RELEASED", 0.6);
                }
            } else if cue {
                if r.rig == Rig::Pulse {
                    self.strike(i)
                } else {
                    self.play_cue(i)
                }
            } else if !holding && input.strike && r.strike_cd <= 0. && r.rig == Rig::Shear {
                self.strike(i);
            }
        }
        if self.mode == Mode::Convoy {
            self.vehicle_contacts();
        }
        self.mount_crew();
        self.update_core();
    }
    fn strike(&mut self, i: usize) {
        let r = self.runners[i];
        let pulse = r.rig == Rig::Pulse;
        let reach = if pulse { 2.45 } else { 3.95 };
        let at = self
            .arena
            .ray(r.mid(), r.aim, reach)
            .map(|(_, p)| p)
            .unwrap_or(r.mid() + r.aim * reach);
        let radius = if pulse {
            crate::circuit::PULSE_RADIUS
        } else {
            1.95
        };
        if !pulse {
            self.runners[i].swing = 0.28;
            self.runners[i].strike_cd = 0.49;
            self.runners[i].v += r.aim * 8.9;
        } else if r.aim.y < -0.32 {
            self.runners[i].v.y = self.runners[i].v.y.max(10.0);
        }
        let broken = self
            .arena
            .fracture(at, radius, if pulse { 1.72 } else { 1.05 }, team(i));
        self.stats[i].changes += broken as u16;
        self.impacts.push(Burst {
            p: at,
            t: 0.,
            radius,
            side: team(i),
        });
        if i == 0 {
            self.shake = if pulse { 0.15 } else { 0.09 };
        }
        for j in 0..self.count() {
            if !self.active(j) || team(j) == team(i) {
                continue;
            }
            let target = self.runners[j];
            let d = target.mid() - r.mid();
            let facing = r.aim.dot(d.normalize_or_zero());
            let hits = if pulse {
                at.distance(target.mid()) < radius && facing > -0.18
            } else {
                d.length() < reach + 0.44 && facing > 0.75
            };
            if target.guard > 0. || !hits || !self.arena.clear(r.mid(), target.mid()) {
                continue;
            }
            let kick = horizontal(d) * if pulse { 17. } else { 7. }
                + Vec3::Y * if pulse { 8. } else { 4.8 };
            self.runners[j].strafe_lock = 0.19;
            self.contact(i, j, if pulse { 0.75 } else { 0.65 }, kick, true);
        }
        if self.ball.holder.is_none()
            && self.ball.pos.distance(at) < radius
            && self.arena.clear(r.mid(), self.ball.pos)
        {
            self.ball.vel = r.aim * if pulse { 28. } else { 17. } + Vec3::Y * 6.;
            self.ball.previous = Some(i);
            self.ball.reset = 0.;
            self.runners[i].regrab = 0.27;
        }
    }
    fn update_core(&mut self) {
        if self.ball.holder.is_none() {
            self.ball.vel.y -= 19. * DT;
            let contact = self.arena.motion(
                &mut self.ball.pos,
                &mut self.ball.vel,
                Vec3::splat(0.415),
                0.58,
            );
            if contact.ground {
                self.ball.vel *= 0.96;
                if self.ball.vel.y < 0.24 {
                    self.ball.vel.y = 0.;
                }
            }
            self.ball.reset += DT;
            if self.field().outside(self.ball.pos) || self.ball.reset > 14. {
                self.ball = Core::default();
                self.announce("CORE RESET", 0.85);
            }
            let offset = (self.tick as usize / 47) % self.count();
            let closest = (0..self.count())
                .map(|x| (x + offset) % self.count())
                .filter(|&i| self.active(i) && self.runners[i].regrab <= 0.)
                .filter(|&i| {
                    self.runners[i].mid().distance_squared(self.ball.pos) < 1.46 * 1.46
                        && self.arena.clear(self.runners[i].mid(), self.ball.pos)
                })
                .min_by(|&a, &b| {
                    self.runners[a]
                        .mid()
                        .distance_squared(self.ball.pos)
                        .total_cmp(&self.runners[b].mid().distance_squared(self.ball.pos))
                });
            if let Some(i) = closest {
                if self.ball.charged != Some(team(i)) {
                    self.ball.charged = None;
                }
                if let Some(old) = self.ball.previous
                    && old != i
                    && team(old) == team(i)
                {
                    self.stats[old].passes += 1;
                }
                self.ball.holder = Some(i);
                if i == 0 {
                    self.announce("CARRYING  /  LMB TO PASS", 1.05);
                }
            }
        }
        if let Some(i) = self.ball.holder {
            let runner = self.runners[i];
            self.ball.pos = runner.mid() + Vec3::Y * 0.24 + runner.aim * 0.55;
            self.ball.vel = runner.v;
            let side = team(i);
            if self.mode.relay() && self.ball.charged != Some(side) {
                if runner.mid().distance(self.relay(runner.p.x)) < 3.25 {
                    self.ball.charged = Some(side);
                    self.announce(
                        if side == 0 {
                            "TIDE CHARGED"
                        } else {
                            "EMBER CHARGED"
                        },
                        1.0,
                    );
                }
                return;
            }
            let delta = (runner.mid() - self.gate(side)).abs();
            if delta.x < 5.5 * self.field().scale()
                && delta.y < 4.5
                && delta.z < 1.8
                && runner.p.y >= -0.1
            {
                self.score_point(i);
            }
        }
    }
}
