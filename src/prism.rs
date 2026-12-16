//! Lantern glass and tram ceramic for the league's two short-range light rigs.
//! These contours are art only. The match never uses mesh bounds for contact.
use crate::geo::*;
use accelerated::sim::Rig;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const IRON: u32 = 0x343c40;
const MIST: u32 = 0x7a898c;
const SILK: u32 = 0xcccfbf;
const RAIL: u32 = 0x12191e;
const COPPER: u32 = 0xb87648;
const ROSE: u32 = 0xff2e78;
const WINE: u32 = 0x41142a;

/// Braided sleeves and two raised bands. Shared silhouette, distinct thread.
fn braid(m: &mut Model, tint: u32) {
    m.loft(
        Vec3::ZERO,
        &[
            [-0.24, 0.033, 0.045, 0.004],
            [-0.226, 0.048, 0.051, 0.],
            [-0.196, 0.044, 0.048, 0.],
            [-0.11, 0.036, 0.041, 0.],
            [0.172, 0.036, 0.042, 0.],
            [0.204, 0.047, 0.054, 0.],
            [0.23, 0.042, 0.049, 0.],
        ],
        0.79,
        RAIL,
    );
    for i in 0..14 {
        let y = -0.18 + i as f32 * 0.026;
        let paint = if i == 1 || i == 12 { IRON } else { 0x24282a };
        m.loft(
            Vec3::Y * y,
            &[
                [0., 0.038, 0.043, 0.],
                [0.004, 0.041, 0.046, 0.],
                [0.021, 0.041, 0.046, 0.],
                [0.025, 0.038, 0.043, 0.],
            ],
            0.755,
            paint,
        );
        for s in [-1., 1.] {
            let p = v(s * 0.039, y + 0.008, -0.018);
            m.beam(
                p,
                p + v(0., 0.015, 0.036),
                0.005,
                0.005,
                if i % 4 == 0 { COPPER } else { IRON },
                1.,
            );
        }
    }
    for (y, r) in [(-0.211, 0.049), (0.191, 0.052)] {
        m.arc(
            Vec3::Y * y,
            Vec3::Y,
            r,
            0.013,
            0.023,
            [0., TAU],
            32,
            MIST,
            1.,
        );
        m.arc(
            Vec3::Y * y,
            Vec3::Y,
            r + 0.007,
            0.003,
            0.011,
            [0., TAU],
            32,
            IRON,
            1.,
        );
        for j in 0..6 {
            let a = j as f32 * PI / 3.;
            m.arc(
                Vec3::Y * y,
                Vec3::Y,
                r + 0.009,
                0.003,
                0.005,
                [a, a + 0.29],
                4,
                tint,
                1.65,
            );
        }
    }
}

