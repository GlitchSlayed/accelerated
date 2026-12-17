//! Freight airframes are original ring-service vehicles, not scaled copies of
//! one hull. Each keeps the existing five mesh slots and four breakable groups.
//! Geometry is cosmetic; it does not change the simulation's contact proxy.
use crate::geo::*;
use bevy::prelude::*;
use std::f32::consts::TAU;

const FRAME: u32 = 0x222b2d;
const GASKET: u32 = 0x121b1f;
const EDGE: u32 = 0x80908d;
const WINDOW: u32 = 0x132e37;

#[derive(Clone, Copy)]
struct Airframe {
    mark: usize,
    width: f32,
    length: f32,
    duct: Vec3,
    radius: f32,
    cabin: Vec3,
    cabin_z: f32,
    roof: u32,
    trim: u32,
}

fn frame(id: usize) -> Airframe {
    match id {
        // Lark has a long pointed cell, high aft fans, and a compact hood.
        6 => Airframe {
            mark: 7,
            width: 0.51,
            length: 1.61,
            duct: v(1.29, 1.19, 0.31),
            radius: 0.38,
            cabin: v(0.66, 0.238, 0.99),
            cabin_z: -0.53,
            roof: 0x728186,
            trim: 0xe2c291,
        },
        // Harbor is an enclosed ferry: a wide, pale passenger cabin and ducts
        // tucked low against the mid-body.
        7 => Airframe {
            mark: 8,
            width: 0.84,
            length: 1.53,
            duct: v(1.61, 0.86, 0.16),
            radius: 0.49,
            cabin: v(1.36, 0.46, 1.84),
            cabin_z: 0.01,
            roof: 0xa4a99b,
            trim: 0xf4ba72,
        },
        // Cinder has low forward fans to clear the tall cast cooling fins.
        8 => Airframe {
            mark: 9,
            width: 0.76,
            length: 1.45,
            duct: v(1.53, 0.73, -0.56),
            radius: 0.47,
            cabin: v(1.08, 0.38, 1.04),
            cabin_z: -0.46,
            roof: 0x8d7d68,
            trim: 0xff8961,
        },
        _ => unreachable!("not an airframe"),
    }
}

pub(super) fn build(side: usize, id: usize, module: usize, far: bool) -> Model {
    let f = frame(id);
    let paint = [0x23515b, 0x83392f][side];
    let signal = accent(side);
    let mut m = Model::default();
    match module {
        0 => f.hull(&mut m, paint, signal, far),
        1 | 2 => f.spar(
            &mut m,
            if module == 1 { -1. } else { 1. },
            paint,
            signal,
            far,
        ),
        3 => f.tail(&mut m, paint, signal, far),
        4 => f.canopy(&mut m, paint, far),
        _ => unreachable!("not a Freight module"),
    }
    if !far {
        m.soften();
    }
    m
}

