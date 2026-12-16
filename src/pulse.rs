//! P-07 "Bellweather": a reclaimed transit-league resonator. Its silhouette
//! borrows the heavy iron ribs and yellow inspection paint of the Floodwall.
//! All dimensions are artist-space coordinates. This mesh is cosmetic only.
use crate::geo::*;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CERAMIC: u32 = 0x535c59;
const BURNISH: u32 = 0x7a8582;
const LIP: u32 = 0x9d9c8a;
const FERRO: u32 = 0x31383d;
const ASH: u32 = 0x1c2429;
const LINER: u32 = 0x0f1619;
const OCHRE: u32 = 0xce8025;
const CHALK: u32 = 0xd7d3b9;
pub const FORM: Vec3 = Vec3::new(1.31, 1.193, 1.18);
const PIVOT: Vec3 = Vec3::new(0., 0.754, -0.03);

fn shell(m: &mut Model, at: Vec3, cuts: &[[f32; 4]], round: f32, paint: u32) {
    let mut local = Model::default();
    local.loft(Vec3::ZERO, cuts, round, paint);
    m.add(local, at, Quat::from_rotation_z(-FRAC_PI_2), Vec3::ONE);
}

fn pin(m: &mut Model, p: Vec3, axis: Vec3, r: f32) {
    m.arc(p, axis, r, r * 0.32, r * 0.23, [0., TAU], 10, LINER, 1.);
    m.arc(
        p + axis * r * 0.13,
        axis,
        r * 0.68,
        r * 0.47,
        r * 0.23,
        [0., TAU],
        6,
        BURNISH,
        1.,
    );
}

fn wrap(m: &mut Model) {
    m.loft(
        Vec3::ZERO,
        &[
            [-0.382, 0.036, 0.041, 0.],
            [-0.352, 0.049, 0.051, 0.],
            [-0.299, 0.041, 0.046, 0.],
            [0.14, 0.041, 0.046, 0.],
            [0.284, 0.04, 0.044, 0.],
            [0.439, 0.047, 0.05, 0.],
            [0.53, 0.063, 0.065, -0.01],
        ],
        0.76,
        FERRO,
    );
    for i in 0..18 {
        let y = -0.32 + i as f32 * 0.026;
        let paint = if i % 4 == 0 { 0x2c302e } else { 0x262a29 };
        m.loft(
            Vec3::Y * y,
            &[
                [0., 0.044, 0.046, 0.],
                [0.004, 0.046, 0.049, 0.],
                [0.021, 0.046, 0.049, 0.],
                [0.025, 0.044, 0.046, 0.],
            ],
            0.85,
            paint,
        );
        m.bar(
            v(-0.023, y + 0.006, 0.046),
            v(0.027, y + 0.019, 0.045),
            0.0023,
            0x424540,
        );
    }
    for (y, r, c) in [
        (-0.36, 0.053, BURNISH),
        (-0.337, 0.052, ASH),
        (0.146, 0.051, ASH),
        (0.164, 0.052, CERAMIC),
        (0.191, 0.047, OCHRE),
        (0.297, 0.048, FERRO),
        (0.319, 0.049, BURNISH),
        (0.346, 0.052, ASH),
    ] {
        m.loft(
            Vec3::Y * y,
            &[
                [0., r * 0.96, r, 0.],
                [0.003, r, r * 1.07, 0.],
                [0.013, r, r * 1.07, 0.],
                [0.016, r * 0.96, r, 0.],
            ],
            0.66,
            c,
        );
    }
    m.loft(
        Vec3::ZERO,
        &[
            [0.35, 0.052, 0.057, 0.],
            [0.369, 0.061, 0.067, 0.],
            [0.447, 0.062, 0.072, -0.001],
            [0.509, 0.081, 0.084, -0.012],
            [0.569, 0.096, 0.107, -0.024],
            [0.65, 0.099, 0.122, -0.027],
        ],
        0.43,
        ASH,
    );
    for f in [-1., 1.] {
        let p = |x: f32, y, z| v(f * x, y, z);
        m.plate(
            &[
                p(0.004, 0.376, 0.07),
                p(0.043, 0.379, 0.068),
                p(0.075, 0.515, 0.064),
                p(0.123, 0.573, 0.083),
                p(0.087, 0.611, 0.096),
                p(0.004, 0.574, 0.089),
            ],
            v(0., 0., -0.027),
            CERAMIC,
        );
        m.plate(
            &[
                p(0.052, 0.384, 0.053),
                p(0.054, 0.387, -0.056),
                p(0.131, 0.542, -0.096),
                p(0.172, 0.594, -0.079),
                p(0.155, 0.601, 0.065),
                p(0.093, 0.514, 0.059),
            ],
            p(-0.023, -0.007, 0.),
            FERRO,
        );
        m.filament(
            &[
                p(0.055, 0.385, 0.047),
                p(0.072, 0.469, 0.063),
                p(0.126, 0.556, 0.084),
            ],
            0.004,
            BURNISH,
            1.,
        );
        for j in 0..4 {
            let y = 0.409 + j as f32 * 0.018;
            m.beam(
                p(0.011, y, 0.071),
                p(0.036, y + 0.008, 0.071),
                0.003,
                0.005,
                LINER,
                1.,
            );
        }
        pin(m, p(0.041, 0.511, 0.08), Vec3::Z, 0.008);
        // Return panel wraps the underside, visible from the moving camera.
        let a = p(0.061, 0.419, 0.054);
        let b = p(0.162, 0.58, 0.054);
        let c = p(0.172, 0.599, -0.072);
        let d = p(0.071, 0.445, -0.081);
        m.plate(&[a, b, c, d], p(-0.023, 0., 0.), 0x303a39);
        for j in 0..4 {
            let t = 0.15 + j as f32 * 0.17;
            let e = a.lerp(b, t);
            let f = d.lerp(c, t);
            m.bar(
                e.lerp(f, 0.21) + p(0.009, 0., 0.),
                e.lerp(f, 0.76) + p(0.009, 0., 0.),
                0.006,
                LINER,
            );
        }
        m.bar(a.lerp(d, 0.16), b.lerp(c, 0.16), 0.006, BURNISH);
    }
}

