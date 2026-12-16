//! The Sign Office's light counters. One local readout, three distinct castings.
//! These details only read the visual owner's replicated heat.
use crate::geo::*;
use accelerated::{circuit::Rhythm, sim::Rig};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const WAX: u32 = 0x928e80;
const GRAPHITE: u32 = 0x21282d;
const SHADOW: u32 = 0x0c1518;
const CHALK: u32 = 0xd0d9cd;
const ALLOY: u32 = 0x727f81;
const STAMP: u32 = 0xae6829;

pub const PIXELS: u8 = 10;
pub const WARNING: u8 = 215;
const CENTER: Vec3 = Vec3::new(0., 0.162, 0.297);
const RADIUS: f32 = 0.042;
const SPACING: f32 = 0.414;
fn sector(i: u8) -> [f32; 2] {
    let start = PI * 0.5 + SPACING * 0.5 * (PIXELS as f32 - 2. * i as f32);
    [start - SPACING + 0.032, start - 0.032]
}
pub fn segment(i: u8) -> Model {
    let mut lamp = Model::default();
    let tint = match i {
        0..=5 => 0x7befe6,
        6 | 7 => 0xffb831,
        _ => 0xff4128,
    };
    lamp.arc(
        CENTER + Vec3::Z * 0.006,
        Vec3::Z,
        RADIUS,
        0.012,
        0.005,
        sector(i),
        5,
        tint,
        3.4,
    );
    lamp
}
pub fn lit(state: Rhythm, i: u8) -> bool {
    // The gauge has ten increments; the last two are a shared hot zone.
    // Light both at the exact threshold of the HUD's vent warning.
    let units = if state.heat >= WARNING {
        10
    } else {
        (u16::from(state.heat) * 8).div_ceil(u16::from(WARNING)) as u8
    };
    i < units
}
fn cleat(m: &mut Model, center: Vec3, axis: Vec3, r: f32) {
    m.arc(
        center,
        axis,
        r,
        r * 0.48,
        r * 0.31,
        [0., TAU],
        12,
        SHADOW,
        1.,
    );
    m.arc(
        center + axis * r * 0.24,
        axis,
        r * 0.56,
        r * 0.52,
        r * 0.29,
        [0., TAU],
        6,
        ALLOY,
        1.,
    );
}
/// An inset face, like a late shift rail clock. The middle mark is an
/// identity, never a fixed fake charge or ammunition count.
pub fn face(m: &mut Model, rig: Rig, light: u32) {
    m.contour(v(0., 0.163, 0.25), v(0.194, 0.15, 0.063), GRAPHITE);
    m.contour(v(0., 0.16, 0.269), v(0.179, 0.136, 0.034), 0x465252);
    m.contour(v(0., 0.161, 0.277), v(0.168, 0.115, 0.025), SHADOW);
    for (z, r, w, d, c) in [
        (-0.011, 0.036, 0.067, 0.02, SHADOW),
        (-0.004, 0.058, 0.009, 0.021, GRAPHITE),
        (0.003, 0.06, 0.004, 0.007, ALLOY),
        (-0.002, 0.028, 0.005, 0.008, GRAPHITE),
    ] {
        m.arc(CENTER + Vec3::Z * z, Vec3::Z, r, w, d, [0., TAU], 44, c, 1.);
    }
    for i in 0..PIXELS {
        m.arc(
            CENTER,
            Vec3::Z,
            RADIUS,
            0.012,
            0.004,
            sector(i),
            5,
            if i >= 8 { 0x502e20 } else { 0x344748 },
            1.,
        );
    }
    let p = |x, y| CENTER + v(x, y, 0.003);
    match rig {
        Rig::Glint => {
            m.beam(p(-0.014, -0.011), p(0., 0.013), 0.006, 0.007, light, 3.);
            m.beam(p(0., 0.013), p(0.014, -0.011), 0.006, 0.007, light, 3.);
        }
        Rig::Chorus => {
            for i in -1..=1 {
                let x = i as f32 * 0.012;
                m.beam(
                    p(x, -0.012),
                    p(x, if i == 0 { 0.017 } else { 0.008 }),
                    0.006,
                    0.006,
                    light,
                    3.,
                );
            }
        }
        _ => m.arc(
            p(0., 0.),
            Vec3::Z,
            0.014,
            0.006,
            0.004,
            [0., TAU],
            24,
            light,
            3.,
        ),
    }
    for s in [-1., 1.] {
        m.contour(v(s * 0.071, 0.162, 0.286), v(0.023, 0.093, 0.027), GRAPHITE);
        for y in [-0.035, 0.035] {
            cleat(m, p(s * 0.071, y), Vec3::Z, 0.0068);
        }
        for i in -1..=1 {
            let h = i as f32 * 0.009;
            m.bar(p(s * 0.069, h), p(s * 0.078, h + 0.0018), 0.0027, ALLOY);
        }
    }
    for i in -2..=2 {
        let x = i as f32 * 0.01;
        m.bar(
            p(x, -0.045),
            p(x, -0.035),
            0.0035,
            if i == 0 { STAMP } else { WAX },
        );
    }
}