impl Airframe {
    fn hull(self, m: &mut Model, paint: u32, signal: u32, far: bool) {
        let w = self.width;
        let l = self.length;
        if far {
            m.hull(
                v(0., 0.54, -0.04),
                v(2. * w, 0.49, 2. * l),
                if self.mark == 7 { 0.85 } else { 0.55 },
                0.87,
                Vec3::Z * 0.038,
                paint,
            );
            return;
        }
        m.loft(
            v(0., 0.53, 0.),
            &[
                [-0.24, w * 0.29, l * 0.78, 0.075],
                [-0.16, w * 0.73, l * 0.93, 0.025],
                [0.01, w, l, -0.065],
                [0.19, w * 0.94, l * 0.89, 0.008],
                [0.25, w * 0.74, l * 0.75, 0.07],
            ],
            if self.mark == 7 { 0.83 } else { 0.51 },
            paint,
        );
        // Lower folded tray, separated from the ceramic prow by a narrow seam.
        m.loft(
            v(0., 0.39, 0.01),
            &[
                [-0.15, w * 0.28, l * 0.72, 0.09],
                [-0.095, w * 0.48, l * 0.84, 0.04],
                [-0.009, w * 0.81, l * 0.91, 0.012],
                [0.062, w * 0.84, l * 0.92, 0.015],
            ],
            0.56,
            FRAME,
        );
        for side in [-1., 1.] {
            let p = |x: f32, y: f32, z: f32| v(x * w * side, y, z * l);
            m.plate(
                &[
                    p(0.06, 0.71, -0.96),
                    p(0.42, 0.71, -0.94),
                    p(0.83, 0.82, -0.46),
                    p(0.23, 0.84, -0.28),
                ],
                Vec3::NEG_Y * 0.08,
                self.roof,
            );
            m.beam(
                p(0.29, 0.74, -0.89),
                p(0.54, 0.80, -0.61),
                0.067,
                0.024,
                GASKET,
                1.,
            );
            m.glow(p(0.30, 0.755, -0.88), p(0.51, 0.807, -0.64), 0.022, signal);
            m.beam(
                p(1.005, 0.565, -0.55),
                p(1.025, 0.545, 0.59),
                0.053,
                0.084,
                FRAME,
                1.,
            );
            for k in 0..7 {
                let z = -0.04 + k as f32 * 0.077;
                m.beam(
                    p(0.92, 0.687, z),
                    p(0.979, 0.633, z + 0.048),
                    0.024,
                    0.019,
                    if k == 0 { self.trim } else { EDGE },
                    0.9,
                );
            }
            // Folded access skirt and a recessed row of louvers. The fuse
            // retainer on top is a separate piece from the cheek shell.
            let z = if self.mark == 7 { -0.04 } else { 0.12 };
            m.plate(
                &[
                    p(0.91, 0.633, z - 0.39),
                    p(1.041, 0.632, z - 0.15),
                    p(1.052, 0.597, z + 0.32),
                    p(0.968, 0.483, z + 0.41),
                    p(0.94, 0.432, z - 0.07),
                ],
                Vec3::X * (-side * 0.102),
                if self.mark == 9 { 0x655649 } else { 0x505d5f },
            );
            let face = p(1.06, 0.514, z + 0.109);
            m.hull(
                face,
                v(0.041, 0.137, l * 0.31),
                0.41,
                0.9,
                Vec3::Z * 0.056,
                GASKET,
            );
            for k in 0..8 {
                let t = face + v(side * 0.025, 0., (k as f32 - 3.5) * l * 0.035);
                m.beam(
                    t + v(0., -0.043, -0.012),
                    t + v(0., 0.045, 0.011),
                    0.013,
                    0.020,
                    if k == 0 { self.trim } else { EDGE },
                    0.83,
                );
            }
            for z in [-0.027, 0.251] {
                m.arc(
                    p(1.084, 0.596, z),
                    Vec3::X * side,
                    0.021,
                    0.015,
                    0.014,
                    [0., TAU],
                    6,
                    EDGE,
                    0.84,
                );
            }
            // Two segmented landing knees, inset from each detachable spar.
            for z in [-0.60, 0.52] {
                m.beam(
                    p(0.54, 0.39, z),
                    p(0.68, 0.23, z + 0.15),
                    0.087,
                    0.092,
                    EDGE,
                    0.77,
                );
                m.beam(
                    p(0.59, 0.21, z - 0.01),
                    p(0.74, 0.21, z + 0.24),
                    0.104,
                    0.039,
                    GASKET,
                    1.,
                );
            }
        }
    }