fn cast(m: &mut Model, side: usize) {
    let p = |x, y, z| PIVOT + v(x, y, z);
    shell(
        m,
        PIVOT,
        &[
            [-0.246, 0.141, 0.115, 0.],
            [-0.191, 0.16, 0.136, 0.],
            [-0.132, 0.164, 0.139, 0.],
            [-0.081, 0.147, 0.122, 0.],
            [0.083, 0.147, 0.122, 0.],
            [0.154, 0.157, 0.129, 0.],
            [0.225, 0.128, 0.111, 0.],
        ],
        0.43,
        FERRO,
    );
    // The left end is a stack of octagonal enamel bands around a recessed
    // bell. The opposite end is smaller and has a split amber service cap.
    for f in [-1., 1.] {
        let n = Vec3::X * f;
        let broad = f < 0.;
        let size = if broad { 1. } else { 0.83 };
        let q = |x: f32, y: f32, z: f32| p(x * f, y * size, z * size);
        let mut rim = Model::default();
        for (a, b, r, c) in [
            (0.15, 0.175, 0.18, ASH),
            (0.172, 0.184, 0.182, BURNISH),
            (0.184, 0.204, 0.167, LINER),
            (0.204, 0.223, 0.181, CERAMIC),
            (0.219, 0.241, 0.176, FERRO),
            (0.239, 0.259, 0.162, ASH),
            (0.257, 0.273, 0.157, LIP),
            (0.27, 0.279, 0.146, FERRO),
        ] {
            shell(
                &mut rim,
                Vec3::ZERO,
                &[
                    [a, r * 0.955, r * 0.87, 0.],
                    [a + 0.003, r, r * 0.92, 0.],
                    [b - 0.002, r, r * 0.92, 0.],
                    [b, r * 0.959, r * 0.875, 0.],
                ],
                0.63,
                c,
            );
        }
        m.add(
            rim,
            PIVOT,
            Quat::from_rotation_y(if broad { PI } else { 0. }),
            v(1., size, size),
        );
        let mut ring = |x, r: f32, w: f32, col, gain| {
            m.arc(
                q(x, 0., 0.),
                n,
                r * size,
                w * size,
                0.006,
                [0., TAU],
                60,
                col,
                gain,
            )
        };
        ring(0.28, 0.115, 0.043, LINER, 1.);
        ring(0.284, 0.123, 0.012, BURNISH, 1.);
        ring(0.283, 0.098, 0.013, FERRO, 1.);
        ring(0.286, 0.089, 0.006, ASH, 1.);
        if broad {
            ring(0.287, 0.085, 0.0032, accent(side), 2.1);
        }
        ring(0.28, 0.047, 0.073, ASH, 1.);
        for j in 0..10 {
            let a = j as f32 * TAU / 10.;
            let d = v(0., a.sin(), a.cos()) * size;
            let tab = q(0.288, 0., 0.) + d * 0.116;
            if broad || j % 2 == 0 {
                pin(m, tab, n, 0.008);
            }
            m.arc(
                q(0.283, 0., 0.),
                n,
                0.069 * size,
                0.009,
                0.008,
                [a, a + 0.46],
                6,
                if j % 3 == 1 { LIP } else { CERAMIC },
                1.,
            );
        }
        for k in 0..5 {
            let y = (k as f32 - 2.) * 0.017;
            m.beam(
                q(0.286, y, -0.037),
                q(0.286, y, 0.037),
                0.006,
                0.005,
                0x4a5353,
                1.,
            );
        }
        for top in [-1., 1.] {
            let y = top * 0.115;
            m.plate(
                &[
                    q(0.113, y, 0.132),
                    q(0.134, y + 0.029 * top, 0.109),
                    q(0.206, y + 0.033 * top, 0.106),
                    q(0.225, y, 0.131),
                    q(0.207, y - 0.034 * top, 0.158),
                    q(0.137, y - 0.023 * top, 0.148),
                ],
                v(0., 0., -0.028),
                CERAMIC,
            );
            m.beam(
                q(0.146, y, 0.142),
                q(0.203, y, 0.146),
                0.006,
                0.009,
                if broad { LIP } else { OCHRE },
                1.,
            );
        }
    }
    // Layered access panel on the surface facing the player.
    m.plate(
        &[
            p(-0.143, -0.083, 0.141),
            p(-0.152, 0.09, 0.139),
            p(-0.111, 0.131, 0.126),
            p(0.096, 0.129, 0.122),
            p(0.144, 0.088, 0.13),
            p(0.142, -0.078, 0.135),
            p(0.096, -0.116, 0.122),
            p(-0.077, -0.118, 0.125),
        ],
        -Vec3::Z * 0.044,
        ASH,
    );
    m.plate(
        &[
            p(-0.136, -0.061, 0.148),
            p(-0.138, 0.071, 0.147),
            p(-0.106, 0.118, 0.134),
            p(0.1, 0.117, 0.129),
            p(0.133, 0.073, 0.141),
            p(0.13, -0.04, 0.143),
            p(0.087, -0.078, 0.147),
            p(-0.109, -0.084, 0.145),
        ],
        -Vec3::Z * 0.022,
        CERAMIC,
    );
    for x in [-0.119, 0.115] {
        for y in [-0.049, 0.067] {
            pin(m, p(x, y, 0.149), Vec3::Z, 0.008);
        }
    }
    m.panel(p(0.002, -0.013, 0.151), v(0.177, 0.091, 0.011), ASH);
    m.panel(p(0.002, -0.013, 0.157), v(0.162, 0.074, 0.006), FERRO);
    // Hand-lettered 07 unit badge.
    let glyph = |x: f32, y: f32| p(x * 0.059 - 0.045, y * 0.05 - 0.037, 0.162);
    m.filament(
        &[
            glyph(0., 0.13),
            glyph(0., 0.87),
            glyph(0.11, 1.),
            glyph(0.47, 1.),
            glyph(0.57, 0.88),
            glyph(0.57, 0.12),
            glyph(0.46, 0.),
            glyph(0.1, 0.),
            glyph(0., 0.13),
        ],
        0.006,
        CHALK,
        1.,
    );
    m.filament(
        &[glyph(0.85, 1.), glyph(1.42, 1.), glyph(1.03, 0.)],
        0.006,
        CHALK,
        1.,
    );
    for k in 0..8 {
        let x = k as f32 * 0.022 - 0.084;
        m.beam(
            p(x, 0.044, 0.149),
            p(x + 0.017, 0.087, 0.143),
            0.006,
            0.009,
            if k < 2 { OCHRE } else { ASH },
            1.,
        );
    }
    for k in 0..4 {
        let x = k as f32 * 0.045 - 0.074;
        m.beam(
            p(x, -0.099, 0.136),
            p(x + 0.022, -0.099, 0.136),
            0.011,
            0.007,
            0x9a9b86,
            1.,
        );
    }
    for f in [-1., 1.] {
        m.filament(
            &[
                p(0.114 * f, 0.143, -0.09),
                p(0.099 * f, 0.162, 0.),
                p(0.108 * f, 0.14, 0.087),
            ],
            0.018,
            ASH,
            1.,
        );
        m.bar(
            p(0.094 * f, 0.157, -0.045),
            p(0.094 * f, 0.158, 0.041),
            0.007,
            BURNISH,
        );
    }
}

