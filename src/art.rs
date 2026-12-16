//! Original model kit. No downloaded resources: all silhouettes are built here.
use crate::geo::*;
use accelerated::arena::{Kind, Tile};
use accelerated::equipment::Suit;
use accelerated::sim::Rig;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub use crate::foundry::{runner as suit, stride as leg};

pub fn core() -> Model {
    let mut m = Model::default();
    m.orb(Vec3::ZERO, 0.272, 7, GOLD, 5.);
    for a in [0., TAU / 3., 2. * TAU / 3.] {
        let n = v(f32::cos(a), 0.23, f32::sin(a)).normalize();
        m.arc(
            Vec3::ZERO,
            n,
            0.333,
            0.109,
            0.104,
            [0.42, PI - 0.08],
            9,
            INK,
            1.,
        );
        m.arc(
            Vec3::ZERO,
            n,
            0.389,
            0.019,
            0.049,
            [0.55, PI - 0.23],
            9,
            BONE,
            3.,
        );
        m.arc(
            Vec3::ZERO,
            n,
            0.336,
            0.063,
            0.092,
            [PI + 0.28, TAU - 0.08],
            9,
            0xe87919,
            1.,
        );
    }
    for s in [-1., 1.] {
        m.ring(Vec3::Y * 0.31 * s, Vec3::Y, 0.125, 0.048, STEEL, 1.);
        m.ring(Vec3::Y * 0.329 * s, Vec3::Y, 0.091, 0.026, GOLD, 5.);
    }
    m
}

// A folded resonator, not a conventional hammer: a floating bead between two ceramic flywheels.
pub fn gear(rig: Rig, side: usize) -> Model {
    if rig.emitter() || rig == Rig::Nocturne {
        return crate::finish::instrument(side, rig);
    }
    let mut m = Model::default();
    let c = accent(side);
    m.beam(v(0., -0.27, 0.), v(0., 0.45, 0.), 0.074, 0.07, BLACK, 1.);
    for i in -3..=4 {
        let p = i as f32 * 0.059;
        m.panel(
            v(0., p, 0.),
            v(0.086, 0.045, 0.086),
            if i == 4 { shell(side) } else { SLATE },
        );
    }
    m.panel(v(0., -0.269, 0.), v(0.137, 0.08, 0.14), STEEL);
    match rig {
        Rig::Pulse => {
            m.hull(
                v(0., 0.39, 0.),
                v(0.144, 0.31, 0.148),
                0.4,
                1.22,
                v(0., 0., -0.022),
                STEEL,
            );
            m.glow(v(0., 0.29, 0.079), v(0., 0.493, 0.081), 0.026, c);
            let p = v(0., 0.808, -0.071);
            m.orb(p, 0.143, 6, c, 5.);
            m.ring(p, Vec3::Y, 0.167, 0.034, INK, 1.);
            for s in [-1., 1.] {
                let o = p + Vec3::X * 0.163 * s;
                m.beam(
                    v(0., 0.46, 0.),
                    o - v(0., 0.209, 0.),
                    0.148,
                    0.124,
                    shell(side),
                    1.,
                );
                m.arc(
                    o,
                    Vec3::X,
                    0.242,
                    0.101,
                    0.115,
                    [-0.42, 4.84],
                    14,
                    SLATE,
                    1.,
                );
                m.arc(
                    o + Vec3::X * s * 0.028,
                    Vec3::X,
                    0.281,
                    0.089,
                    0.091,
                    [0.68, 3.72],
                    9,
                    BONE,
                    1.,
                );
                m.arc(
                    o + Vec3::X * s * 0.062,
                    Vec3::X,
                    0.235,
                    0.021,
                    0.042,
                    [-0.28, 4.74],
                    17,
                    c,
                    5.,
                );
                m.arc(o, Vec3::X, 0.197, 0.018, 0.069, [-0.42, 4.84], 18, c, 4.);
                for a in [0.34f32, 1.2, 2.83, 3.95] {
                    let offset = v(0., a.sin(), -a.cos());
                    m.beam(
                        o + offset * 0.265,
                        o + offset * 0.324,
                        0.135,
                        0.115,
                        INK,
                        1.,
                    );
                }
            }
            m.beam(
                p + v(-0.185, 0., 0.253),
                p + v(0.185, 0., 0.253),
                0.134,
                0.144,
                STEEL,
                1.,
            );
            for s in [-1., 1.] {
                m.glow(
                    p + v(s * 0.08, -0.045, 0.33),
                    p + v(s * 0.08, 0.045, 0.33),
                    0.027,
                    c,
                );
            }
        }
        Rig::Shear => {
            // One offset segmented crescent and its moving inner track.
            let p = v(0., 0.731, 0.128);
            m.hull(
                v(0., 0.3, -0.04),
                v(0.125, 0.19, 0.242),
                0.5,
                1.17,
                v(0., 0., -0.086),
                shell(side),
            );
            m.arc(
                p,
                Vec3::X,
                0.439,
                0.076,
                0.062,
                [-1.43, 1.238],
                18,
                SLATE,
                1.,
            );
            m.arc(p, Vec3::X, 0.398, 0.024, 0.046, [-1.14, 1.172], 18, c, 4.);
            for k in 0..7 {
                let a = k as f32 * 0.345 - 1.2;
                m.arc(
                    p,
                    Vec3::X,
                    0.514,
                    0.112,
                    0.076,
                    [a, a + 0.315],
                    3,
                    if k % 2 == 0 { STEEL } else { BONE },
                    1.,
                );
            }
            m.arc(p, Vec3::X, 0.579, 0.036, 0.035, [-1.22, 1.34], 26, c, 7.);
            m.beam(v(0., 0.31, 0.), v(0., 0.5, 0.114), 0.098, 0.1, BLACK, 1.);
            m.ring(v(0., 0.353, -0.081), Vec3::X, 0.094, 0.04, GOLD, 3.);
        }
        _ => unreachable!(),
    }
    crate::finish::tool(&mut m, side, rig);
    m
}

