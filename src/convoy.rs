//! Freight Relay. Each crewed mount belongs to a seat, not an unbounded list
//! of extra network entities. A boarded passenger's original vehicle is stowed.
use crate::arena::Arena;
use crate::format::Teams;
use crate::sim::{
    ATHLETES, Burst, DT, Input, Match, Mode, Rig, Runner, attack, flat, horizontal, team,
};
use bevy::prelude::*;

// The hull against the arena and the round footprint for driver contacts
// are deliberately independent of the number of visible modules.
const HULL: Vec3 = Vec3::new(0.88, 0.60, 0.97);
const DIAMETER: f32 = 2. * HULL.x;
/// The radius also distinguishes this cosmetic cue in ORB7 snapshots.
pub const SCRAPE_RADIUS: f32 = 0.79;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    Track,
    Skate,
    Air,
}
pub struct Frame {
    pub name: &'static str,
    pub role: &'static str,
    pub maker: &'static str,
    pub story: &'static str,
    pub drive: Drive,
    pub speed: f32,
    pub response: f32,
    pub capacity: f32,
    pub crew: bool,
    pub rig: Rig,
}
pub const FLEET: [Frame; 10] = [
    Frame {
        name: "NEEDLE",
        role: "Solo scout",
        maker: "Quiet Hours",
        story: "One dispatch rider slipped under a sealed station door.",
        drive: Drive::Track,
        speed: 29.,
        response: 63.,
        capacity: 0.89,
        crew: false,
        rig: Rig::Glint,
    },
    Frame {
        name: "BELL CART",
        role: "Crew runner",
        maker: "Harbor Nine",
        story: "Two bell-ringers rode opposite shifts on this yard cab.",
        drive: Drive::Track,
        speed: 22.,
        response: 56.,
        capacity: 1.26,
        crew: true,
        rig: Rig::Chorus,
    },
    Frame {
        name: "TURNPIKE",
        role: "Crew transport",
        maker: "Dawn Union",
        story: "Its open deck carried the first relief shift to the gap.",
        drive: Drive::Track,
        speed: 21.,
        response: 48.,
        capacity: 1.41,
        crew: true,
        rig: Rig::Glint,
    },
    Frame {
        name: "MISTRAL",
        role: "Side skate",
        maker: "East Loom",
        story: "Dock-side skaters built a ferry that could cross the wind.",
        drive: Drive::Skate,
        speed: 24.,
        response: 106.,
        capacity: 0.99,
        crew: false,
        rig: Rig::Chorus,
    },
    Frame {
        name: "BEDROCK",
        role: "Heavy breaker",
        maker: "Kiln Four",
        story: "The furnace bridge sent its cast-iron mascot into the league.",
        drive: Drive::Track,
        speed: 15.,
        response: 39.,
        capacity: 2.5,
        crew: false,
        rig: Rig::Pulse,
    },
    Frame {
        name: "VESPER",
        role: "Relay support",
        maker: "Sign Office",
        story: "Pilgrims followed the violet echoes to a working substation.",
        drive: Drive::Skate,
        speed: 17.,
        response: 58.,
        capacity: 1.44,
        crew: false,
        rig: Rig::Aureole,
    },
    Frame {
        name: "LARK",
        role: "Interceptor",
        maker: "Quiet Hours",
        story: "A messenger danced through the morning tram cables overhead.",
        drive: Drive::Air,
        speed: 27.,
        response: 75.,
        capacity: 0.86,
        crew: false,
        rig: Rig::Glint,
    },
    Frame {
        name: "HARBOR",
        role: "Air transport",
        maker: "Harbor Nine",
        story: "Passengers slept between this ferry's two luminous arches.",
        drive: Drive::Air,
        speed: 18.,
        response: 46.,
        capacity: 1.71,
        crew: true,
        rig: Rig::Chorus,
    },
    Frame {
        name: "CINDER",
        role: "Heavy air",
        maker: "Kiln Four",
        story: "The casting crew lit a furnace door and flew it over the stands.",
        drive: Drive::Air,
        speed: 16.,
        response: 42.,
        capacity: 1.58,
        crew: true,
        rig: Rig::Aureole,
    },
    Frame {
        name: "WEAVER",
        role: "Repair tender",
        maker: "East Loom",
        story: "A fabric tram still carries the last spare strip of the ring.",
        drive: Drive::Skate,
        speed: 19.,
        response: 63.,
        capacity: 1.20,
        crew: false,
        rig: Rig::Glint,
    },
];
#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub struct Ride {
    pub frame: u8,
    pub lost: u8,
    pub driver: Option<usize>,
}
impl Ride {
    pub fn spec(self) -> &'static Frame {
        &FLEET[self.frame as usize]
    }
    pub fn pack(self) -> u8 {
        self.frame | self.lost << 4
    }
    pub fn unpack(byte: u8, driver: Option<usize>) -> Option<Self> {
        let frame = byte & 15;
        if frame as usize >= FLEET.len() {
            return None;
        }
        Some(Self {
            frame,
            lost: byte >> 4,
            driver,
        })
    }
    pub fn detach(&mut self, shield: f32) {
        self.lost |= if shield < 0.16 {
            15
        } else if shield < 0.34 {
            7
        } else if shield < 0.56 {
            3
        } else if shield < 0.78 {
            1
        } else {
            0
        };
    }
}

