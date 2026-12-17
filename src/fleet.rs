//! Original modular freight craft. Every vehicle has four detachable visual
//! sections, shared per paint and frame, independent of the motion proxy.
#[path = "airframe.rs"]
mod airframe;

use crate::{
    gear::{GROUND, Layout},
    geo::*,
};
use accelerated::convoy::{Drive, FLEET};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub const PARTS: usize = 5;
#[derive(Resource, Default)]
pub struct Library(pub Vec<[Handle<Mesh>; PARTS]>, Vec<Rolling>);
struct Rolling {
    wheel: Handle<Mesh>,
    sides: [Handle<Mesh>; 2],
}
impl Library {
    pub fn bake(meshes: &mut Assets<Mesh>) -> Self {
        let mut all = Vec::new();
        for sample in 0..4 {
            let side = sample % 2;
            for frame in 0..FLEET.len() {
                all.push(std::array::from_fn(|part| {
                    meshes.add(
                        if sample < 2 {
                            build(side, frame, part)
                        } else {
                            distant(side, frame, part)
                        }
                        .finish(),
                    )
                }));
            }
        }
        let mut detail = vec![];
        for side in 0..2 {
            for frame in GROUND {
                detail.push(Rolling {
                    wheel: meshes.add(Layout::new(frame).wheel(side).finish()),
                    sides: std::array::from_fn(|i| {
                        meshes.add(module(side, frame, 1 + i, true).finish())
                    }),
                });
            }
        }
        Self(all, detail)
    }
    fn rolling(&self, side: usize, frame: usize) -> &Rolling {
        &self.1[side * GROUND.len() + GROUND.iter().position(|&i| i == frame).unwrap()]
    }
    pub fn wheel(&self, side: usize, frame: usize) -> &Handle<Mesh> {
        &self.rolling(side, frame).wheel
    }
    pub fn rail(&self, side: usize, frame: usize, part: usize) -> &Handle<Mesh> {
        &self.rolling(side, frame).sides[part - 1]
    }
    pub fn get(&self, side: usize, frame: u8, module: usize, far: bool) -> &Handle<Mesh> {
        &self.0[(side + usize::from(far) * 2) * FLEET.len() + frame as usize][module]
    }
}
pub fn build(side: usize, index: usize, part: usize) -> Model {
    module(side, index, part, false)
}
fn module(side: usize, index: usize, part: usize, rolling: bool) -> Model {
    match FLEET[index].drive {
        Drive::Air => airframe::build(side, index, part, false),
        Drive::Skate => crate::skate::build(side, index, part),
        Drive::Track if part == 3 => road_tail(side, index),
        Drive::Track => crate::road::build(side, index, part, rolling),
    }
}

// The rolling frames retain their existing shared tail connector.
fn road_tail(side: usize, index: usize) -> Model {
    let (span, long, ceramic) = match index {
        0 => (0.56, 1.31, 0xa4a897),
        1 => (0.74, 1.26, 0x68767b),
        2 => (0.79, 1.41, 0x838a76),
        4 => (0.88, 1.39, 0x99866f),
        _ => unreachable!("not a road frame"),
    };
    let mut m = Model::default();
    let y = 0.43;
    let flare = accent(side);
    m.contour(
        v(0., y + 0.053, long * 0.896),
        v(span * 1.71, 0.353, 0.296),
        INK,
    );
    for f in [-1., 1.] {
        let p = v(f * span * 0.523, y + 0.05, long * 0.896 + 0.152);
        m.ring(p, Vec3::Z, 0.135, 0.047, STEEL, 1.);
        m.ring(p + Vec3::Z * 0.012, Vec3::Z, 0.098, 0.043, flare, 3.);
        m.bar(p - Vec3::X * 0.072, p + Vec3::X * 0.072, 0.036, STEEL);
    }
    for k in -2..=2 {
        m.glow(
            v(k as f32 * 0.051, y + 0.143, long * 0.896 + 0.152),
            v(k as f32 * 0.051, y - 0.05, long * 0.896 + 0.152),
            0.024,
            flare,
        );
    }
    let light = flare;
    let seam = 0x122027;
    let steel = 0x657273;
    let ztail = long * 0.896;
    for f in [-1., 1.] {
        let x = span * f;
        let base = v(x * 0.523, y + 0.05, ztail + 0.152);
        m.arc(
            base,
            Vec3::Z,
            0.171,
            0.065,
            0.233,
            [0., TAU],
            32,
            0x394348,
            1.,
        );
        m.arc(
            base + Vec3::Z * 0.124,
            Vec3::Z,
            0.174,
            0.038,
            0.035,
            [0., TAU],
            36,
            ceramic,
            1.,
        );
        for i in 0..11 {
            let t = TAU * i as f32 / 11.;
            m.arc(
                base + Vec3::Z * 0.101,
                Vec3::Z,
                0.205,
                0.044,
                0.102,
                [t, t + 0.421],
                4,
                steel,
                1.,
            );
        }
        m.arc(
            base + Vec3::Z * 0.103,
            Vec3::Z,
            0.123,
            0.018,
            0.021,
            [0., TAU],
            40,
            light,
            2.4,
        );
        m.hull(
            base + v(0., 0.247, -0.18),
            v(0.5, 0.092, 0.441),
            0.32,
            0.85,
            Vec3::Z * 0.064,
            ceramic,
        );
        for k in 0..4 {
            let z = -0.279 + 0.071 * k as f32;
            m.beam(
                base + v(-0.147, 0.301, z),
                base + v(0.147, 0.301, z),
                0.039,
                0.028,
                seam,
                1.,
            );
        }
        let edge = base + v(0.235 * f, 0.153, 0.022);
        m.hull(edge, v(0.168, 0.114, 0.143), 0.315, 0.9, Vec3::ZERO, seam);
        m.glow(
            edge + v(-0.064, 0., 0.078),
            edge + v(0.064, 0., 0.078),
            0.031,
            0xff5833,
        );
    }
    m.soften();
    m
}