    fn spar(self, m: &mut Model, side: f32, paint: u32, signal: u32, far: bool) {
        let p = |x: f32, y: f32, z: f32| v(x * side, y, z);
        let duct = p(self.duct.x, self.duct.y, self.duct.z);
        let r = self.radius;
        let a = p(self.width * 0.82, 0.664, self.duct.z - 0.48);
        let b = p(self.width * 0.96, 0.65, self.duct.z + 0.51);
        let c = duct + p(-r * 0.69, -0.061, r * 0.62);
        let d = duct + p(-r * 0.49, -0.036, -r * 0.74);
        m.plate(&[a, b, c, d], Vec3::NEG_Y * 0.144, paint);
        let depth = if self.mark == 7 { 0.122 } else { 0.177 };
        m.arc(
            duct,
            Vec3::Y,
            r * 0.91,
            r * 0.23,
            depth,
            [0., TAU],
            if far { 10 } else { 32 },
            FRAME,
            1.,
        );
        if far {
            m.beam(
                duct + Vec3::X * -r * 0.78,
                duct + Vec3::X * r * 0.78,
                0.1,
                0.048,
                self.roof,
                1.,
            );
            return;
        }
        // Mechanical divisions on the sidewalls read from a chase camera,
        // unlike top-only decoration. Rounded edge seams are cut in geometry.
        for k in 0..12 {
            let angle = TAU * k as f32 / 12.;
            m.arc(
                duct - Vec3::Y * 0.004,
                Vec3::Y,
                r * 1.025,
                0.033,
                depth * 0.71,
                [angle, angle + 0.395],
                4,
                if (k + self.mark).is_multiple_of(4) {
                    0x6b736b
                } else {
                    0x3c484a
                },
                1.,
            );
        }
        m.arc(
            duct - Vec3::Y * (depth * 0.46),
            Vec3::Y,
            r * 0.999,
            0.023,
            0.024,
            [0., TAU],
            32,
            EDGE,
            0.86,
        );
        m.plate(
            &[
                a + v(0., 0.016, 0.178),
                a.lerp(d, 0.78) + Vec3::Y * 0.04,
                b.lerp(c, 0.73) + v(0., 0.041, -0.076),
                b + v(0., 0.026, -0.134),
            ],
            Vec3::NEG_Y * 0.044,
            self.roof,
        );
        m.beam(
            a - Vec3::Y * 0.088,
            duct + p(-r * 0.72, -0.122, -r * 0.26),
            0.195,
            0.091,
            EDGE,
            0.81,
        );
        m.beam(
            b - Vec3::Y * 0.089,
            duct + p(-r * 0.59, -0.12, r * 0.52),
            0.136,
            0.076,
            GASKET,
            1.,
        );
        for k in 0..8 {
            let angle = TAU * k as f32 / 8.;
            m.arc(
                duct + Vec3::Y * 0.091,
                Vec3::Y,
                r * 0.91,
                r * 0.22,
                0.066,
                [angle + 0.031, angle + 0.68],
                5,
                if k == 2 || k == 6 {
                    self.trim
                } else {
                    self.roof
                },
                1.,
            );
        }
        m.arc(
            duct + Vec3::Y * 0.063,
            Vec3::Y,
            r * 0.795,
            0.027,
            0.034,
            [0., TAU],
            32,
            signal,
            2.05,
        );
        m.arc(
            duct + Vec3::Y * 0.016,
            Vec3::Y,
            r * 0.18,
            r * 0.333,
            0.118,
            [0., TAU],
            16,
            EDGE,
            0.97,
        );
        // Recessed impeller assembly. In a distant view it collapses to a
        // single crossbar rather than adding another live or networked actor.
        for k in 0..9 {
            let a = TAU * k as f32 / 9.;
            let rad = |d: f32, y: f32, radius: f32| {
                duct + v((a + d).cos() * radius, y, (a + d).sin() * radius)
            };
            m.plate(
                &[
                    rad(0.02, 0.026, r * 0.17),
                    rad(0.22, 0.044, r * 0.76),
                    rad(0.51, -0.017, r * 0.72),
                    rad(0.43, 0., r * 0.18),
                ],
                Vec3::NEG_Y * 0.022,
                if k == 0 { EDGE } else { SLATE },
            );
        }
        m.glow(
            duct + p(r, -0.007, -0.063),
            duct + p(r, -0.007, 0.063),
            0.037,
            signal,
        );
        if self.mark == 9 {
            m.plate(
                &[
                    duct + p(r * 0.68, -0.092, -r * 0.56),
                    duct + p(r * 0.94, 0.32, -r * 0.2),
                    duct + p(r * 0.91, 0.32, r * 0.3),
                    duct + p(r * 0.53, -0.079, r * 0.82),
                ],
                p(0.073, 0., 0.),
                self.roof,
            );
        }
    }

    fn tail(self, m: &mut Model, paint: u32, signal: u32, far: bool) {
        let z = self.length * 0.93;
        let w = self.width;
        m.hull(
            v(0., 0.59, z),
            v(w * 1.39, 0.27, 0.42),
            0.7,
            0.78,
            Vec3::Z * 0.12,
            FRAME,
        );
        m.glow(
            v(-w * 0.55, 0.61, z + 0.237),
            v(w * 0.55, 0.61, z + 0.237),
            0.043,
            signal,
        );
        if self.mark == 9 {
            for x in [-0.43, 0.43] {
                let x = x * w;
                m.plate(
                    &[
                        v(x, 0.61, z - 0.52),
                        v(x, 1.29, z - 0.04),
                        v(x, 1.26, z + 0.31),
                        v(x, 0.64, z + 0.25),
                    ],
                    v(x.signum() * 0.13, 0., 0.),
                    paint,
                );
            }
        }
        if far {
            return;
        }
        for f in [-1., 1.] {
            m.hull(
                v(w * f * 0.46, 0.68, z - 0.18),
                v(w * 0.34, 0.107, 0.45),
                0.33,
                0.91,
                Vec3::Z * 0.078,
                self.roof,
            );
            m.arc(
                v(w * f * 0.46, 0.505, z + 0.207),
                Vec3::Z,
                0.109,
                0.045,
                0.11,
                [0., TAU],
                19,
                EDGE,
                0.94,
            );
            for k in 0..5 {
                let x = (0.047 + k as f32 * 0.058) * f;
                m.beam(
                    v(x, 0.53, z + 0.22),
                    v(x, 0.65, z + 0.25),
                    0.018,
                    0.026,
                    GASKET,
                    0.83,
                );
            }
        }
    }