fn branch(m: &mut Model, p: Vec3, q: Vec3, w: f32, h: f32, c: u32) {
    let mut strip = Model::default();
    let l = p.distance(q);
    strip.loft(
        Vec3::ZERO,
        &[
            [0., w * 0.69, h * 0.64, 0.],
            [0.007, w, h, 0.],
            [l - 0.011, w, h, 0.],
            [l, w * 0.71, h * 0.73, 0.],
        ],
        0.51,
        c,
    );
    m.add(
        strip,
        p,
        Quat::from_rotation_arc(Vec3::Y, (q - p).normalize()),
        Vec3::ONE,
    )
}
/// Different shops reuse the counter, not the silhouette. Glint has a brass
/// ticket comb, Chorus lifts three ceramic fins and Aureole carries a low
/// furnace return. Each array is recognisable even without its color.
pub fn castings(m: &mut Model, rig: Rig, side: usize) {
    let (span, light, count) = crate::prism::channels(side, rig);
    let paint = if side == 0 { 0x1d4e50 } else { 0x743c36 };
    let radius = if rig == Rig::Aureole { 0.148 } else { 0.102 };
    for i in 0..count {
        let z = -0.238 - (span - 0.209) * i as f32 / count as f32;
        let c = v(0., 0.146, z);
        m.arc(
            c - Vec3::Z * 0.031,
            Vec3::Z,
            radius,
            0.043,
            0.015,
            [0.215, 5.976],
            32,
            ALLOY,
            1.,
        );
        for j in 0..6 {
            let a = j as f32 * 0.94 + 0.32;
            m.arc(
                c,
                Vec3::Z,
                radius + 0.022,
                0.012,
                0.047,
                [a, a + 0.736],
                6,
                if j == 1 || j == 2 { paint } else { 0x4e5552 },
                1.,
            );
        }
        for s in [-1., 1.] {
            let p = c + v(0.078 * s, 0.094, 0.);
            cleat(m, p, Vec3::Y, 0.0095);
        }
    }

    for s in [-1., 1.] {
        let p = |x, y, z| v(s * x, y, z);
        // Wide enamel counter surround with a chamfer low on the return side.
        branch(
            m,
            p(0.101, 0.112, 0.242),
            p(0.102, 0.217, 0.198),
            0.018,
            0.041,
            GRAPHITE,
        );
        branch(
            m,
            p(0.099, 0.224, 0.207),
            p(0.117, 0.199, 0.039),
            0.018,
            0.028,
            ALLOY,
        );
        for (y, z) in [(0.179, 0.224), (0.132, 0.246), (0.155, 0.087)] {
            cleat(m, p(0.124, y, z), Vec3::X * s, 0.012);
        }
        m.plate(
            &[
                p(0.128, 0.089, 0.173),
                p(0.131, 0.166, 0.193),
                p(0.139, 0.157, 0.06),
                p(0.153, 0.091, -0.01),
                p(0.141, 0.071, 0.074),
            ],
            p(-0.023, -0.002, 0.),
            paint,
        );
        for j in 0..7 {
            let z = 0.136 - j as f32 * 0.018;
            let x = 0.137 + j as f32 * 0.002;
            m.beam(
                p(x, 0.094, z),
                p(x + 0.002, 0.121, z + 0.01),
                0.008,
                0.005,
                if j == 1 || j == 2 { STAMP } else { SHADOW },
                1.,
            );
        }
        match rig {
            Rig::Glint => {
                let q = |y, z| p(0.109, y, z);
                m.plate(
                    &[
                        q(0.232, -0.021),
                        q(0.287, -0.128),
                        q(0.264, -0.319),
                        q(0.226, -0.401),
                        q(0.188, -0.376),
                        q(0.197, -0.069),
                    ],
                    p(-0.046, -0.017, 0.),
                    0x777c72,
                );
                branch(
                    m,
                    p(0.098, 0.27, -0.121),
                    p(0.1, 0.252, -0.321),
                    0.017,
                    0.02,
                    GRAPHITE,
                );
                for k in 0..7 {
                    let t = k as f32;
                    let z = -0.118 - t * 0.028;
                    let y = 0.287 - 0.0027 * t;
                    m.beam(
                        p(0.082, y - 0.006, z),
                        p(0.124, y - 0.035, z - 0.021),
                        0.017,
                        0.009,
                        if k == 1 || k == 2 || k == 5 {
                            STAMP
                        } else {
                            GRAPHITE
                        },
                        1.,
                    );
                }
                m.beam(q(0.21, -0.373), q(0.236, -0.33), 0.009, 0.009, light, 2.7);
            }
            Rig::Chorus => {
                for k in 0..3 {
                    let z = -0.143 - k as f32 * 0.118;
                    let h = 0.336 - k as f32 * 0.013;
                    let c = [0xb7b4ac, 0x909695, 0x737a78][k];
                    let q = |x, y, d| p(x, y, z + d);
                    m.plate(
                        &[
                            q(0.117, 0.186, 0.02),
                            q(0.114, 0.283, 0.043),
                            q(0.086, h, -0.008),
                            q(0.081, h - 0.008, -0.084),
                            q(0.109, 0.204, -0.046),
                        ],
                        p(-0.032, -0.008, 0.),
                        c,
                    );
                    branch(
                        m,
                        q(0.067, h - 0.011, 0.),
                        q(0.065, h - 0.023, -0.082),
                        0.014,
                        0.012,
                        GRAPHITE,
                    );
                    m.beam(
                        q(0.081, h, 0.002),
                        q(0.074, h - 0.008, -0.068),
                        0.007,
                        0.005,
                        light,
                        3.,
                    );
                    m.beam(
                        q(0.121, 0.219, 0.01),
                        q(0.115, 0.272, 0.028),
                        0.009,
                        0.01,
                        GRAPHITE,
                        1.,
                    );
                }
                branch(
                    m,
                    p(0.119, 0.135, 0.107),
                    p(0.119, 0.157, -0.561),
                    0.021,
                    0.023,
                    0x575564,
                );
            }
            Rig::Aureole => {
                branch(
                    m,
                    p(0.137, 0.128, 0.041),
                    p(0.194, 0.157, -0.772),
                    0.023,
                    0.057,
                    GRAPHITE,
                );
                branch(
                    m,
                    p(0.157, 0.192, -0.225),
                    p(0.14, 0.217, -0.724),
                    0.028,
                    0.018,
                    0x996532,
                );
                for j in 0..7 {
                    let z = -0.252 - j as f32 * 0.066;
                    m.beam(
                        p(0.153, 0.237, z),
                        p(0.189, 0.168, z + 0.014),
                        0.026,
                        0.022,
                        if j == 2 || j == 5 { STAMP } else { ALLOY },
                        1.,
                    );
                }
                // Keep a window of sky above the center tick while focused.
                for r in [0.078, 0.093] {
                    m.arc(
                        v(0., 0.267, -0.008),
                        Vec3::Z,
                        r,
                        0.008,
                        0.012,
                        if s > 0. {
                            [-0.12, 0.87]
                        } else {
                            [PI - 0.87, PI + 0.12]
                        },
                        12,
                        WAX,
                        1.,
                    );
                }
                m.bar(p(0.079, 0.266, 0.012), p(0.087, 0.216, 0.031), 0.014, ALLOY);
            }
            _ => unreachable!(),
        }
    }
    // One real, engraved graduation per shop, separate from the active dial.
    for i in 0..count {
        let x = (i as f32 - (count as f32 - 1.) * 0.5) * 0.014;
        m.bar(v(x, 0.27, 0.177), v(x, 0.27, 0.188), 0.004, CHALK);
    }
    face(m, rig, light);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_starts_dark_tracks_heat_and_warns_with_the_hud() {
        let read = |heat| {
            (0..PIXELS)
                .filter(|i| lit(Rhythm { heat, ..default() }, *i))
                .count()
        };
        assert_eq!(read(0), 0);
        assert_eq!(read(1), 1);
        assert_eq!(read(214), 8);
        assert_eq!(read(215), 10);
        assert_eq!(read(255), 10);
        for h in 0..255 {
            assert!(read(h + 1) >= read(h));
        }
    }
}