// Keep a coherent silhouette and damaged groups beyond the close detail range.
pub fn distant(side: usize, index: usize, part: usize) -> Model {
    let mut m = Model::default();
    if FLEET[index].drive == Drive::Air {
        return airframe::build(side, index, part, true);
    }
    let c = [0x2a7377, 0xa34633][side];
    match part {
        0 => m.hull(
            v(0., 0.566, 0.),
            v(1.264, 0.462, 2.62),
            0.51,
            0.86,
            Vec3::ZERO,
            c,
        ),
        1 | 2 => {
            let f = if part == 1 { -1. } else { 1. };
            m.hull(
                v(0.727 * f, 0.417, 0.),
                v(0.41, 0.568, 2.139),
                0.33,
                0.96,
                Vec3::ZERO,
                0x2c333a,
            );
        }
        3 => m.glow(
            v(-0.381, 0.537, 1.312),
            v(0.381, 0.537, 1.312),
            0.104,
            accent(side),
        ),
        _ => m.hull(
            v(0., 0.942, 0.027),
            v(0.809, 0.525, 0.958),
            0.43,
            0.61,
            Vec3::Z * 0.156,
            INK,
        ),
    }
    m
}

/// Short fan of amber flecks where two skates brush. No extra replicated entities.
pub fn scrape() -> Model {
    let mut m = Model::default();
    for n in 0..35 {
        let angle = n as f32 * 2.399963;
        let d = 0.35 + 0.63 * (n * 17 % 29) as f32 / 29.;
        let at = v(
            angle.cos() * d,
            0.05 + 0.61 * (n * 11 % 19) as f32 / 19.,
            angle.sin() * d,
        );
        let tip = at + v(angle.cos(), 0.23 + 0.7 * angle.cos(), angle.sin()) * (0.04 + 0.125 * d);
        let color = if n % 4 == 1 { 0xfff2cc } else { 0xff9449 };
        m.beam(at, tip, 0.016, 0.012, color, 4.8);
    }
    m
}

/// Filter world velocity changes once per visible craft, not once per
/// attached module. It never contributes forces to the shared simulation.
#[derive(Default, Clone, Copy)]
struct Suspension {
    previous: Option<(u8, Vec3)>,
    displacement: Vec3,
    velocity: Vec3,
}
#[derive(Default)]
pub struct Springs(Vec<Suspension>);

impl Springs {
    pub fn sample(
        &mut self,
        game: &accelerated::sim::Match,
        dt: f32,
        enabled: bool,
    ) -> [Vec3; accelerated::sim::ATHLETES] {
        use accelerated::sim::{ATHLETES, Mode};
        if !enabled || game.mode != Mode::Convoy {
            self.0.clear();
            return [Vec3::ZERO; ATHLETES];
        }
        self.0.resize(game.count(), Suspension::default());
        let mut out = [Vec3::ZERO; ATHLETES];
        for (i, spring) in self.0.iter_mut().enumerate() {
            let r = game.runners[i];
            if !game.active(i) || r.ride.driver.is_some() {
                *spring = Suspension::default();
                continue;
            }
            let local = Quat::from_rotation_y(-(-r.aim.x).atan2(-r.aim.z));
            let drift = local * r.v;
            let last = match spring.previous {
                Some((id, v)) if id == r.ride.frame => v,
                _ => {
                    *spring = Suspension::default();
                    r.v
                }
            };
            let step = dt.clamp(0.0001, 0.0667);
            let a = local * (r.v - last) / step;
            let (side, up, tilt) = match r.ride.spec().drive {
                Drive::Track => (0.0008, 0.0008, 0.0001),
                Drive::Skate => (0.0029, 0.0, 0.00025),
                Drive::Air => (0.0062, 0.0071, 0.00034),
            };
            let target = v(
                (-a.z * 0.00066 + up * drift.y).clamp(-0.084, 0.084),
                (-a.y * tilt).clamp(-0.043, 0.036),
                (-side * drift.x - a.x * 0.00051).clamp(-0.18, 0.18),
            );
            // Closed-form critically damped spring; stable under long frames.
            let omega = 18.;
            let decay = (-omega * step).exp();
            let dx = spring.displacement - target;
            let impulse = spring.velocity + dx * omega;
            spring.displacement = target + (dx + impulse * step) * decay;
            spring.velocity = (spring.velocity - impulse * (omega * step)) * decay;
            spring.previous = Some((r.ride.frame, r.v));
            out[i] = spring.displacement;
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use accelerated::sim::{Match, Mode};
    #[test]
    fn suspension_is_bounded_resets_on_frame_change_and_respects_comfort() {
        let mut game = Match::new(Mode::Convoy);
        let mut springs = Springs::default();
        game.runners[0].ride.frame = 6;
        game.runners[0].v = Vec3::X * 29.;
        let before = game.runners[0].p;
        for dt in [0.005, 0.012, 0.015, 0.08, 0.13] {
            let d = springs.sample(&game, dt, true)[0];
            assert!(d.z < 0. && d.is_finite() && d.length() < 0.22);
        }
        assert_eq!(before, game.runners[0].p);
        game.runners[0].ride.frame = 2;
        game.runners[0].v = Vec3::ZERO;
        assert_eq!(springs.sample(&game, 0.015, true)[0], Vec3::ZERO);
        game.runners[0].v = Vec3::Y * 19.;
        assert_eq!(springs.sample(&game, 0.02, false)[0], Vec3::ZERO);
    }
}
