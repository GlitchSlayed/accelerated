//! Rebuildable arena lattice. Collisions, grapple rays and damage all consult the same tiles.
use crate::sim::{DT, HALF_X, HALF_Z, flat};
use bevy::prelude::*;

pub const R: f32 = 0.46;
pub const HEIGHT: f32 = 1.84;
pub const SHARD_LIMIT: usize = 220;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Deck,
    Rail,
    Pillar,
    Cover,
    Canopy,
}

#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub at: Vec3,
    pub half: Vec3,
    pub kind: Kind,
    /// Rise per horizontal world unit. Nonzero cuts the box by a top plane.
    pub grade: Vec3,
    pub hp: f32,
    pub timer: f32,
}
impl Tile {
    pub fn active(self) -> bool {
        self.timer <= 0.
    }
    pub fn hp_max(self) -> f32 {
        match self.kind {
            Kind::Deck => 2.8,
            Kind::Rail => 2.4,
            Kind::Pillar => 1.9,
            Kind::Cover => 0.9,
            Kind::Canopy => 1.3,
        }
    }
    pub fn near(self, p: Vec3) -> Vec3 {
        let mut q = p.clamp(self.at - self.half, self.at + self.half);
        q.y = q.y.min(self.support(q, Vec3::ZERO));
        q
    }
    /// The high edge of a runner's footprint supports both uphill and downhill.
    pub fn support(self, p: Vec3, h: Vec3) -> f32 {
        if self.grade == Vec3::ZERO {
            return self.at.y + self.half.y;
        }
        self.at.y
            + (self.grade.dot(p - self.at) + self.grade.abs().dot(h))
                .clamp(-self.half.y, self.half.y)
    }
    pub fn overlaps(self, p: Vec3, h: Vec3) -> bool {
        ((self.at - p)
            .abs()
            .cmplt(self.half + h - Vec3::splat(0.0001)))
        .all()
            && (self.grade == Vec3::ZERO || p.y - h.y < self.support(p, h) - 0.0001)
    }
    fn ray(self, o: Vec3, d: Vec3) -> Option<f32> {
        let mut min = 0f32;
        let mut max = f32::INFINITY;
        for i in 0..3 {
            let lo = self.at[i] - self.half[i] - o[i];
            let hi = self.at[i] + self.half[i] - o[i];
            if d[i].abs() < 1e-6 {
                if lo > 0. || hi < 0. {
                    return None;
                }
                continue;
            }
            let (a, b) = (lo / d[i], hi / d[i]);
            min = min.max(a.min(b));
            max = max.min(a.max(b));
            if max < min {
                return None;
            }
        }
        if self.grade != Vec3::ZERO {
            // Clip the ray interval against the same plane as the runner.
            let n = Vec3::Y - self.grade;
            let height = n.dot(o - self.at);
            let approach = n.dot(d);
            if approach.abs() < 1e-6 {
                if height > 0. {
                    return None;
                }
            } else if approach < 0. {
                min = min.max(-height / approach);
            } else {
                max = max.min(-height / approach);
            }
            if min > max {
                return None;
            }
        }
        Some(min)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Debris {
    pub pos: Vec3,
    pub vel: Vec3,
    pub spin: Vec3,
    pub age: f32,
    pub color: usize,
    pub size: f32,
}

#[derive(Default, Debug)]
pub struct Arena {
    pub tiles: Vec<Tile>,
    pub shards: Vec<Debris>,
    ramps: Vec<usize>,
    ports: Option<[usize; 2]>,
    pub broken: u32,
}
#[derive(Default)]
pub struct Contact {
    pub ground: bool,
    pub wall: Vec3,
    pub normal: Vec3,
}

impl Arena {
    pub fn scaled(stretch: Vec3) -> Self {
        Self::stretch(Self::new(), stretch)
    }
    pub fn field(teams: crate::format::Teams) -> Self {
        if teams.bell() {
            Self::stretch(Self::bell(), teams.stretch())
        } else if teams.lantern() {
            Self::stretch(Self::lantern(), teams.stretch())
        } else if teams.siltglass() {
            Self::stretch(Self::siltglass(), teams.stretch())
        } else if teams.perihelion() {
            Self::stretch(Self::perihelion(), teams.stretch())
        } else if teams.ravel() {
            Self::stretch(Self::ravel(), teams.stretch())
        } else if teams.fusebox() {
            Self::stretch(Self::fusebox(), teams.stretch())
        } else {
            Self::scaled(teams.stretch())
        }
    }
    /// Bell Throat: four suspended quarters form a perimeter track.
    /// Two axial approaches and one off-axis incline lead to it from
    /// the middle. Each is independent of the four outer return ramps.
    /// Leave the underlying 60 deck slots untouched for a low rotation.
    pub fn bell() -> Self {
        let mut a = Self::new();
        let mut docks = [0; 2];
        for (id, t) in a.tiles.iter_mut().enumerate() {
            let v = Vec3::new;
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            let same = x == z;
            let depth = t.at.z.abs();
            let (at, size) = match t.kind {
                Kind::Pillar if depth == 12. && same => {
                    docks[usize::from(x > 0.)] = id;
                    (v(x * 13.35, 3.8, 0.), v(7.7, 0.4, 20.2))
                }
                Kind::Pillar if depth == 12. => (v(0., 3.8, z * 14.04), v(34.4, 0.4, 7.88)),
                Kind::Pillar if depth == 0. => (v(x * 5.35, 2.67, x * 19.65), v(8.2, 5.34, 0.77)),
                Kind::Canopy if depth == 12. && same => {
                    (v(x * 7.6, 3.8, z * 6.5), v(3.8, 0.4, 3.36))
                }
                Kind::Canopy if depth == 12. => (v(x * 5.2, 6.74, z * 4.8), v(0.73, 5.5, 5.32)),
                Kind::Cover if depth == 6. && same => {
                    t.grade = Vec3::X * (x * 4. / 7.5);
                    (v(x * 5.75, 2., 0.), v(7.5, 4., 3.84))
                }
                Kind::Cover if depth == 6. && x > 0. => {
                    t.grade = Vec3::NEG_Z * (4. / 7.5);
                    (v(4.5, 2., -6.35), v(3.28, 4., 7.5))
                }
                Kind::Cover if depth == 6. => (v(-0.22, 8.8, 0.07), v(2.3, 5.5, 2.3)),
                Kind::Cover => {
                    t.grade = Vec3::Z * (-z * 0.5);
                    (v(x * 12.4, 2., z * 21.98), v(4.1, 4., 8.))
                }
                _ => continue,
            };
            t.at = at;
            t.half = size * 0.5;
            if t.grade != Vec3::ZERO {
                a.ramps.push(id);
            }
        }
        a.ports = Some(docks);
        a
    }

    /// Lantern Cut: the mezzanines exchange passengers via two diagonal
    /// piers above the running lanes. Signal boxes and ramps are independent
    /// fracture slots: breaking a grapple anchor doesn't delete its approaches.
    pub fn lantern() -> Self {
        let mut a = Self::new();
        let mut docks = [0; 2];
        for (id, t) in a.tiles.iter_mut().enumerate() {
            let v = Vec3::new;
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            let same = x == z;
            let depth = t.at.z.abs();
            let (at, size) = match t.kind {
                Kind::Pillar if depth == 12. && same => {
                    docks[usize::from(x > 0.)] = id;
                    (v(x * 9.8, 3.82, x * 4.5), v(5.6, 0.36, 12.))
                }
                Kind::Pillar if depth == 12. => (v(x * 14.1, 3.2, x * 4.5), v(0.8, 6.4, 10.6)),
                Kind::Canopy if depth == 12. && same => {
                    (v(x * 3.1, 8.45, -x * 2.45), v(3.35, 1.7, 1.6))
                }
                Kind::Canopy if depth == 12. => (v(x * 3.6, 3.82, x * 8.7), v(6.8, 0.36, 3.6)),
                Kind::Cover if depth == 6. => {
                    t.grade = Vec3::Z * (-z * 0.5);
                    (
                        v(x * 9.8, 2., if same { x * 14.5 } else { -x * 5.5 }),
                        v(4.85, 4., 8.),
                    )
                }
                Kind::Cover if !same => {
                    t.grade = Vec3::Z * (x * 4. / 6.);
                    (v(x * 3.18, 2., x * 3.9), v(3.76, 4., 6.))
                }
                Kind::Cover => (v(x * 8.65, 2.25, x * 20.08), v(9.4, 4.5, 0.7)),
                Kind::Pillar if depth == 0. => (v(x * 8.65, 2.25, -x * 20.08), v(9.4, 4.5, 0.7)),
                _ => continue,
            };
            t.at = at;
            t.half = size * 0.5;
            if t.grade != Vec3::ZERO {
                a.ramps.push(id);
            }
        }
        a.ports = Some(docks);
        a
    }

    /// Keep every rail and fracture slot. The middle four lanes drop into
    /// matching graded pans; the two outside lanes stay above the waterline.
    /// A transverse hop reaches the dry lane. A missed jump still has a
    /// continuous climb out along either end, with no invisible rescue plane.
    pub fn siltglass() -> Self {
        let mut a = Self::new();
        for (i, t) in a.tiles.iter_mut().enumerate() {
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            let depth = t.at.z.abs();
            let v = Vec3::new;
            let (at, size) = match t.kind {
                Kind::Deck if t.at.x.abs() < 12. && (depth == 9. || depth == 15.) => {
                    // Half-seams at |z|=12 meet at the base. An ungraded
                    // central island keeps the loose core off a sloping face.
                    let sign = if depth == 9. { -z } else { z };
                    t.grade = Vec3::Z * sign * 0.15;
                    (v(t.at.x, -0.45, t.at.z), v(6., 0.9, 6.))
                }
                Kind::Pillar if depth == 12. => (v(x * 11.71, 1.472, 12. * z), v(0.52, 4.75, 7.28)),
                Kind::Pillar if depth == 0. => (v(x * 2.65, 1.24, x * 6.85), v(1.12, 3.48, 5.18)),
                Kind::Cover if depth == 6. => {
                    (v(6.84 * x + 1.32 * z, 0.80, z * 13.33), v(2.16, 3.39, 3.51))
                }
                Kind::Cover => (v(2.064 * x, 1.34, 18.86 * z), v(4.128, 2.68, 1.112)),
                Kind::Canopy if depth == 12. => {
                    t.grade = -Vec3::Z * z * 0.245;
                    (v(x * 8.59, 0.735, 3. * z), v(3.57, 1.47, 6.))
                }
                _ => continue,
            };
            t.at = at;
            t.half = size * 0.5;
            if t.grade != Vec3::ZERO {
                a.ramps.push(i);
            }
        }
        a
    }
    /// Reuse the perimeter and slot order. Only interior pieces change, so
    /// every anchor, fracture and rebuild continues to resolve by tile id.
    pub fn fusebox() -> Self {
        let mut a = Self::new();
        for t in &mut a.tiles {
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            let v = Vec3::new;
            let (at, size) = match t.kind {
                // Two shutters close the sightline between opposite pads.
                Kind::Pillar if t.at.z.abs() == 12. => {
                    (v(3.45 * x, 2.08, 16. * z), v(6.9, 4.16, 1.32))
                }
                Kind::Pillar if t.at.z == 0. => (v(7.88 * x, 1.92, 0.), v(1.18, 3.84, 5.92)),
                // Four quarters of the removable transfer bridge.
                Kind::Canopy if t.at.z.abs() == 12. => {
                    (v(4.31 * x, 4.06, 1.49 * z), v(8.62, 0.44, 2.98))
                }
                // Staggered transfer steps on either side of both loops.
                Kind::Cover if t.at.z.abs() == 6. => {
                    (v(10.62 * x, 1.23, 3.46 * z), v(4.15, 2.46, 3.83))
                }
                Kind::Cover => (v(11.88 * x, 0.57, 7.63 * z), v(4.15, 1.14, 4.45)),
                _ => continue,
            };
            t.at = at;
            t.half = size * 0.5;
        }
        a
    }
    /// The Ravel gallery sits above the lower crossing. It can break in ten
    /// pieces. Four graded infield transfers and four tunnel ramps lead up.
    pub fn ravel() -> Self {
        let mut a = Self::new();
        for (i, t) in a.tiles.iter_mut().enumerate() {
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            let v = Vec3::new;
            let (at, size) = match t.kind {
                Kind::Pillar if t.at.z.abs() == 12. => {
                    (v(x * 14.3, 2.8, z * 11.15), v(7.4, 0.4, 14.3))
                }
                Kind::Pillar if t.at.z == 0. => (v(x * 14.3, 2.8, 0.), v(7.4, 0.4, 8.)),
                Kind::Canopy if t.at.z.abs() == 12. => {
                    (v(x * 5.3, 2.8, z * 16.4), v(10.6, 0.4, 3.8))
                }
                Kind::Cover if t.at.z.abs() == 6. => {
                    t.grade = Vec3::X * (x * 3. / 8.3);
                    (v(x * 6.45, 1.5, z * 8.25), v(8.3, 3., 6.3))
                }
                Kind::Cover => {
                    t.grade = Vec3::Z * (-z * 3. / 6.);
                    (v(x * 12.8, 1.5, z * 21.3), v(10.4, 3., 6.))
                }
                _ => continue,
            };
            t.at = at;
            t.half = size * 0.5;
            if t.grade != Vec3::ZERO {
                a.ramps.push(i);
            }
        }
        a
    }
    /// Perihelion keeps the perimeter and tile count of the first court.
    /// Three lateral openings at z = -11, 0 and 11 split the port trench.
    /// A relay rides each elevated pad. Broken pads delegate to the floor.
    pub fn perihelion() -> Self {
        let mut a = Self::new();
        let mut ports = [0; 2];
        for (i, t) in a.tiles.iter_mut().enumerate() {
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            let v = Vec3::new;
            let (at, size) = match t.kind {
                Kind::Pillar if t.at.z == 0. => {
                    ports[usize::from(x > 0.)] = i;
                    (v(x * 10.8, 4.45, 0.), v(7.1, 0.7, 15.))
                }
                Kind::Pillar if t.at.z.abs() == 12. => {
                    // Rib pairs keep the lower core lane clear end-to-end.
                    (v(x * 3.65, 2.05, z * 5.55), v(0.7, 4.1, 7.1))
                }
                Kind::Canopy if t.at.z.abs() == 12. => {
                    (v(x * 3.625, 4.45, z * 5.55), v(7.25, 0.7, 4.1))
                }
                Kind::Cover if t.at.z.abs() == 6. => {
                    t.grade = Vec3::Z * (-z * 4.8 / 11.4);
                    (v(x * 10.8, 2.4, z * 13.2), v(7.1, 4.8, 11.4))
                }
                Kind::Cover if t.at.z > 0. => {
                    t.grade = Vec3::X * (x * 4.8 / 5.9);
                    (v(x * 4.3, 2.4, 0.), v(5.9, 4.8, 3.8))
                }
                Kind::Cover => {
                    // Opposite slipways cross to the upper arc. At the
                    // join, the lip clears the uphill side of the slope.
                    t.grade = Vec3::X * (x * 4.02 / 5.9);
                    (v(x * 4.3, 2.01, x * 11.4), v(5.9, 4.02, 3.8))
                }
                _ => continue,
            };
            t.at = at;
            t.half = size * 0.5;
            if t.grade != Vec3::ZERO {
                a.ramps.push(i);
            }
        }
        a.ports = Some(ports);
        a
    }

    pub fn dock(&self, x: f32) -> Option<usize> {
        self.ports.map(|p| p[usize::from(x >= 0.)])
    }
    fn stretch(mut arena: Self, stretch: Vec3) -> Self {
        for tile in &mut arena.tiles {
            tile.at *= stretch;
            tile.half *= stretch;
            tile.grade /= stretch;
        }
        arena
    }
    pub fn new() -> Self {
        let mut a = Self::default();
        let mut add = |kind, at: Vec3, size: Vec3| {
            let mut tile = Tile {
                kind,
                at,
                half: size * 0.5,
                hp: 0.,
                grade: Vec3::ZERO,
                timer: 0.,
            };
            tile.hp = tile.hp_max();
            a.tiles.push(tile);
        };
        // Six-metre modular deck. Blown sections open holes through the arena.
        for x in -3..3 {
            for z in -5..5 {
                add(
                    Kind::Deck,
                    Vec3::new(x as f32 * 6. + 3., -0.55, z as f32 * 6. + 3.),
                    Vec3::new(6., 1.1, 6.),
                );
            }
        }
        for side in [-1., 1.] {
            for z in -5..5 {
                for y in [2.25, 6.75] {
                    add(
                        Kind::Rail,
                        Vec3::new(side * (HALF_X + 0.6), y, z as f32 * 6. + 3.),
                        Vec3::new(1.2, 4.5, 6.),
                    );
                }
            }
            for x in -3..3 {
                add(
                    Kind::Rail,
                    Vec3::new(x as f32 * 6. + 3., 3., side * (HALF_Z + 0.5)),
                    Vec3::new(6., 6., 1.),
                );
            }
            for sign in [-1., 1.] {
                add(
                    Kind::Pillar,
                    Vec3::new(side * 10., 3.2, sign * 12.),
                    Vec3::new(1.5, 6.4, 5.8),
                );
                add(
                    Kind::Canopy,
                    Vec3::new(side * 11.6, 6.7, sign * 12.),
                    Vec3::new(4.7, 0.65, 6.8),
                );
                add(
                    Kind::Cover,
                    Vec3::new(side * 4.7, 0.85, sign * 6.),
                    Vec3::new(3.8, 1.7, 1.8),
                );
                add(
                    Kind::Cover,
                    Vec3::new(side * 13., 1.1, sign * 19.),
                    Vec3::new(3., 2.2, 2.),
                );
                add(
                    Kind::Pillar,
                    Vec3::new(side * 6.25, 2.75, sign * 26.5),
                    Vec3::new(1.4, 5.5, 1.7),
                );
            }
            add(
                Kind::Canopy,
                Vec3::new(0., 5.9, side * 26.5),
                Vec3::new(14., 0.8, 1.7),
            );
            add(
                Kind::Pillar,
                Vec3::new(side * 14.9, 3.1, 0.),
                Vec3::new(1.55, 6.2, 7.),
            );
        }
        a
    }
    pub fn ray(&self, o: Vec3, d: Vec3, range: f32) -> Option<(usize, Vec3)> {
        if d.length_squared() < 0.8 {
            return None;
        }
        self.tiles
            .iter()
            .enumerate()
            .filter(|(_, t)| t.active())
            .filter_map(|(i, t)| {
                t.ray(o, d)
                    .filter(|dist| *dist > 0.02 && *dist < range)
                    .map(|dist| (i, dist))
            })
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(i, s)| (i, o + d * s))
    }
    pub(crate) fn wall_normal(&self, center: Vec3) -> Vec3 {
        for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            if self.ray(center, dir, R + 0.085).is_some() {
                return -dir;
            }
        }
        Vec3::ZERO
    }
    pub fn clear(&self, a: Vec3, b: Vec3) -> bool {
        self.ray(a, (b - a).normalize_or_zero(), (b - a).length() - 0.03)
            .is_none()
    }
    pub fn motion(&self, pos: &mut Vec3, v: &mut Vec3, h: Vec3, bounce: f32) -> Contact {
        let mut hit = Contact::default();
        let steps = (v.abs().max_element() * DT / (h.min_element() * 0.78))
            .ceil()
            .clamp(1., 6.) as usize;
        for _ in 0..steps {
            // On a graded floor a jump must clear its old support before
            // moving across it. Resolving X first would put a rising foot
            // inside a ramp and eject it toward the opposite edge.
            let axes = if !self.ramps.is_empty() && v.y > 0. {
                [1, 0, 2]
            } else {
                [0, 2, 1]
            };
            for axis in axes {
                let delta = v[axis] * DT / (steps as f32);
                if delta.abs() < 1e-8 {
                    continue;
                }
                pos[axis] += delta;
                let mut downhill = None;
                if axis != 1 && bounce == 0. {
                    // Sample the leading edge before resolving the adjoining
                    // lip. A trailing edge may leave a ramp this substep.
                    for &id in &self.ramps {
                        let t = self.tiles[id];
                        if !t.active() || t.grade[axis] == 0. {
                            continue;
                        }
                        let mut reach = t.half + h;
                        reach[axis] += delta.abs();
                        if (pos.x - t.at.x).abs() >= reach.x || (pos.z - t.at.z).abs() >= reach.z {
                            continue;
                        }
                        let surface = t.support(*pos, h) + h.y;
                        let rise = surface - pos.y;
                        if rise.abs() > (delta * t.grade[axis]).abs() + 0.025 {
                            continue;
                        }
                        if rise >= 0. && delta * t.grade[axis] > 0. {
                            pos.y = surface;
                        }
                        if rise < 0. && v.y <= 0. && delta * t.grade[axis] < 0. {
                            downhill = Some(surface);
                        }
                    }
                }
                for t in self.tiles.iter().filter(|t| t.active()) {
                    if !t.overlaps(*pos, h) {
                        continue;
                    }
                    if bounce > 0. && t.grade != Vec3::ZERO {
                        // A loose core caroms off the real plane. A throw
                        // that enters the side wall still hits that wall.
                        let face = t.support(*pos, h) + h.y;
                        let coming_down = axis == 1 && delta < 0.;
                        let over_tip = axis != 1
                            && delta * t.grade[axis] > 0.
                            && face - pos.y <= delta * t.grade[axis] + 0.002;
                        if coming_down || over_tip {
                            let normal = (Vec3::Y - t.grade).normalize();
                            *v -= normal * ((1. + bounce) * v.dot(normal).min(0.));
                            pos.y = face;
                            hit.normal = normal;
                            hit.ground = true;
                            break;
                        }
                    }
                    let normal = -delta.signum();
                    pos[axis] = if axis == 1 && normal > 0. {
                        t.support(*pos, h) + h.y
                    } else {
                        t.at[axis] + normal * (t.half[axis] + h[axis])
                    };
                    hit.normal[axis] = normal;
                    if axis == 1 {
                        if normal > 0. {
                            hit.ground = true;
                        }
                    } else {
                        hit.wall[axis] = normal;
                    }
                    v[axis] *= -bounce;
                    downhill = None;
                    break;
                }
                if let Some(y) = downhill {
                    let next = Vec3::new(pos.x, y, pos.z);
                    if !self.tiles.iter().any(|t| t.active() && t.overlaps(next, h)) {
                        pos.y = y;
                    }
                }
            }
        }
        hit.wall = hit.wall.normalize_or_zero();
        hit
    }
    pub fn fracture(&mut self, at: Vec3, radius: f32, strength: f32, team: usize) -> usize {
        let mut count = 0;
        for (i, t) in self.tiles.iter_mut().enumerate() {
            if !t.active() {
                continue;
            }
            let dist = t.near(at).distance(at);
            let force = (1.0 - dist / radius).max(0.) * strength;
            if force < 0.04 {
                continue;
            }
            t.hp -= force;
            if t.hp > 0. {
                continue;
            }
            t.timer = 9.0;
            self.broken += 1;
            count += 1;
            self.shards.extend(debris(*t, at, i, team));
            self.shards.truncate(SHARD_LIMIT);
        }
        count
    }
    pub fn update(&mut self, occupied: &[Vec3]) {
        for tile in &mut self.tiles {
            if tile.active() {
                continue;
            }
            tile.timer -= DT;
            if tile.timer <= 0. {
                if occupied
                    .iter()
                    .any(|p| tile.overlaps(*p, Vec3::new(R, HEIGHT / 2., R)))
                {
                    tile.timer = 0.25;
                } else {
                    tile.hp = tile.hp_max();
                    tile.timer = 0.;
                }
            }
        }
        self.advance_debris();
    }
    pub fn advance_debris(&mut self) {
        for s in &mut self.shards {
            s.vel.y -= 25. * DT;
            s.age += DT;
            s.pos += s.vel * DT;
            for tile in &self.tiles {
                if !tile.active() || !tile.overlaps(s.pos, Vec3::splat(s.size * 0.25)) {
                    continue;
                }
                let h = Vec3::splat(s.size * 0.25);
                if tile.grade != Vec3::ZERO && s.pos.y > tile.support(s.pos, h) - h.y * 2. {
                    let normal = (Vec3::Y - tile.grade).normalize();
                    s.pos.y = tile.support(s.pos, h) + h.y;
                    s.vel -= normal * 1.32 * s.vel.dot(normal).min(0.);
                    s.vel *= 0.76;
                    break;
                }
                let overlap = tile.half + h - (s.pos - tile.at).abs();
                let axis = if overlap.y <= overlap.x && overlap.y <= overlap.z {
                    1
                } else if overlap.x <= overlap.z {
                    0
                } else {
                    2
                };
                let n = (s.pos[axis] - tile.at[axis]).signum();
                s.pos[axis] += n * overlap[axis];
                if n * s.vel[axis] < 0. {
                    s.vel[axis] *= -0.32;
                    s.vel *= 0.76;
                    s.spin *= 0.73;
                }
                break;
            }
        }
        self.shards.retain(|s| s.age < 2.6 && s.pos.y > -12.);
    }
}

pub fn debris(t: Tile, at: Vec3, i: usize, team: usize) -> impl Iterator<Item = Debris> {
    (0..9).map(move |n| {
        let theta = (n as f32 * 2.399_963 + 0.13 * i as f32) % (2. * std::f32::consts::PI);
        let dir = Vec3::new(theta.cos(), 0.32 + 0.08 * n as f32, theta.sin());
        let mut point = t.at + t.half * dir * 0.72;
        point.y = point.y.min(t.support(point, Vec3::ZERO));
        let v = dir * 3.8
            + flat(point - at).normalize_or_zero() * 3.0
            + Vec3::Y * (2. + 2. * theta.cos().abs());
        Debris {
            pos: point,
            vel: v,
            spin: dir * 5.,
            age: 0.,
            color: team,
            size: 0.17 + 0.035 * n as f32,
        }
    })
}