    fn canopy(self, m: &mut Model, paint: u32, far: bool) {
        let p = v(0., 0.77 + self.cabin.y / 2., self.cabin_z);
        let l = self.cabin.z;
        let w = self.cabin.x;
        let y = p.y + self.cabin.y * 0.5;
        m.hull(
            p,
            self.cabin,
            0.42,
            if self.mark == 7 { 0.60 } else { 0.74 },
            Vec3::Z * (l * if self.mark == 7 { 0.25 } else { 0.11 }),
            WINDOW,
        );
        if far {
            return;
        }
        m.hull(
            v(0., y + 0.014, self.cabin_z + l * 0.127),
            v(w * 0.722, 0.057, l * 0.62),
            0.51,
            0.89,
            Vec3::Z * 0.046,
            self.roof,
        );
        let spine = self.cabin_z + l * 0.15;
        m.hull(
            v(0., y + 0.054, spine),
            v(w * 0.38, 0.046, l * 0.42),
            0.35,
            0.84,
            Vec3::Z * 0.081,
            FRAME,
        );
        for k in 0..6 {
            let z = spine + (k as f32 - 2.5) * l * 0.058;
            m.beam(
                v(-w * 0.157, y + 0.079, z),
                v(w * 0.157, y + 0.079, z),
                0.017,
                0.021,
                if k == 0 { self.trim } else { EDGE },
                0.88,
            );
        }
        for f in [-1., 1.] {
            let x = |n: f32| w * n * f;
            let z = |n: f32| self.cabin_z + l * n;
            m.beam(
                v(x(0.49), 0.775, z(-0.33)),
                v(x(0.33), y + 0.018, z(-0.28)),
                0.049,
                0.044,
                paint,
                1.,
            );
            m.beam(
                v(x(0.51), 0.819, z(-0.36)),
                v(x(0.51), 0.819, z(0.34)),
                0.057,
                0.068,
                GASKET,
                1.,
            );
            let count = if self.mark == 8 { 4 } else { 2 };
            for k in 0..count {
                let z = z(-0.171 + k as f32 * 0.141);
                m.beam(
                    v(x(0.496), 0.838, z),
                    v(x(0.373), y + 0.003, z + 0.091),
                    0.029,
                    0.026,
                    0x596968,
                    1.,
                );
            }
            m.beam(
                v(x(0.348), y + 0.04, z(-0.13)),
                v(x(0.348), y + 0.04, z(0.32)),
                0.037,
                0.013,
                self.trim,
                1.,
            );
            let mut stencil = Model::default();
            crate::viaduct::digit(&mut stencil, Vec3::ZERO, self.mark, 0.106, self.trim);
            m.add(
                stencil,
                v(x(0.509), 0.819, z(0.275)),
                Quat::from_rotation_y(f * TAU / 4.),
                Vec3::ONE,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn airframes_have_distinct_bounded_near_and_far_silhouettes() {
        let mut silhouettes = HashSet::new();
        for id in [6, 7, 8] {
            let mut near_total = 0;
            let mut far_total = 0;
            let mut outline = Vec::new();
            for module in 0..5 {
                let close = build(0, id, module, false);
                let ember = build(1, id, module, false);
                let far = build(0, id, module, true);
                assert_eq!(close.points(), ember.points(), "livery changed geometry");
                assert!(!far.points().is_empty(), "lost a module at distance");
                assert!(
                    far.points().len() < close.points().len(),
                    "LOD did not reduce detail"
                );
                for p in close.points().iter().chain(far.points()) {
                    assert!(
                        p[0].abs() <= 2.28 && (0.15..=1.54).contains(&p[1]) && p[2].abs() <= 1.94,
                        "frame {id}, module {module}: {p:?}"
                    );
                    if module == 1 || module == 2 {
                        assert!(
                            if module == 1 { p[0] < 0. } else { p[0] > 0. },
                            "side geometry crossed its damage seam"
                        );
                    }
                }
                for axis in 0..3 {
                    let lo = close
                        .points()
                        .iter()
                        .map(|p| p[axis])
                        .fold(f32::INFINITY, f32::min);
                    let hi = close
                        .points()
                        .iter()
                        .map(|p| p[axis])
                        .fold(f32::NEG_INFINITY, f32::max);
                    outline.push(((lo * 100.).round() as i32, (hi * 100.).round() as i32));
                }
                near_total += close.points().len() / 3;
                far_total += far.points().len() / 3;
            }
            assert!(
                far_total <= 430 && near_total <= 13_000,
                "frame {id}: {far_total} / {near_total}"
            );
            assert!(silhouettes.insert(outline), "shared outline for {id}");
        }
    }
}