/// Offset bands of a single continuous swept profile. Pink is restricted to
/// two thin light guides; polished planes carry the skyline on both faces.
fn silk(m: &mut Model, detail: bool) {
    let n = if detail { 48 } else { 7 };
    let profile = &[
        (0., -1., 0xff92bb, 4.2),
        (0.26, -0.86, ROSE, 6.9),
        (0.81, -0.53, 0xc7265b, 2.2),
        (1., -0.44, 0x50202e, 1.),
        (1., 0.22, 0x555562, 1.),
        (0.96, 0.56, MIST, 1.),
        (0.7, 0.93, IRON, 1.),
        (0., 1., IRON, 1.),
    ];
    let spine = |t: f32| v(0., 0.26 + 1.251 * t, 0.169 * t * t - 0.114 * t);
    let pt = |t: f32, s: f32, x: f32, z: f32| {
        let taper = 1. - 0.213 * t - 0.777 * ((t - 0.848) / 0.152).max(0.).powf(1.36);
        spine(t)
            + v(
                s * x * 0.022 * taper,
                0.,
                0.056 * (z * taper + (1. - taper) * 0.86),
            )
    };
    for j in 0..n {
        let a = j as f32 / n as f32;
        let b = (j + 1) as f32 / n as f32;
        let z = (a + b) * 0.5;
        let center = pt(z, 0., 0., 0.);
        for s in [-1., 1.] {
            let section = |m: &mut Model, x, y, xx, yy, c, g| {
                m.skin(
                    &[
                        pt(a, s, x, y),
                        pt(a, s, xx, yy),
                        pt(b, s, xx, yy),
                        pt(b, s, x, y),
                    ],
                    center,
                    c,
                    g,
                )
            };
            if !detail {
                section(m, 0., -1., 1., -0.39, ROSE, 3.);
                section(m, 1., -0.39, 0., 1., MIST, 1.);
                continue;
            }
            for w in profile.windows(2) {
                let (x, y, c, g) = w[0];
                section(m, x, y, w[1].0, w[1].1, c, g);
            }
            if j < 42 {
                section(m, 1.02, -0.38, 1.02, -0.26, WINE, 1.);
                section(m, 1.022, -0.35, 1.022, -0.31, ROSE, 5.5);
                section(m, 1.022, 0.147, 1.022, 0.19, 0x292732, 1.);
            }
            if j % 4 == 2 && j < 40 {
                let p = pt(a, s, 1.01, 0.4);
                m.beam(p, pt(b, s, 1.02, 0.38), 0.003, 0.006, 0xbdac87, 1.);
            }
        }
    }
}

pub fn nocturne(side: usize) -> Model {
    let mut m = Model::default();
    braid(&mut m, ROSE);
    silk(&mut m, true);
    // A broken clock face, indexed to the last departure. Its longer sector
    // curls back like the high arch of a station concourse.
    m.loft(
        Vec3::ZERO,
        &[
            [0.202, 0.04, 0.064, 0.],
            [0.22, 0.078, 0.082, 0.],
            [0.259, 0.081, 0.084, 0.],
            [0.276, 0.055, 0.077, 0.],
            [0.308, 0.031, 0.062, 0.],
            [0.336, 0.029, 0.058, 0.],
        ],
        0.57,
        IRON,
    );
    for y in [0.22, 0.253] {
        m.arc(
            Vec3::Y * y,
            Vec3::Y,
            0.093,
            0.042,
            0.016,
            [0., TAU],
            40,
            MIST,
            1.,
        );
        m.arc(
            Vec3::Y * y,
            Vec3::Y,
            0.111,
            0.012,
            0.022,
            [0., TAU],
            40,
            RAIL,
            1.,
        );
    }
    m.arc(
        Vec3::Y * 0.237,
        Vec3::Y,
        0.11,
        0.012,
        0.011,
        [0., TAU],
        48,
        ROSE,
        3.,
    );
    for t in 0..3 {
        let a = t as f32 * TAU / 3. + 0.16;
        let b = a + 1.74;
        let c = v(0., 0.239, 0.);
        m.arc(c, Vec3::Y, 0.128, 0.031, 0.057, [a, b], 23, IRON, 1.);
        m.arc(
            c + Vec3::Y * 0.024,
            Vec3::Y,
            0.132,
            0.039,
            0.019,
            [a + 0.021, b - 0.031],
            23,
            if t == 1 { COPPER } else { MIST },
            1.,
        );
        m.arc(
            c,
            Vec3::Y,
            0.144,
            0.006,
            0.013,
            [a + 0.13, b - 0.15],
            20,
            WINE,
            1.,
        );
        for i in 1..8 {
            let k = a + 0.193 * i as f32;
            m.arc(
                c,
                Vec3::Y,
                0.149,
                0.006,
                0.013,
                [k, k + 0.049],
                2,
                if i == 7 { ROSE } else { SILK },
                1.3,
            );
        }
    }
    for s in [-1., 1.] {
        let p = |y, z| v(0.032 * s, y, z);
        m.plate(
            &[
                p(0.282, 0.054),
                p(0.352, 0.038),
                p(0.403, 0.004),
                p(0.348, -0.025),
                p(0.283, -0.066),
            ],
            v(-0.017 * s, 0., 0.),
            0x3b3c42,
        );
        m.arc(
            p(0.313, -0.014),
            Vec3::X * s,
            0.017,
            0.007,
            0.01,
            [0., TAU],
            20,
            COPPER,
            1.,
        );
        m.arc(
            p(0.313, -0.014),
            Vec3::X * s,
            0.009,
            0.006,
            0.012,
            [0., TAU],
            16,
            accent(side),
            1.51,
        );
        for j in 0..6 {
            let y = 0.361 + j as f32 * 0.019;
            m.bar(
                v(0.022 * s, y, -0.021),
                v(0.023 * s, y + 0.015, 0.014),
                0.005,
                if j == 0 { MIST } else { IRON },
            );
        }
    }
    m
}