pub fn bell(side: usize) -> Model {
    let mut m = Model::default();
    wrap(&mut m);
    cast(&mut m, side);
    m.soften();
    m
}

/// Distant runners keep the same split shoulders and colored rim. This
/// profile shares the near model's pivot but omits all fine face detailing.
pub fn distant(side: usize) -> Model {
    let mut m = Model::default();
    m.beam(
        v(0., -0.373, 0.),
        v(0., 0.54, -0.013),
        0.085,
        0.088,
        FERRO,
        1.,
    );
    m.hull(
        v(0., 0.49, -0.012),
        v(0.18, 0.27, 0.147),
        0.4,
        1.54,
        v(0., 0., -0.016),
        CERAMIC,
    );
    let mut cast = Model::default();
    cast.hull(
        Vec3::ZERO,
        v(0.29, 0.482, 0.24),
        0.49,
        0.9,
        Vec3::ZERO,
        FERRO,
    );
    for sign in [-1., 1.] {
        let r = if sign < 0. { 0.338 } else { 0.284 };
        cast.hull(
            v(0., 0.215 * sign, 0.),
            v(r, 0.131, r * 0.9),
            0.55,
            1.,
            Vec3::ZERO,
            CERAMIC,
        );
        cast.hull(
            v(0., 0.251 * sign, 0.),
            v(r + 0.012, 0.021, r * 0.93),
            0.53,
            1.,
            Vec3::ZERO,
            LIP,
        );
    }
    cast.arc(
        v(0., -0.282, 0.),
        Vec3::NEG_Y,
        0.089,
        0.012,
        0.004,
        [0., TAU],
        12,
        accent(side),
        1.8,
    );
    m.add(cast, PIVOT, Quat::from_rotation_z(-FRAC_PI_2), Vec3::ONE);
    m
}

/// A broken, concentric after-image. It is raised and culled with the live
/// presentation clock; it has no gameplay or network representation.
pub fn echo(side: usize) -> Model {
    let mut m = Model::default();
    for k in 0..14 {
        let a = TAU * k as f32 / 14.;
        let n = if k % 2 == 0 { 0.94 } else { 1. };
        m.arc(
            Vec3::ZERO,
            Vec3::Y,
            n,
            0.053,
            0.042,
            [a, a + 0.39],
            5,
            accent(side),
            3.1,
        );
        m.arc(
            Vec3::Y * 0.07,
            Vec3::Y,
            0.831,
            0.023,
            0.022,
            [a + 0.065, a + 0.42],
            5,
            BONE,
            2.,
        );
        let p = v(a.sin(), 0., a.cos());
        m.glow(
            p * 0.94,
            p * 1.15 + Vec3::Y * (0.12 + 0.117 * (a * 13.).cos()),
            0.012,
            accent(side),
        );
    }
    m
}
