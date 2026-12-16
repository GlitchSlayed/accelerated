//! Runners / road frames use a shared, bounded set of visible moving parts.
//! No input or force is introduced here. Roll is measured against presentation
//! positions, including interpolation, so a resting or paused model stays still.
use crate::geo::*;
use accelerated::{
    convoy::Drive,
    sim::{ATHLETES, Match, Mode, Runner, flat, team},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub const GROUND: [usize; 4] = [0, 1, 2, 4];
const LIVE: usize = 8;
const MAX_WHEELS: usize = 10;
pub fn pool(count: usize) -> usize {
    count.min(LIVE) * MAX_WHEELS
}

#[derive(Clone, Copy)]
pub struct Layout {
    pub radius: f32,
    width: f32,
    pub axles: usize,
    span: f32,
    length: f32,
    split: usize,
}
impl Layout {
    pub fn new(frame: usize) -> Self {
        let (radius, width, axles, span, length, split) = match frame {
            0 => (0.347, 0.248, 2, 0.611, 0.870, 5),
            1 => (0.372, 0.322, 2, 0.794, 0.831, 6),
            2 => (0.347, 0.316, 3, 0.849, 0.907, 7),
            4 => (0.211, 0.344, 5, 0.945, 0.897, 4),
            _ => unreachable!("not a ground frame"),
        };
        Self {
            radius,
            width,
            axles,
            span,
            length,
            split,
        }
    }
    pub fn center(self, sign: f32, axle: usize) -> Vec3 {
        v(
            sign * self.span,
            self.radius,
            self.length * (2. * axle as f32 / (self.axles - 1) as f32 - 1.),
        )
    }
    // Folded into the ordinary side module if the moving detail pool is full.
    pub fn parked(self, m: &mut Model, sign: f32, side: usize) {
        for a in 0..self.axles {
            let p = self.center(sign, a);
            m.arc(
                p,
                Vec3::X,
                self.radius * 0.68,
                self.radius * 0.64,
                self.width,
                [0., TAU],
                14,
                0x192126,
                1.,
            );
            let at = p + Vec3::X * sign * self.width * 0.5;
            m.arc(
                at,
                Vec3::X,
                self.radius * 0.20,
                self.radius * 0.374,
                0.021,
                [0., TAU],
                10,
                0x65706e,
                1.,
            );
            m.arc(
                at,
                Vec3::X,
                self.radius * 0.49,
                0.016,
                0.019,
                [0., TAU],
                12,
                accent(side),
                1.7,
            );
        }
    }
    pub fn wheel(self, side: usize) -> Model {
        // One tyre, instanced on both sides. Inset the shoulder rather
        // than leaving the old square tread block silhouette.
        let mut m = Model::default();
        let w = self.width * 0.5;
        let r = self.radius;
        let radial = |a: f32| v(0., a.cos(), a.sin());
        let profile = [
            (-0.92, 0.44, 0x171c20),
            (-0.97, 0.77, 0x202327),
            (-0.82, 0.928, 0x24292c),
            (-0.63, 0.961, 0x272a2b),
            (0.63, 0.961, 0x202328),
            (0.815, 0.935, 0x2e3334),
            (0.977, 0.785, 0x25292e),
            (1.00, 0.583, 0x30363a),
            (0.967, 0.546, 0x161d22),
            (0.91, 0.478, 0x1a2228),
            (-0.92, 0.44, 0x20292c),
        ];
        let n = 32;
        for j in 0..n {
            let d = radial(TAU * j as f32 / n as f32);
            let e = radial(TAU * (j + 1) as f32 / n as f32);
            let to = |(x, y, _), q: Vec3| Vec3::X * (w * x) + q * (r * y);
            for pair in profile.windows(2) {
                let (u, v) = (pair[0], pair[1]);
                m.skin(
                    &[to(u, d), to(u, e), to(v, e), to(v, d)],
                    (d + e) * 0.36 * r,
                    u.2,
                    1.,
                );
            }
        }
        // Broken chevrons and a narrow central drainage channel split the tread.
        for i in 0..24 {
            let a = TAU * i as f32 / 24.;
            for f in [-1., 1.] {
                let cheek = |x: f32, b: f32| Vec3::X * (x * f * w) + radial(a + b) * (0.997 * r);
                // A contact block is embedded in the carcass; omit the
                // hidden bottom and bevel fan of the general plate primitive.
                let pad = [
                    cheek(0.032, 0.009),
                    cheek(0.70, 0.063),
                    cheek(0.722, 0.227),
                    cheek(0.032, 0.178),
                ];
                let color = if i % 5 == 0 { 0x333a3e } else { 0x252c30 };
                let inset = radial(a + 0.12) * (0.057 * r);
                let center = pad.iter().sum::<Vec3>() / 4. - inset * 0.5;
                m.skin(&pad, center, color, 1.);
                for k in 0..4 {
                    let p = pad[k];
                    let q = pad[(k + 1) % 4];
                    m.skin(&[p, q, q - inset, p - inset], center, color, 0.74);
                }
            }
        }
        let paint = [0x217277, 0xa44930][side];
        let hub = Vec3::X * w;
        m.arc(
            hub * 0.697,
            Vec3::X,
            r * 0.354,
            r * 0.346,
            w * 0.41,
            [0., TAU],
            28,
            0x151f23,
            1.,
        );
        m.arc(
            hub * 0.85,
            Vec3::X,
            r * 0.349,
            r * 0.065,
            w * 0.104,
            [0., TAU],
            28,
            0x6f6962,
            1.,
        );
        m.arc(
            hub * 0.966,
            Vec3::X,
            r * 0.492,
            r * 0.103,
            w * 0.13,
            [0., TAU],
            32,
            0x6a7778,
            1.,
        );
        m.arc(
            hub * 1.03,
            Vec3::X,
            r * 0.487,
            r * 0.031,
            w * 0.041,
            [0., TAU],
            32,
            paint,
            1.,
        );
        m.arc(
            hub * 0.61,
            Vec3::X,
            r * 0.105,
            r * 0.199,
            w * 1.106,
            [0., TAU],
            16,
            0x404d50,
            1.,
        );
        m.arc(
            hub * 1.128,
            Vec3::X,
            r * 0.122,
            r * 0.121,
            w * 0.138,
            [0., TAU],
            12,
            paint,
            1.,
        );
        for i in 0..self.split {
            let a = TAU * i as f32 / self.split as f32;
            let at = |turn: f32, size: f32, x: f32| radial(a + turn) * (size * r) + hub * x;
            m.plate(
                &[
                    at(-0.44, 0.135, 1.09),
                    at(-0.014, 0.502, 1.026),
                    at(0.124, 0.471, 1.026),
                    at(0.168, 0.139, 1.09),
                ],
                Vec3::NEG_X * 0.039,
                if i == 0 { 0xc9b680 } else { 0x798789 },
            );
            m.bar(
                at(-0.174, 0.234, 1.067),
                at(0.007, 0.434, 1.049),
                0.014,
                0x374045,
            );
            let p = at(0., 0.169, 1.132);
            m.bar(p, p + Vec3::X * 0.012, 0.016, 0xbac0b4);
        }
        for phase in [0., PI] {
            m.arc(
                hub * 1.042,
                Vec3::X,
                r * 0.489,
                r * 0.034,
                w * 0.048,
                [phase, phase + 1.135],
                9,
                accent(side),
                1.86,
            );
        }
        // One asymmetric amber witness mark makes rotation legible without
        // a flashing ring. It remains readable in reduced-motion mode.
        m.arc(
            hub * 0.981,
            Vec3::X,
            r * 0.727,
            0.024,
            0.008,
            [1.13, 1.51],
            5,
            0xbda36c,
            1.,
        );
        m.soften();
        m
    }
}

// The wheel is a rigid, nonuniformly patterned mesh. Use actual distance
// rather than velocity * render delta: network stalls and pauses must not
// let the tread creep across a frozen road. A teleport starts a fresh track.
#[derive(Clone, Copy, Default)]
struct Travel {
    previous: Option<(u8, Vec3)>,
    phase: f32,
    steer: f32,
    selected: bool,
}
impl Travel {
    fn follow(&mut self, r: Runner, layout: Layout, dt: f32) {
        let yaw = Quat::from_rotation_y((-r.aim.x).atan2(-r.aim.z));
        let delta = if let Some((id, p)) = self.previous
            && id == r.ride.frame
            && p.distance_squared(r.p) < 16.
        {
            yaw.inverse() * flat(r.p - p)
        } else {
            *self = Self::default();
            Vec3::ZERO
        };
        if dt > 0. {
            self.phase = (self.phase + delta.z / layout.radius).rem_euclid(TAU);
            let motion = yaw.inverse() * flat(r.v);
            let blend = 1. - (-16. * dt.min(0.08)).exp();
            let direction = if motion.z > 0. { -1. } else { 1. };
            let target = (-motion.x * direction / (motion.z.abs() + 3.)).clamp(-0.31, 0.31);
            self.steer += (target - self.steer) * blend;
        }
        self.previous = Some((r.ride.frame, r.p));
    }
    fn transform(
        &self,
        r: Runner,
        layout: Layout,
        axle: usize,
        sign: f32,
        body: Transform,
    ) -> Transform {
        let at = layout.center(sign, axle);
        let mut center = body.transform_point(at);
        // Let the body compress independently of the contact patch.
        if r.grounded {
            center.y = body.translation.y + layout.radius;
        }
        let heading = if r.grounded {
            Quat::from_rotation_y((-r.aim.x).atan2(-r.aim.z))
        } else {
            body.rotation
        };
        let steer = if axle == 0 && r.ride.frame != 4 {
            self.steer
        } else {
            0.
        };
        let face = if sign < 0. { PI } else { 0. };
        Transform::from_translation(center).with_rotation(
            heading
                * Quat::from_rotation_y(steer)
                * Quat::from_rotation_x(self.phase)
                * Quat::from_rotation_y(face),
        )
    }
}

pub struct Wheel {
    pub owner: usize,
    pub paint: usize,
    pub frame: usize,
    pub tf: Transform,
}
#[derive(Default)]
pub struct Detail {
    state: Vec<Travel>,
    sorted: Vec<(f32, usize)>,
    pub wheels: Vec<Wheel>,
}
impl Detail {
    pub fn live(&self, i: usize) -> bool {
        self.state.get(i).is_some_and(|s| s.selected)
    }
    pub fn sample(
        &mut self,
        g: &Match,
        bodies: &[Option<Transform>; ATHLETES],
        suspension: &[Vec3; ATHLETES],
        camera: Vec3,
        dt: f32,
    ) {
        self.wheels.clear();
        self.sorted.clear();
        if g.mode != Mode::Convoy {
            self.state.clear();
            return;
        }
        self.state.resize(g.count(), Travel::default());
        for (i, track) in self.state.iter_mut().enumerate() {
            let mut r = g.runners[i];
            let Some(body) = bodies[i] else {
                *track = Travel::default();
                continue;
            };
            if r.ride.spec().drive != Drive::Track || r.ride.lost & 3 == 3 {
                *track = Travel::default();
                continue;
            }
            // Include interpolated local reconciliation in the travelled
            // distance. The optional spring alone must not lift the tyres.
            r.p = body.translation - Vec3::Y * suspension[i].y;
            track.follow(r, Layout::new(r.ride.frame as usize), dt);
            let d = r.p.distance_squared(camera);
            // A little hysteresis stops wheel swaps around the detail boundary.
            if d < if track.selected { 24. * 24. } else { 21. * 21. } {
                self.sorted
                    .push((d * if track.selected { 0.87 } else { 1. }, i));
            }
            track.selected = false;
        }
        self.sorted
            .sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for &(_, i) in self.sorted.iter().take(LIVE) {
            let r = g.runners[i];
            let frame = r.ride.frame as usize;
            let layout = Layout::new(frame);
            let track = &mut self.state[i];
            track.selected = true;
            let mut body = bodies[i].unwrap();
            if r.grounded {
                body.translation.y -= suspension[i].y;
            }
            for (bit, sign) in [(1, -1.), (2, 1.)] {
                if r.ride.lost & bit != 0 {
                    continue;
                }
                for axle in 0..layout.axles {
                    self.wheels.push(Wheel {
                        owner: i,
                        paint: team(i),
                        frame,
                        tf: track.transform(r, layout, axle, sign, body),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 60.;
    #[test]
    fn forward_reverse_and_stops_follow_actual_position_not_clock() {
        let mut s = Travel::default();
        let mut r = Runner::new(0);
        r.p = Vec3::ZERO;
        r.aim = Vec3::NEG_Z;
        r.v = Vec3::NEG_Z * 12.;
        let shape = Layout::new(0);
        s.follow(r, shape, DT);
        r.p.z -= shape.radius;
        s.follow(r, shape, DT);
        let phase = s.phase;
        assert!((phase - (TAU - 1.)).abs() < 0.0001);
        for _ in 0..10 {
            s.follow(r, shape, DT);
        }
        assert_eq!(s.phase, phase);
        r.p.z += 0.5 * shape.radius;
        s.follow(r, shape, DT);
        assert!((s.phase - (TAU - 0.5)).abs() < 0.0001);
        let paused = s.phase;
        r.p.z += 0.35;
        s.follow(r, shape, 0.);
        assert_eq!(s.phase, paused);
        r.p.z += 12.;
        s.follow(r, shape, DT);
        assert_eq!(s.phase, 0.);
        r.p.z += 0.2;
        r.ride.frame = 1;
        s.follow(r, Layout::new(1), DT);
        assert_eq!(s.phase, 0.);
    }
    #[test]
    fn every_axle_has_clearance_and_a_bounded_grounded_pose() {
        for id in GROUND {
            let shape = Layout::new(id);
            let mut track = Travel::default();
            let mut r = Runner::new(0);
            r.grounded = true;
            r.v = Vec3::X * 28.;
            r.ride.frame = id as u8;
            for _ in 0..60 {
                track.follow(r, shape, DT);
            }
            assert!((-0.311..-0.29).contains(&track.steer));
            for i in 0..shape.axles {
                for sign in [-1., 1.] {
                    let body =
                        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0., 0.05, -0.16));
                    let at = track.transform(r, shape, i, sign, body);
                    assert_eq!(at.translation.y, shape.radius);
                    assert!(at.rotation.is_normalized());
                    if i + 1 < shape.axles {
                        assert!(
                            shape.center(sign, i).distance(shape.center(sign, i + 1))
                                > 2. * shape.radius
                        );
                    }
                }
            }
            for side in 0..2 {
                let wheel = shape.wheel(side);
                let points = wheel.points();
                let radius = points
                    .iter()
                    .map(|p| v(0., p[1], p[2]).length())
                    .fold(0f32, f32::max);
                assert!((radius - shape.radius).abs() < 0.005);
                assert!(points.len() / 3 < 3300);
                println!("wheel {id}/{side}: {} triangles", points.len() / 3);
            }
        }
    }
    #[test]
    fn local_view_correction_stays_attached_but_suspension_is_independent() {
        let mut g = Match::new(Mode::Convoy);
        let mut detail = Detail::default();
        let mut bodies = [None; ATHLETES];
        let mut tilt = [Vec3::ZERO; ATHLETES];
        let r = &mut g.runners[0];
        r.grounded = true;
        r.ride.frame = 1;
        r.p = Vec3::ZERO;
        tilt[0] = v(0., 0.015, 0.);
        bodies[0] = Some(Transform::from_xyz(0., 0.127, 0.));
        detail.sample(&g, &bodies, &tilt, Vec3::ZERO, DT);
        assert_eq!(detail.wheels.len(), 4);
        for w in &detail.wheels {
            assert!((w.tf.translation.y - Layout::new(1).radius - 0.112).abs() < 1e-5);
        }
        let phase = detail.state[0].phase;
        bodies[0].as_mut().unwrap().translation.z = -0.02;
        detail.sample(&g, &bodies, &tilt, Vec3::ZERO, DT);
        assert_ne!(detail.state[0].phase, phase);
    }
    #[test]
    fn detail_pool_skips_broken_sides_and_retired_bodies() {
        let mut g = Match::with_teams(Mode::Convoy, accelerated::format::Teams::new(64).unwrap());
        let mut detail = Detail::default();
        let mut bodies = [None; ATHLETES];
        for (i, b) in bodies.iter_mut().enumerate() {
            let r = &mut g.runners[i];
            r.ride.frame = 4;
            r.p = Vec3::X * (i as f32 * 0.14);
            *b = Some(Transform::from_translation(r.p));
        }
        detail.sample(&g, &bodies, &[Vec3::ZERO; ATHLETES], Vec3::ZERO, DT);
        assert_eq!(detail.wheels.len(), pool(128));
        assert_eq!(detail.wheels.len(), 80);
        assert!(detail.live(7) && !detail.live(8));
        bodies[1] = None;
        g.runners[0].ride.lost = 1;
        detail.sample(&g, &bodies, &[Vec3::ZERO; ATHLETES], Vec3::ZERO, DT);
        assert_eq!(detail.wheels.len(), 75);
        assert!(detail.wheels[..5].iter().all(|w| w.tf.translation.x > 0.));
        assert!(detail.live(8) && !detail.live(1));
        g.runners[0].ride.lost = 3;
        detail.sample(&g, &bodies, &[Vec3::ZERO; ATHLETES], Vec3::ZERO, DT);
        assert!(!detail.live(0));
        assert_eq!(detail.wheels.len(), 80);
        g.mode = Mode::Practice;
        detail.sample(&g, &bodies, &[Vec3::ZERO; ATHLETES], Vec3::ZERO, DT);
        assert!(detail.wheels.is_empty() && detail.state.is_empty());
    }
}