impl Teams {
    pub fn layout(self, mode: Mode) -> Self {
        if mode == Mode::Convoy && self.size() < 9 {
            Self::new(9).unwrap()
        } else {
            self
        }
    }
}
impl Mode {
    pub fn relay(self) -> bool {
        matches!(self, Self::Relay | Self::Convoy)
    }
}
impl Runner {
    pub fn bay(&self, i: usize, teams: Teams) -> bool {
        self.p.z * -attack(team(i)) > 18.7 * teams.layout(Mode::Convoy).scale()
            && self.p.y < 1.3
            && flat(self.v).length() < 3.8
    }
    pub fn select_frame(&mut self, i: usize, teams: Teams, input: Input, holding: bool) {
        if holding
            || self.rhythm.wind != 0
            || self.rhythm.beats != 0
            || self.ride.driver.is_some()
            || self.ride.lost != 0
            || !self.bay(i, teams)
        {
            return;
        }
        let next = if input.slot > 0 && input.slot <= 10 {
            input.slot - 1
        } else if input.switch {
            (self.ride.frame + 1) % 10
        } else {
            return;
        };
        if next != self.ride.frame {
            self.swing = 0.;
            self.ride.frame = next;
            self.rig = self.ride.spec().rig;
            self.strike_cd = self.strike_cd.max(0.25);
            self.rhythm.wind = 0;
            self.rhythm.beats = 0;
        }
    }
    pub fn drive(&mut self, arena: &Arena, input: Input, holding: bool) {
        if self.ride.driver.is_some() {
            return;
        }
        let spec = self.ride.spec();
        let wish = horizontal(input.wish);
        let forward = horizontal(self.aim);
        let thrust = if spec.drive == Drive::Track {
            wish.lerp(forward * wish.dot(forward), 0.56)
        } else {
            wish
        };
        let mut target = thrust * spec.speed;
        if holding {
            target *= 0.82;
        }
        if self.ride.lost & 1 != 0 {
            target *= 0.88;
        }
        let agility = if self.ride.lost & 2 != 0 { 0.67 } else { 1. };
        if input.dash && self.dash_cd <= 0. && self.ride.lost & 4 == 0 {
            self.v += if wish == Vec3::ZERO { forward } else { wish } * 16.;
            self.dash_cd = 1.72;
        }
        self.v += (target - flat(self.v)).clamp_length_max(spec.response * DT * agility);
        match spec.drive {
            Drive::Air => {
                let cap = if holding || self.ride.lost & 8 != 0 {
                    2.35
                } else {
                    7.6
                };
                let h = if input.slide {
                    0.09
                } else if input.jump {
                    cap
                } else {
                    self.p.y.clamp(0.22, cap)
                };
                self.v.y += ((h - self.p.y) * 5. - self.v.y).clamp(-44. * DT, 44. * DT);
            }
            Drive::Skate => {
                if input.jump && self.grounded {
                    self.v.y = 7.6;
                }
                self.v.y -= 23. * DT;
            }
            Drive::Track => {
                if input.jump && self.grounded {
                    self.v.y = 4.8;
                }
                if input.slide {
                    self.v *= 1. - DT * 4.6;
                }
                self.v.y -= 26. * DT;
            }
        }
        self.v = self.v.clamp_length_max(43.);
        let half = HULL;
        let mut center = self.p + Vec3::Y * half.y;
        let c = arena.motion(&mut center, &mut self.v, half, 0.03);
        self.p = center - Vec3::Y * half.y;
        self.grounded = c.ground;
        self.surface = c.wall;
    }
}