pub fn gauntlet(s: f32) -> Model {
    glove(s, 0, Suit::default())
}
pub fn glove(s: f32, side: usize, kit: Suit) -> Model {
    let mut m = Model::default();
    let glow = signal(side, kit);
    let paint = if side == 0 { 0x285d64 } else { 0x78352d };
    let axes = |x: f32, y: f32, z: f32| v(x * s, y, z);
    let mut fore = Model::default();
    fore.loft(
        Vec3::ZERO,
        &[
            [0.036, 0.052, 0.061, 0.],
            [0.086, 0.064, 0.069, 0.],
            [0.121, 0.071, 0.076, 0.012],
            [0.23, 0.089, 0.091, 0.017],
            [0.345, 0.096, 0.103, 0.031],
            [0.48, 0.083, 0.094, 0.043],
            [0.59, 0.081, 0.093, 0.122],
            [0.68, 0.075, 0.088, 0.26],
        ],
        0.76,
        0x223037,
    );
    m.add(
        fore,
        Vec3::ZERO,
        Quat::from_rotation_x(FRAC_PI_2 + 0.193),
        Vec3::ONE,
    );
    for i in 0..5 {
        let z = 0.06 + i as f32 * 0.014;
        m.arc(
            v(0., -z * 0.246, z),
            v(0., -0.29, 1.),
            0.064 + z * 0.065,
            0.0073,
            0.011,
            [0., TAU],
            22,
            if i == 2 { paint } else { 0x363f42 },
            1.,
        );
    }
    let p = axes;
    m.plate(
        &[
            p(-0.06, 0.046, 0.119),
            p(0.033, 0.052, 0.102),
            p(0.073, 0.018, 0.156),
            p(0.094, -0.038, 0.336),
            p(0.055, -0.043, 0.381),
            p(-0.061, -0.022, 0.306),
        ],
        v(0., -0.064, 0.),
        paint,
    );
    m.filament(
        &[
            p(-0.041, 0.051, 0.127),
            p(-0.064, 0.031, 0.192),
            p(-0.062, -0.016, 0.305),
        ],
        0.007,
        trim(kit),
        1.,
    );
    m.filament(
        &[
            p(0.043, 0.05, 0.119),
            p(0.073, 0.013, 0.202),
            p(0.079, -0.029, 0.316),
        ],
        0.011,
        INK,
        1.,
    );
    for i in 0..5 {
        let offset = i as f32 * 0.024;
        let a = p(-0.038, 0.049 - offset * 0.33, 0.136 + offset);
        let b = p(0.029, 0.046 - offset * 0.33, 0.148 + offset);
        m.beam(
            a,
            b,
            0.012,
            0.005,
            if i < 3 { glow } else { BLACK },
            if i < 3 { 2.8 } else { 0.9 },
        );
    }
    m.contour(v(0., 0., 0.009), v(0.121, 0.14, 0.134), 0x1a2227);
    m.plate(
        &[
            p(0.059, 0.068, -0.02),
            p(0.066, 0.039, -0.063),
            p(0.071, -0.052, -0.041),
            p(0.05, -0.058, 0.064),
            p(0.053, 0.053, 0.075),
        ],
        p(-0.034, 0., 0.),
        0x454c47,
    );
    // Narrow knuckle leaves and separate hinge ridges read above the
    // illuminated wrist strip at the very edge of the camera.
    for i in 0..4 {
        let t = i as f32;
        let y = 0.052 - t * 0.034;
        let knuckle = p(0.052, y, -0.028 + t * 0.004);
        let curl = if s < 0. {
            [0.082, 0.091, 0.055, 0.036][i]
        } else {
            0.
        };
        let mid = p(
            0.02 + curl * 0.23,
            y + 0.004,
            -0.076 + t * 0.004 - curl * 0.27,
        );
        let tip = p(
            -0.043 + curl * 0.64,
            y - 0.002 + t * curl * 0.14,
            -0.061 + t * 0.004 - curl,
        );
        m.orb(knuckle, 0.018, 7, 0x3b484c, 1.);
        m.beam(
            knuckle + p(0.019, 0., 0.),
            mid + p(0.015, 0., 0.),
            0.027,
            0.012,
            0x59615f,
            1.,
        );
        m.beam(
            p(0.069, y, 0.032),
            knuckle + p(0.017, 0., 0.),
            0.019,
            0.017,
            0x2c3536,
            1.,
        );
        m.contour(knuckle, v(0.046, 0.033, 0.051), 0x3c4446);
        m.beam(knuckle, mid, 0.037, 0.028, SLATE, 1.);
        m.contour(mid, v(0.032, 0.031, 0.045), trim(kit));
        m.beam(mid, tip, 0.034, 0.029, 0x333933, 1.);
        let end = tip + p(-0.016, 0., 0.04 - curl * 0.68);
        m.bar(tip, end, 0.023, BLACK);
        m.orb(end, 0.012, 6, BLACK, 1.);
        m.orb(tip, 0.014, 6, 0x45545b, 1.);
        let seam = knuckle + p(0.018, 0.006, 0.);
        m.bar(seam, seam + p(0.002, -0.004, 0.023), 0.003, SILVER);
    }
    m.contour(p(-0.051, 0.016, 0.03), v(0.062, 0.096, 0.071), 0x495048);
    m.beam(
        p(-0.058, -0.004, 0.061),
        p(-0.087, 0.057, -0.023),
        0.043,
        0.04,
        0x343b36,
        1.,
    );
    m.contour(p(-0.083, 0.059, -0.023), v(0.04, 0.052, 0.053), 0x687070);
    m.beam(
        p(-0.083, 0.061, -0.021),
        p(-0.049, 0.071, -0.066),
        0.034,
        0.032,
        0x333e36,
        1.,
    );
    let case = p(-0.026, 0.041, 0.168);
    m.plate(
        &[
            case + p(-0.034, 0., -0.041),
            case + p(0.028, 0., -0.043),
            case + p(0.034, -0.036, 0.052),
            case + p(-0.025, -0.033, 0.055),
        ],
        -Vec3::Y * 0.024,
        0x48565a,
    );
    for i in 0..4 {
        let d = i as f32 * 0.018;
        m.beam(
            p(-0.047, 0.061 - d * 0.28, 0.137 + d),
            p(-0.013, 0.056 - d * 0.28, 0.142 + d),
            0.009,
            0.005,
            if i == 0 { GOLD } else { glow },
            1.7,
        );
    }
    for i in 0..2 {
        let n = 0.18 + i as f32 * 0.126;
        m.arc(
            v(0., -0.31 * n, n),
            v(0., -0.29, 1.),
            0.089 + (n - 0.18) * 0.11,
            0.009,
            0.018,
            [0., TAU],
            28,
            0x131c25,
            1.,
        );
    }
    match kit.get(4) {
        1 => m.ring(
            v(0., -0.048, 0.173),
            v(0., -0.27, 1.),
            0.092,
            0.011,
            trim(kit),
            1.,
        ),
        2 => {
            for z in [0.152, 0.213, 0.274] {
                m.beam(
                    v(-0.067, 0.109 - z * 0.38, z),
                    v(0.039, 0.096 - z * 0.38, z + 0.023),
                    0.031,
                    0.009,
                    trim(kit),
                    1.,
                );
            }
        }
        _ => {}
    }
    m
}