fn crescent(m: &mut Model, detail: bool, light: u32) {
    let center = v(0., 0.716, 0.233);
    let band = |m: &mut Model, x, r, w, h, a, b, n, c, g| {
        m.arc(center + Vec3::X * x, Vec3::X, r, w, h, [a, b], n, c, g)
    };
    if !detail {
        band(m, 0., 0.507, 0.106, 0.081, -1.15, 1.31, 9, IRON, 1.);
        band(m, 0., 0.577, 0.02, 0.026, -1.18, 1.31, 9, light, 3.);
        return;
    }
    band(m, 0., 0.46, 0.054, 0.052, -1.22, 1.28, 66, RAIL, 1.);
    band(m, 0., 0.426, 0.013, 0.033, -1.18, 1.24, 60, MIST, 1.);
    band(m, 0., 0.444, 0.007, 0.058, -1.19, 1.19, 56, light, 1.8);
    band(m, 0., 0.547, 0.026, 0.031, -1.21, 1.4, 62, IRON, 1.);
    band(m, 0., 0.571, 0.018, 0.02, -1.23, 1.41, 65, light, 3.3);
    band(m, 0., 0.582, 0.004, 0.013, -1.24, 1.418, 65, SILK, 2.);
    // Nine station panels surround the recessed express lane. Short returns
    // and different enamel batches keep the same silhouette on either team.
    for i in 0..9 {
        let a = -1.163 + 0.275 * i as f32;
        let b = a + 0.261;
        let color = match i {
            0 | 6 => 0xa99d83,
            4 => 0xb57531,
            1 | 3 | 8 => 0x737f7d,
            _ => 0x8a908b,
        };
        band(m, 0., 0.507, 0.09, 0.07, a, b, 8, IRON, 1.);
        for s in [-1., 1.] {
            band(
                m,
                s * 0.038,
                0.51,
                0.081,
                0.018,
                a + 0.018,
                b - 0.006,
                8,
                color,
                1.,
            );
            band(
                m,
                s * 0.047,
                0.521,
                0.05,
                0.005,
                a + 0.042,
                b - 0.009,
                7,
                0x454f4f,
                1.,
            );
            band(
                m,
                s * 0.05,
                0.538,
                0.005,
                0.002,
                a + 0.056,
                b - 0.016,
                6,
                SILK,
                1.,
            );
            for j in 0..3 {
                let k = a + 0.075 + j as f32 * 0.039;
                band(m, s * 0.05, 0.518, 0.018, 0.004, k, k + 0.019, 2, RAIL, 1.);
            }
            let z = a + 0.046;
            let p = center + v(s * 0.049, z.sin() * 0.489, -z.cos() * 0.489);
            m.arc(p, s * Vec3::X, 0.009, 0.005, 0.005, [0., TAU], 10, RAIL, 1.);
        }
    }
}