impl Match {
    // Look ahead on the six-by-ten deck. A courier can use a clear seam
    // around a missing tile but cannot drive on a tile that has not regrown.
    pub(crate) fn freight_line(&self, r: &Runner, to: Vec3) -> Vec3 {
        let wish = horizontal(to);
        let span = self.field().scale() * 6.;
        let solid = |p: Vec3| {
            let x = (p.x / span).floor() as i32 + 3;
            let z = (p.z / span).floor() as i32 + 5;
            (0..6).contains(&x)
                && (0..10).contains(&z)
                && self.arena.tiles[(10 * x + z) as usize].active()
        };
        let reach = (flat(r.v).length() * 0.27 + 1.5).min(to.length());
        let port = self.teams.perihelion();
        let mut selected = wish;
        let mut best = f32::INFINITY;
        for angle in [0., 0.52, -0.52, 0.97, -0.97, 1.49, -1.49] {
            let d = Quat::from_rotation_y(angle) * wish;
            let end = r.p + d * reach;
            if !solid(end) || !solid(r.p.lerp(end, 0.5)) {
                continue;
            }
            if let Some((id, _)) = self.arena.ray(r.mid(), d, reach) {
                let t = self.arena.tiles[id];
                // A low uphill surface is driveable. A tall drop edge,
                // back face or rib still blocks the chosen line.
                if !port || t.grade.dot(d) <= 0. || t.support(r.p, HULL) > r.p.y + 0.52 {
                    continue;
                }
            }
            if !port {
                return d;
            }
            let mut cost = angle.abs() * 0.92;
            // The port has room for two files on a ramp. Score the turn
            // against the near traffic, not against a distant crowd. Only
            // the current core driver performs this probe.
            for j in 0..self.count() {
                let other = &self.runners[j];
                let delta = other.p - r.p;
                if !self.active(j)
                    || other.ride.driver.is_some()
                    || delta.y.abs() > HULL.y * 2.
                    || delta.length_squared() < 0.001
                    || delta.length_squared() > 256.
                {
                    continue;
                }
                let future = flat(delta + other.v * 0.13);
                let travel = future.dot(d);
                if travel < 0. || travel > reach + 1.4 {
                    continue;
                }
                let lateral = (future - d * travel).length();
                cost += (2.7 - lateral).max(0.) * (1. - 0.42 * travel / (reach + 1.4));
            }
            if cost < best {
                selected = d;
                best = cost;
            }
            if best < 0.02 {
                break;
            }
        }
        selected
    }
    pub fn field(&self) -> Teams {
        self.teams.layout(self.mode)
    }
    fn seat_pose(&mut self, i: usize, driver: usize) {
        let d = self.runners[driver];
        let rider = &mut self.runners[i];
        rider.p = d.p - horizontal(d.aim) * 0.49 + Vec3::Y * 0.96;
        rider.v = d.v;
        if rider.ride.driver.is_none() {
            rider.swing = 0.;
            rider.rhythm.wind = 0;
            rider.rhythm.beats = 0;
        }
        rider.rig = Rig::Chorus;
        rider.ride.driver = Some(driver);
    }
    /// Try both verges, then the fore and aft clearances. If a bay is
    /// completely boxed in, keep the seat until a valid exit opens.
    fn unboard(&self, driver: usize) -> Option<Vec3> {
        let d = self.runners[driver];
        let forward = horizontal(d.aim).try_normalize().unwrap_or(Vec3::Z);
        let across = forward.cross(Vec3::Y);
        let eye = Vec3::Y * HULL.y;
        for direction in [across, -across, -forward, forward] {
            let p = d.p + direction * 2.19;
            if !self.field().outside(p)
                && self.arena.clear(d.p + eye, p + eye)
                && !self
                    .arena
                    .tiles
                    .iter()
                    .any(|t| t.active() && t.overlaps(p + eye, HULL))
                && (d.p.y > 1.4 || self.arena.ray(p + eye, -Vec3::Y, 1.9).is_some())
                && !(0..self.count()).any(|j| {
                    let r = &self.runners[j];
                    self.active(j)
                        && r.ride.driver.is_none()
                        && (p.y - r.p.y).abs() < 2. * HULL.y
                        && flat(p - r.p).length_squared() < DIAMETER * DIAMETER
                })
            {
                return Some(p);
            }
        }
        None
    }
    pub(crate) fn crew(&mut self, inputs: &[Input; ATHLETES]) {
        let mut full = 0u128;
        for (i, u) in inputs.iter().enumerate().take(self.count()) {
            let driver = self.runners[i].ride.driver;
            if let Some(j) = driver {
                if self.active(i)
                    && u.grapple
                    && self.active(j)
                    && self.runners[j].ride.driver.is_none()
                    && self.runners[j].ride.spec().crew
                {
                    self.seat_pose(i, j);
                    full |= 1u128 << j;
                } else {
                    if self.active(i) && self.active(j) {
                        if let Some(p) = self.unboard(j) {
                            self.runners[i].p = p;
                        } else {
                            self.seat_pose(i, j);
                            full |= 1u128 << j;
                            continue;
                        }
                    }
                    let rider = &mut self.runners[i];
                    rider.ride.driver = None;
                    rider.swing = 0.;
                    rider.rhythm.wind = 0;
                    rider.rhythm.beats = 0;
                    rider.rig = rider.ride.spec().rig;
                    rider.v.y = 3.;
                }
            }
        }
        for (i, u) in inputs.iter().enumerate().take(self.count()) {
            if !self.active(i)
                || !u.grapple
                || self.runners[i].ride.driver.is_some()
                || self.runners[i].rhythm.wind != 0
                || self.runners[i].rhythm.beats != 0
                || full & (1u128 << i) != 0
                || self.ball.holder == Some(i)
            {
                continue;
            }
            let partner = (0..self.count()).find(|&j| {
                let r = &self.runners[j];
                j != i
                    && team(i) == team(j)
                    && self.active(j)
                    && r.ride.spec().crew
                    && r.ride.driver.is_none()
                    && full & (1u128 << j) == 0
                    && r.p.distance(self.runners[i].p) < 4.1
                    && self.arena.clear(r.mid(), self.runners[i].mid())
            });
            if let Some(j) = partner {
                self.seat_pose(i, j);
                full |= 1u128 << j;
            }
        }
    }
    // The endpoint follows the driver's final pose, not last tick's.
    pub(crate) fn mount_crew(&mut self) {
        if self.mode != Mode::Convoy {
            return;
        }
        for i in 0..self.count() {
            if let Some(j) = self.runners[i].ride.driver
                && self.active(i)
                && self.active(j)
            {
                self.seat_pose(i, j);
            }
        }
    }
    pub(crate) fn service(&mut self, i: usize) {
        let driver = self.runners[i];
        let frame = driver.ride.frame;
        if driver.ride.driver.is_some() || !matches!(frame, 5 | 9) || driver.dash_cd > 0. {
            return;
        }
        let center = if frame == 5 {
            self.relay(driver.p.x)
        } else {
            driver.mid()
        };
        let range = if frame == 5 { 8.5 } else { 5.6 };
        self.runners[i].dash_cd = 4.;
        self.impacts.push(Burst {
            p: center,
            t: 0.,
            radius: range,
            side: team(i),
        });
        for j in 0..self.count() {
            if !self.active(j)
                || team(j) != team(i)
                || self.runners[j].mid().distance(center) > range
            {
                continue;
            }
            let ally = &mut self.runners[j];
            ally.shield = (ally.shield + 0.27).min(1.);
            if frame == 9 {
                ally.ride.lost >>= 1;
            }
        }
    }
    pub(crate) fn bump(&mut self, i: usize, v: Vec3) {
        let r = self.runners[i];
        if r.ride.driver.is_some() || r.surface == Vec3::ZERO || flat(v).length() < 20. {
            return;
        }
        let impact = r.mid() - r.surface * 1.1;
        let n = self.arena.fracture(
            impact,
            1.82,
            if r.ride.frame == 4 { 3.25 } else { 1.68 },
            team(i),
        );
        self.stats[i].changes += n as u16;
        self.impacts.push(Burst {
            p: impact,
            t: 0.,
            radius: 1.22,
            side: team(i),
        });
    }
}