// Lattice panels include their linework, so removing a panel removes its trim as well.
pub fn tile(t: Tile) -> Model {
    let mut m = Model::default();
    let h = t.half;
    let side = usize::from(t.at.z < 0.);
    let c = accent(side);
    match t.kind {
        Kind::Deck => {
            m.hull(
                Vec3::ZERO,
                h * 2. - v(0.046, 0., 0.046),
                0.035,
                1.,
                Vec3::ZERO,
                if t.at.x.abs() < 5. {
                    0x344b61
                } else {
                    0x253649
                },
            );
            m.hull(
                v(0., h.y - 0.014, 0.),
                v(5.86, 0.052, 5.86),
                0.148,
                1.,
                Vec3::ZERO,
                if t.at.x.abs() < 5. {
                    0x626868
                } else {
                    0x515a61
                },
            );
            let y = h.y + 0.015;
            crate::viaduct::grating(&mut m, y);
            for s in [-1., 1.] {
                let x = s * 2.66;
                m.beam(v(x, y, -2.25), v(x, y, 2.25), 0.032, 0.011, INK, 1.);
                m.beam(v(-2.25, y, x), v(2.25, y, x), 0.032, 0.011, INK, 1.);
                for a in [-1., 1.] {
                    m.beam(
                        v(x, y, a * 2.25),
                        v(s * 2.25, y, a * 2.66),
                        0.035,
                        0.011,
                        INK,
                        1.,
                    );
                    m.beam(
                        v(s * 2.45, y, a * 2.16),
                        v(s * 2.16, y, a * 2.45),
                        0.045,
                        0.015,
                        STEEL,
                        1.,
                    );
                }
            }
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            if t.at.x.abs() < 5. {
                m.beam(
                    v(x * 2.24, y + 0.006, -2.94),
                    v(x * 2.24, y + 0.006, 2.94),
                    0.144,
                    0.017,
                    c,
                    1.6,
                );
                m.beam(
                    v(-x * 2.711, y, -1.28),
                    v(-x * 2.711, y, 1.28),
                    0.072,
                    0.018,
                    BONE,
                    1.15,
                );
                m.beam(
                    v(-x * 2.17, y, -1.36 * z),
                    v(-x * 0.52, y, -0.3 * z),
                    0.11,
                    0.016,
                    SILVER,
                    1.15,
                );
                if t.at.z.abs() < 4. {
                    m.arc(
                        v(-t.at.x, y + 0.008, -t.at.z),
                        Vec3::Y,
                        3.22,
                        0.098,
                        0.018,
                        [-z.atan2(x) - 0.764, -z.atan2(x) + 0.764],
                        14,
                        GOLD,
                        1.7,
                    );
                }
                if t.at.z.abs() > 24. {
                    for p in 0..7 {
                        let xx = p as f32 * 0.73 - 2.38;
                        m.beam(
                            v(xx, y, -0.58),
                            v(xx + 0.52, y, 0.58),
                            0.282,
                            0.023,
                            c,
                            1.55,
                        );
                    }
                }
            } else {
                m.beam(
                    v(-x * 2.53, y, -1.7),
                    v(-x * 2.53, y, 1.7),
                    0.055,
                    0.016,
                    c,
                    1.9,
                );
                m.beam(v(-0.49, y, 0.), v(0.49, y, 0.), 0.012, 0.015, SILVER, 1.);
                m.beam(v(0., y, -0.49), v(0., y, 0.49), 0.012, 0.015, SILVER, 1.);
                if t.at.z.abs() < 4. {
                    m.beam(
                        v(-2.89, y, -z * 2.8),
                        v(2.89, y, -z * 2.8),
                        0.119,
                        0.018,
                        BONE,
                        1.,
                    );
                }
            }
        }
        Kind::Rail => {
            // Draw side and end panels in a common frame that faces +Z.
            let lateral = h.x < h.z;
            let w = h.x.max(h.z);
            let d = h.x.min(h.z);
            let mut wall = Model::default();
            wall.panel(
                Vec3::ZERO,
                v(2. * w - 0.035, 2. * h.y - 0.03, 2. * d - 0.088),
                SLATE,
            );
            wall.hull(
                v(0., 0., d - 0.019),
                v(2. * w - 0.44, h.y * 1.72, 0.099),
                0.51,
                0.958,
                v(0.04, 0., 0.),
                0x8c8c82,
            );
            for sign in [-1., 1.] {
                wall.beam(
                    v(w * 0.9 * sign, -h.y * 0.91, d + 0.03),
                    v(w * 0.9 * sign, h.y * 0.91, d + 0.03),
                    0.072,
                    0.11,
                    INK,
                    1.,
                );
                wall.beam(
                    v(-w * 0.81, h.y * 0.803 * sign, d + 0.056),
                    v(w * 0.81, h.y * 0.803 * sign, d + 0.056),
                    0.064,
                    0.057,
                    c,
                    2.4,
                );
                wall.beam(
                    v(-w * 0.87, h.y * 0.655 * sign, d + 0.034),
                    v(w * 0.87, h.y * 0.655 * sign, d + 0.034),
                    0.018,
                    0.032,
                    INK,
                    1.,
                );
            }
            crate::viaduct::station(&mut wall, w, h.y, d, side, t.at.y);
            m.add(
                wall,
                Vec3::ZERO,
                Quat::from_rotation_y(if lateral {
                    -t.at.x.signum() * FRAC_PI_2
                } else if side == 1 {
                    0.
                } else {
                    PI
                }),
                Vec3::ONE,
            );
        }
        Kind::Pillar | Kind::Cover | Kind::Canopy => {
            crate::viaduct::support(&mut m, t);
            m.hull(Vec3::ZERO, h * 2., 0.32, 0.98, Vec3::ZERO, INK);
            m.hull(
                Vec3::ZERO,
                v(h.x * 1.93, h.y * 1.53, h.z * 2. + 0.04),
                0.36,
                0.973,
                Vec3::ZERO,
                if t.kind == Kind::Cover {
                    shell(side)
                } else {
                    STEEL
                },
            );
            for s in [-1., 1.] {
                m.hull(
                    Vec3::Y * h.y * 0.86 * s,
                    v(h.x * 2.055, h.y * 0.174, h.z * 2.055),
                    0.46,
                    1.,
                    Vec3::ZERO,
                    SLATE,
                );
                let offset = h.z * 0.62;
                m.glow(
                    v(h.x * s, -h.y * 0.63, offset),
                    v(h.x * s, h.y * 0.63, offset),
                    0.041,
                    c,
                );
                for y in [-0.58, 0.58] {
                    m.beam(
                        v(-h.x * 0.68, y * h.y, (h.z + 0.033) * s),
                        v(h.x * 0.68, y * h.y, (h.z + 0.033) * s),
                        0.041,
                        0.078,
                        c,
                        2.,
                    );
                }
                if t.kind != Kind::Canopy {
                    m.beam(
                        v(-h.x * 0.48, -h.y * 0.36, (h.z + 0.034) * s),
                        v(h.x * 0.48, h.y * 0.36, (h.z + 0.034) * s),
                        0.078,
                        0.125,
                        INK,
                        1.,
                    );
                }
            }
        }
    }
    m
}

