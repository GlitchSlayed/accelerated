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
        p.clamp(self.at - self.half, self.at + self.half)
    }
    pub fn overlaps(self, p: Vec3, h: Vec3) -> bool {
        ((self.at - p)
            .abs()
            .cmplt(self.half + h - Vec3::splat(0.0001)))
        .all()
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
        if teams.fusebox() {
            Self::stretch(Self::fusebox(), teams.stretch())
        } else {
            Self::scaled(teams.stretch())
        }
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
    fn stretch(mut arena: Self, stretch: Vec3) -> Self {
        for tile in &mut arena.tiles {
            tile.at *= stretch;
            tile.half *= stretch;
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
            for axis in [0, 2, 1] {
                let delta = v[axis] * DT / (steps as f32);
                if delta.abs() < 1e-8 {
                    continue;
                }
                pos[axis] += delta;
                for t in self.tiles.iter().filter(|t| t.active()) {
                    if !t.overlaps(*pos, h) {
                        continue;
                    }
                    let normal = -delta.signum();
                    pos[axis] = t.at[axis] + normal * (t.half[axis] + h[axis]);
                    hit.normal[axis] = normal;
                    if axis == 1 {
                        if normal > 0. {
                            hit.ground = true;
                        }
                    } else {
                        hit.wall[axis] = normal;
                    }
                    v[axis] *= -bounce;
                    break;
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
                let overlap = tile.half + Vec3::splat(s.size * 0.25) - (s.pos - tile.at).abs();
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
        let point = t.at + t.half * dir * 0.72;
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