impl Match {
    /// Deterministic sweep, then a simultaneous pair solve. Passengers have
    /// no second collider. Only the server or an offline match runs this:
    /// interpolated remote poses must never create a local penalty.
    pub(crate) fn vehicle_contacts(&mut self) {
        let mut order = [0usize; ATHLETES];
        let mut count = 0;
        for i in 0..self.count() {
            if self.active(i) && self.runners[i].ride.driver.is_none() {
                order[count] = i;
                count += 1;
            }
        }
        let drivers = &mut order[..count];
        for pass in 0..2 {
            drivers.sort_unstable_by(|&a, &b| {
                self.runners[a]
                    .p
                    .x
                    .total_cmp(&self.runners[b].p.x)
                    .then(a.cmp(&b))
            });
            let mut delta = [Vec3::ZERO; ATHLETES];
            let mut impulse = [Vec3::ZERO; ATHLETES];
            let mut touches = [0_u8; ATHLETES];
            let mut contact = false;
            for (n, &i) in drivers.iter().enumerate() {
                let a = &self.runners[i];
                for &j in &drivers[n + 1..] {
                    let b = &self.runners[j];
                    let dx = b.p.x - a.p.x;
                    if dx >= DIAMETER {
                        break;
                    }
                    if (a.p.y - b.p.y).abs() >= 2. * HULL.y {
                        continue;
                    }
                    let sep = flat(b.p - a.p);
                    let d2 = sep.length_squared();
                    if d2 >= DIAMETER * DIAMETER {
                        continue;
                    }
                    let dist = d2.sqrt();
                    let dir = if dist > 0.0001 {
                        sep / dist
                    } else {
                        flat(a.v - b.v).try_normalize().unwrap_or(Vec3::X)
                    };
                    let closing = (a.v - b.v).dot(dir).max(0.);
                    let ma = a.ride.spec().capacity;
                    let mb = b.ride.spec().capacity;
                    let wa = mb / (ma + mb);
                    let wb = 1. - wa;
                    let gap = dir * (DIAMETER - dist + 0.001);
                    let change = dir * closing * 1.19;
                    delta[i] -= gap * wa;
                    delta[j] += gap * wb;
                    impulse[i] -= change * wa;
                    impulse[j] += change * wb;
                    touches[i] += 1;
                    touches[j] += 1;
                    contact = true;
                    if pass == 0 && closing > 13. && self.impacts.len() < 12 {
                        self.impacts.push(Burst {
                            p: (a.p + b.p) * 0.5 + Vec3::Y * HULL.y,
                            t: 0.,
                            radius: SCRAPE_RADIUS,
                            side: team(i),
                        });
                    }
                }
            }
            if !contact {
                break;
            }
            for &i in drivers.iter() {
                if touches[i] == 0 {
                    continue;
                }
                let d = f32::from(touches[i]);
                let r = &mut self.runners[i];
                r.v = (r.v + impulse[i] / d).clamp_length_max(43.);
                let mut center = r.p + Vec3::Y * HULL.y;
                let mut step = (delta[i] / d).clamp_length_max(0.50) / DT;
                let contact = self.arena.motion(&mut center, &mut step, HULL, 0.);
                r.p = center - Vec3::Y * HULL.y;
                if contact.wall != Vec3::ZERO {
                    r.v -= contact.wall * r.v.dot(contact.wall).min(0.);
                }
            }
        }
    }
}