// Non-colliding holograms persist above fractured terrain.
pub fn goal(side: usize) -> Model {
    let c = accent(side);
    let mut m = Model::default();
    for s in [-1., 1.] {
        let x = 5.36 * s;
        m.glow(v(x, 0.04, 0.), v(x, 4.1, 0.), 0.081, c);
        m.glow(v(x, 4.1, 0.), v(4.25 * s, 5.19, 0.), 0.081, c);
        m.glow(v(4.25 * s, 5.19, 0.), v(0.23 * s, 5.19, 0.), 0.081, c);
        for i in 0..4 {
            let y = 0.68 * i as f32 + 0.46;
            m.glow(v(x, y, 0.), v(x - s * 0.58, y, 0.), 0.047, c);
        }
        m.glow(v(0., 3.73, 0.), v(0.84 * s, 4.46, 0.), 0.095, c);
    }
    m.ring(v(0., 0.079, 0.), Vec3::Y, 2.2, 0.072, c, 3.);
    m
}
pub fn relay() -> Model {
    let mut m = Model::default();
    for i in 0..3 {
        let a = i as f32 * TAU / 3.;
        m.arc(
            Vec3::ZERO,
            Vec3::Y,
            2.75,
            0.125,
            0.078,
            [a, a + 1.85],
            12,
            GOLD,
            3.,
        );
        m.arc(
            Vec3::Y * 2.8,
            Vec3::Y,
            2.75,
            0.071,
            0.049,
            [a, a + 1.76],
            12,
            GOLD,
            3.,
        );
        m.glow(
            v(a.cos() * 2.75, 0., -a.sin() * 2.75),
            v(a.cos() * 2.75, 2.8, -a.sin() * 2.75),
            0.045,
            GOLD,
        );
    }
    m
}