pub fn shear(side: usize) -> Model {
    let mut m = Model::default();
    let light = accent(side);
    braid(&mut m, light);
    crescent(&mut m, true, light);
    m.loft(
        Vec3::ZERO,
        &[
            [0.203, 0.049, 0.052, 0.],
            [0.224, 0.074, 0.076, -0.017],
            [0.316, 0.08, 0.102, -0.071],
            [0.396, 0.067, 0.112, -0.116],
            [0.487, 0.05, 0.06, -0.161],
            [0.545, 0.036, 0.054, -0.201],
        ],
        0.54,
        IRON,
    );
    for s in [-1., 1.] {
        let p = |x, y, z| v(s * x, y, z);
        m.plate(
            &[
                p(0.077, 0.229, 0.04),
                p(0.077, 0.319, 0.041),
                p(0.077, 0.491, -0.105),
                p(0.077, 0.429, -0.193),
                p(0.077, 0.27, -0.105),
            ],
            v(-s * 0.042, 0., 0.),
            0x55605f,
        );
        let y = p(0.085, 0.331, -0.056);
        for (r, w, d, c) in [
            (0.067, 0.017, 0.025, RAIL),
            (0.056, 0.012, 0.019, MIST),
            (0.046, 0.009, 0.024, light),
            (0.019, 0.042, 0.014, IRON),
        ] {
            m.arc(
                y,
                Vec3::X * s,
                r,
                w,
                d,
                [0., TAU],
                28,
                c,
                if c == light { 2.4 } else { 1. },
            );
        }
        for j in 0..6 {
            let a = j as f32 * PI / 3.;
            m.arc(
                y + s * Vec3::X * 0.015,
                Vec3::X * s,
                0.068,
                0.011,
                0.01,
                [a, a + 0.29],
                4,
                COPPER,
                1.,
            );
        }
    }
    m
}

/// At distance retain palette, primary silhouette and number of light rings.
/// No detail pass, materials or simulation state are needed per runner.
pub fn distant(side: usize, rig: Rig) -> Model {
    let mut m = Model::default();
    let c = accent(side);
    match rig {
        Rig::Pulse => return crate::pulse::distant(side),
        Rig::Nocturne => {
            m.bar(v(0., -0.24, 0.), v(0., 0.3, 0.), 0.082, RAIL);
            m.arc(
                v(0., 0.24, 0.),
                Vec3::Y,
                0.105,
                0.082,
                0.064,
                [0., TAU],
                8,
                IRON,
                1.,
            );
            silk(&mut m, false);
        }
        Rig::Shear => {
            m.bar(v(0., -0.22, 0.), v(0., 0.229, 0.), 0.082, RAIL);
            m.beam(
                v(0., 0.208, 0.),
                v(0., 0.493, -0.198),
                0.13,
                0.146,
                IRON,
                1.,
            );
            crescent(&mut m, false, c);
        }
        _ => {
            let (span, light, n) = channels(side, rig);
            m.bar(v(0., -0.15, 0.), v(0., 0.172, 0.), 0.1, RAIL);
            m.beam(
                v(0., 0.14, 0.277),
                v(0., 0.14, -0.248),
                0.21,
                0.19,
                IRON,
                1.,
            );
            m.beam(
                v(0., 0.14, -0.234),
                v(0., 0.14, -span),
                0.138,
                0.15,
                RAIL,
                1.,
            );
            let r = if rig == Rig::Aureole { 0.149 } else { 0.102 };
            for i in 0..n {
                let z = -0.232 - (span - 0.21) * i as f32 / n as f32;
                m.arc(
                    v(0., 0.146, z),
                    Vec3::Z,
                    r,
                    0.032,
                    0.047,
                    [0.23, 5.94],
                    6,
                    light,
                    1.6,
                );
            }
        }
    }
    m
}

pub fn channels(side: usize, rig: Rig) -> (f32, u32, usize) {
    match rig {
        Rig::Glint => (0.492, accent(side), 2),
        Rig::Chorus => (0.653, 0xa667ff, 3),
        Rig::Aureole => (0.856, GOLD, 5),
        _ => unreachable!("a radial lamp requires an emitter"),
    }
}