// An orbital transit yard outside the playable court. This is background scenery, not collision.
pub fn sky() -> Model {
    let mut sky = Model::default();
    crate::viaduct::skyline(&mut sky);
    crate::viaduct::floodwall(&mut sky);
    sky
}

pub fn trail() -> Model {
    let mut m = Model::default();
    m.glow(Vec3::ZERO, Vec3::NEG_Z, 0.023, TIDE);
    m
}
pub fn shock(side: usize) -> Model {
    let mut m = Model::default();
    let c = accent(side);
    m.ring(Vec3::ZERO, Vec3::Y, 1., 0.028, c, 4.);
    for n in [Vec3::Z, Vec3::X] {
        m.arc(Vec3::ZERO, n, 0.86, 0.021, 0.017, [0., PI], 18, c, 3.1);
    }
    m
}
pub fn shard(side: usize) -> Model {
    let mut m = Model::default();
    m.hull(
        Vec3::ZERO,
        v(1., 0.72, 0.91),
        0.55,
        0.31,
        v(0.28, 0., 0.12),
        SLATE,
    );
    m.glow(
        v(-0.32, -0.22, 0.4),
        v(0.33, -0.22, 0.38),
        0.061,
        accent(side),
    );
    m
}

pub fn trim(kit: Suit) -> u32 {
    [0x919e97, 0x334054, 0xb27432][kit.get(9)]
}
pub fn signal(side: usize, kit: Suit) -> u32 {
    [accent(side), 0xd68dff, 0xf9f35d][kit.get(10)]
}
