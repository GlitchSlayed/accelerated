//! Original model kit. No downloaded resources: all silhouettes are built here.
use crate::geo::*;
use accelerated::arena::{Kind, Tile};
use accelerated::equipment::Suit;
use accelerated::sim::Rig;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

// Articulated "Kite" transit suit. Local origin = feet. The helmet looks down -Z.
pub fn suit(side: usize, kit: Suit) -> Model {
    let mut m = Model::default();
    let c = signal(side, kit);
    let shell = shell(side);
    let cap = trim(kit);
    // Pressure liner, segmented abdominal seal and ported ceramic vest.
    m.loft(
        Vec3::ZERO,
        &[
            [0.796, 0.145, 0.123, 0.],
            [0.857, 0.215, 0.156, 0.],
            [0.918, 0.239, 0.152, 0.],
            [1.03, 0.183, 0.127, -0.005],
            [1.145, 0.208, 0.147, -0.012],
            [1.28, 0.279, 0.161, -0.019],
            [1.42, 0.291, 0.143, -0.017],
            [1.479, 0.224, 0.115, 0.],
        ],
        0.83,
        BLACK,
    );
    m.contour(v(0., 0.913, 0.), v(0.51, 0.113, 0.357), INK);
    m.loft(
        Vec3::ZERO,
        &[
            [1.106, 0.149, 0.138, -0.024],
            [1.12, 0.193, 0.161, -0.022],
            [1.181, 0.216, 0.171, -0.027],
            [1.249, 0.241, 0.177, -0.036],
            [1.377, 0.288, 0.197, -0.036],
            [1.406, 0.292, 0.201, -0.03],
            [1.453, 0.271, 0.179, -0.035],
            [1.486, 0.217, 0.159, -0.018],
        ],
        0.64,
        shell,
    );
    m.contour(v(0., 1.465, 0.), v(0.582, 0.102, 0.349), SLATE);
    m.contour(v(0., 1.49, 0.), v(0.448, 0.094, 0.325), cap);
    // The dorsal gyroscope is suspended between the two fin rails.
    m.ring(v(0., 1.27, 0.203), Vec3::Z, 0.17, 0.065, INK, 1.);
    m.ring(v(0., 1.27, 0.24), Vec3::Z, 0.134, 0.033, c, 4.);
    m.contour(v(0., 1.566, -0.022), v(0.261, 0.157, 0.244), BLACK);
    m.loft(
        Vec3::ZERO,
        &[
            [1.534, 0.102, 0.132, -0.102],
            [1.557, 0.129, 0.156, -0.086],
            [1.625, 0.161, 0.178, -0.079],
            [1.699, 0.186, 0.193, -0.079],
            [1.782, 0.188, 0.202, -0.079],
            [1.837, 0.158, 0.18, -0.069],
            [1.875, 0.122, 0.163, -0.069],
            [1.89, 0.081, 0.118, -0.067],
        ],
        0.85,
        cap,
    );
    m.loft(
        Vec3::ZERO,
        &[
            [1.629, 0.135, 0.121, -0.169],
            [1.659, 0.178, 0.154, -0.171],
            [1.722, 0.193, 0.174, -0.164],
            [1.776, 0.194, 0.179, -0.152],
            [1.804, 0.178, 0.169, -0.157],
        ],
        0.66,
        0x0a1b24,
    );
    m.loft(
        Vec3::ZERO,
        &[
            [1.777, 0.201, 0.222, -0.098],
            [1.792, 0.202, 0.222, -0.098],
            [1.817, 0.197, 0.207, -0.091],
            [1.858, 0.164, 0.189, -0.077],
            [1.89, 0.11, 0.14, -0.04],
            [1.9, 0.061, 0.099, -0.042],
        ],
        0.71,
        shell,
    );
    m.contour(v(0., 1.598, -0.251), v(0.184, 0.137, 0.164), SLATE);
    for s in [-1., 1.] {
        match kit.get(1) {
            0 => {
                m.glow(
                    v(s * 0.021, 1.698, -0.343),
                    v(s * 0.099, 1.739, -0.329),
                    0.028,
                    c,
                );
                m.glow(
                    v(s * 0.099, 1.739, -0.329),
                    v(s * 0.187, 1.763, -0.205),
                    0.018,
                    c,
                );
            }
            1 => {
                m.glow(v(0., 1.717, -0.349), v(s * 0.137, 1.717, -0.331), 0.043, c);
                m.glow(
                    v(s * 0.137, 1.717, -0.331),
                    v(s * 0.188, 1.741, -0.205),
                    0.028,
                    c,
                );
            }
            _ => {
                m.glow(
                    v(s * 0.095, 1.69, -0.328),
                    v(s * 0.125, 1.738, -0.304),
                    0.026,
                    c,
                );
                if s < 0. {
                    m.glow(v(0., 1.71, -0.348), v(0., 1.78, -0.348), 0.026, c);
                }
            }
        }
        m.beam(
            v(s * 0.05, 1.25, -0.218),
            v(s * 0.239, 1.427, -0.21),
            0.068,
            0.052,
            INK,
            1.,
        );
        m.glow(
            v(s * 0.05, 1.27, -0.25),
            v(s * 0.218, 1.416, -0.237),
            0.021,
            c,
        );
        m.hull(
            v(s * 0.238, 1.376, 0.214),
            v(0.119, 0.53, 0.17),
            0.5,
            0.78,
            v(s * 0.181, 0., 0.159),
            SLATE,
        );
        m.glow(
            v(s * 0.184, 1.13, 0.214),
            v(s * 0.30, 1.566, 0.357),
            0.035,
            c,
        );
        m.loft(
            v(s * 0.361, 1.39, -0.03),
            &[
                [-0.14, 0.103, 0.149, 0.013],
                [-0.102, 0.135, 0.174, 0.018],
                [-0.04, 0.137, 0.174, 0.],
                [0.053, 0.128, 0.155, 0.],
                [0.103, 0.106, 0.131, -0.014],
                [0.121, 0.071, 0.104, -0.014],
            ],
            0.6,
            cap,
        );
        m.beam(
            v(s * 0.35, 1.32, -0.026),
            v(s * 0.446, 1.069, 0.015),
            0.165,
            0.18,
            shell,
            1.,
        );
        m.beam(
            v(s * 0.446, 1.069, 0.015),
            v(s * 0.327, 1.12, -0.379),
            0.157,
            0.148,
            INK,
            1.,
        );
        m.beam(
            v(s * 0.456, 1.083, 0.),
            v(s * 0.371, 1.157, -0.274),
            0.20,
            0.145,
            shell,
            1.,
        );
        m.panel(v(s * 0.33, 1.124, -0.398), v(0.172, 0.178, 0.172), BLACK);
        for k in 0..3 {
            m.bar(
                v(s * 0.118, 1.017 + k as f32 * 0.055, -0.16),
                v(s * 0.202, 1.036 + k as f32 * 0.055, -0.11),
                0.028,
                STEEL,
            );
        }
    }
    // Independent over-shell components. Slot 9 selects trim while team colors stay legible.
    for f in [-1., 1.] {
        let at = |x: f32, y: f32, z: f32| v(x * f, y, z);
        match kit.get(0) {
            0 => {
                m.beam(
                    at(0.08, 1.81, -0.29),
                    at(0.201, 1.77, -0.159),
                    0.026,
                    0.049,
                    cap,
                    1.,
                );
            }
            1 => {
                m.hull(
                    at(0.187, 1.723, -0.066),
                    v(0.097, 0.182, 0.327),
                    0.48,
                    0.79,
                    v(0., 0., -0.064),
                    SLATE,
                );
                m.ring(at(0.24, 1.721, -0.1), Vec3::X, 0.061, 0.017, c, 3.);
                m.beam(
                    at(0.157, 1.842, -0.22),
                    at(0.038, 1.865, 0.029),
                    0.097,
                    0.085,
                    cap,
                    1.,
                );
            }
            _ => {
                m.hull(
                    at(0.127, 1.865, -0.063),
                    v(0.073, 0.226, 0.27),
                    0.8,
                    0.34,
                    at(0.078, 0., 0.148),
                    cap,
                );
                m.glow(at(0.14, 1.861, -0.173), at(0.179, 1.947, -0.071), 0.019, c);
            }
        }
        // Earpieces, cheek seals and the vented lower mask stay on every helmet.
        m.ring(at(0.181, 1.724, -0.058), Vec3::X, 0.094, 0.022, INK, 1.);
        m.beam(
            at(0.078, 1.56, -0.283),
            at(0.161, 1.649, -0.214),
            0.062,
            0.064,
            cap,
            1.,
        );
        m.beam(
            at(0.031, 1.551, -0.319),
            at(0.056, 1.619, -0.339),
            0.014,
            0.015,
            BLACK,
            1.,
        );
        match kit.get(2) {
            0 => m.beam(
                at(0.208, 1.08, -0.145),
                at(0.11, 1.245, -0.207),
                0.059,
                0.04,
                cap,
                1.,
            ),
            1 => {
                for j in 0..3 {
                    let y = 1.09 + 0.082 * j as f32;
                    m.beam(
                        at(0.055, y, -0.237),
                        at(0.253, y + 0.065, -0.156),
                        0.064,
                        0.068,
                        cap,
                        1.,
                    );
                }
            }
            _ => m.hull(
                at(0.232, 1.278, -0.14),
                v(0.082, 0.355, 0.126),
                0.6,
                0.52,
                at(0.045, 0., -0.146),
                cap,
            ),
        }
        match kit.get(3) {
            0 => m.beam(
                at(0.302, 1.5, -0.151),
                at(0.483, 1.33, -0.141),
                0.073,
                0.041,
                STEEL,
                1.,
            ),
            1 => {
                for j in 0..3 {
                    let y = 1.326 + j as f32 * 0.084;
                    m.hull(
                        at(0.416, y, -0.044),
                        v(0.24, 0.074, 0.369),
                        0.53,
                        0.89,
                        at(-0.055, 0., 0.),
                        if j == 1 { shell } else { cap },
                    );
                }
            }
            _ => {
                if f < 0. {
                    m.hull(
                        at(0.464, 1.409, -0.055),
                        v(0.252, 0.373, 0.405),
                        0.49,
                        0.87,
                        at(-0.119, 0., 0.055),
                        cap,
                    );
                    m.glow(at(0.489, 1.368, -0.261), at(0.403, 1.537, -0.247), 0.029, c);
                }
            }
        }
        let knuckle = at(0.35, 1.13, -0.29);
        match kit.get(4) {
            0 => m.glow(at(0.404, 1.227, -0.194), at(0.382, 1.227, -0.284), 0.019, c),
            1 => m.ring(knuckle, Vec3::Z, 0.142, 0.033, cap, 1.),
            _ => {
                for i in 0..3 {
                    m.hull(
                        knuckle + at(0.092, 0.039, i as f32 * 0.076),
                        v(0.124, 0.132, 0.056),
                        0.71,
                        0.79,
                        at(0.049, 0., 0.),
                        cap,
                    );
                }
            }
        }
        for k in 0..3 {
            let x = 0.281 + 0.052 * k as f32;
            m.bar(at(x, 1.09, -0.465), at(x, 1.171, -0.489), 0.036, STEEL);
        }
        match kit.get(6) {
            0 => m.glow(at(0.192, 1.36, 0.285), at(0.309, 1.51, 0.29), 0.021, c),
            1 => m.hull(
                at(0.383, 1.616, 0.343),
                v(0.112, 0.69, 0.185),
                0.4,
                0.59,
                at(0.235, 0., 0.206),
                cap,
            ),
            _ => {
                if f < 0. {
                    m.ring(
                        v(0., 1.497, 0.303),
                        v(-0.11, 0.379, 1.),
                        0.429,
                        0.038,
                        c,
                        2.1,
                    );
                }
            }
        }
        if f < 0. || kit.get(7) > 0 {
            let length = [0.161, 0.346, 0.509][kit.get(7)];
            m.hull(
                at(0.228, 0.856 - length * 0.46, 0.079),
                v(0.118, length, 0.14),
                0.3,
                1.16,
                at(-0.061, 0., -0.082),
                if kit.get(7) == 1 { shell } else { INK },
            );
            m.bar(
                at(0.215, 0.851, -0.023),
                at(0.266, 0.891 - length, 0.054),
                0.018,
                c,
            );
        }
    }
    let stamp = v(0., 1.428, -0.258);
    match kit.get(8) {
        0 => m.glow(stamp - Vec3::X * 0.049, stamp + Vec3::X * 0.049, 0.019, cap),
        1 => {
            for f in [-1., 1.] {
                m.glow(
                    stamp + v(0.057 * f, 0.03, 0.),
                    stamp - v(0., 0.032, 0.),
                    0.017,
                    c,
                );
            }
        }
        _ => m.arc(
            stamp,
            Vec3::Z,
            0.049,
            0.016,
            0.018,
            [0.119, 5.498],
            12,
            c,
            2.55,
        ),
    }
    crate::finish::armor(&mut m, side, kit);
    m.tailor();
    m
}
// Pivot at the hip so a stride can rotate each entire leg without splitting the boot.
pub fn leg(side: usize, s: f32, kit: Suit) -> Model {
    let mut m = Model::default();
    m.hull(
        v(0., -0.213, -0.033),
        v(0.164, 0.371, 0.187),
        0.51,
        1.28,
        v(-0.042 * s, 0., 0.09),
        shell(side),
    );
    m.hull(
        v(0., -0.404, -0.09),
        v(0.197, 0.155, 0.24),
        0.5,
        1.01,
        Vec3::ZERO,
        BONE,
    );
    m.beam(
        v(0., -0.43, -0.03),
        v(0., -0.79, 0.066),
        0.149,
        0.156,
        BLACK,
        1.,
    );
    m.hull(
        v(0., -0.597, 0.03),
        v(0.162, 0.284, 0.179),
        0.64,
        1.25,
        v(0., 0., -0.08),
        SLATE,
    );
    m.glow(
        v(s * 0.102, -0.47, -0.041),
        v(s * 0.078, -0.742, 0.098),
        0.026,
        accent(side),
    );
    m.hull(
        v(0., -0.817, -0.044),
        v(0.208, 0.155, 0.393),
        0.5,
        0.81,
        v(0., 0., 0.079),
        shell(side),
    );
    m.panel(v(0., -0.888, -0.042), v(0.212, 0.048, 0.401), BLACK);
    m.glow(
        v(-0.069, -0.85, 0.156),
        v(0.069, -0.85, 0.156),
        0.035,
        accent(side),
    );
    match kit.get(5) {
        0 => m.beam(
            v(0., -0.464, -0.163),
            v(0., -0.732, -0.039),
            0.085,
            0.043,
            trim(kit),
            1.,
        ),
        1 => {
            for f in [-1., 1.] {
                m.beam(
                    v(0.062 * f, -0.449, -0.134),
                    v(0.046 * f, -0.746, -0.043),
                    0.035,
                    0.046,
                    trim(kit),
                    1.,
                );
            }
        }
        _ => m.hull(
            v(s * 0.081, -0.713, 0.122),
            v(0.14, 0.225, 0.28),
            0.41,
            0.685,
            v(-s * 0.092, 0., -0.112),
            trim(kit),
        ),
    }
    m.ring(v(s * 0.105, -0.393, -0.072), Vec3::X, 0.054, 0.021, INK, 1.);
    m.glow(
        v(s * 0.099, -0.083, -0.059),
        v(s * 0.098, -0.303, -0.119),
        0.018,
        signal(side, kit),
    );
    crate::finish::boot(&mut m, side, s, kit);
    m
}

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
    m.beam(
        v(s * 0.03, -0.16, 0.52),
        v(0., -0.018, 0.064),
        0.166,
        0.145,
        INK,
        1.,
    );
    m.beam(
        v(s * 0.03, -0.136, 0.461),
        v(0., -0.019, 0.154),
        0.205,
        0.171,
        SLATE,
        1.,
    );
    m.beam(
        v(0., -0.041, 0.327),
        v(-0.009 * s, 0.037, 0.136),
        0.172,
        0.056,
        shell(side),
        1.,
    );
    for z in [0.176f32, 0.21, 0.244] {
        m.glow(
            v(-0.060, 0.117 - z * 0.29, z),
            v(0.017, 0.117 - z * 0.29, z),
            0.012,
            signal(side, kit),
        );
    }
    m.panel(v(0., 0., 0.009), v(0.158, 0.136, 0.142), BLACK);
    for k in 0..4 {
        let y = 0.071 - k as f32 * 0.044;
        m.beam(
            v(0.069 * s, y, -0.032),
            v(-0.031 * s, y, -0.075),
            0.052,
            0.039,
            STEEL,
            1.,
        );
        m.panel(v(s * 0.066, y, -0.014), v(0.053, 0.036, 0.067), trim(kit));
    }
    m.beam(
        v(-s * 0.063, -0.021, 0.067),
        v(-s * 0.084, 0.07, -0.033),
        0.055,
        0.051,
        SLATE,
        1.,
    );
    match kit.get(4) {
        1 => m.ring(v(0., -0.044, 0.225), Vec3::Z, 0.117, 0.021, trim(kit), 1.),
        2 => {
            for k in 0..3 {
                let z = 0.16 + k as f32 * 0.069;
                m.beam(
                    v(-0.069, 0.083, z),
                    v(0.069, 0.083, z),
                    0.044,
                    0.035,
                    trim(kit),
                    1.,
                );
            }
        }
        _ => {}
    }
    crate::finish::cuff(&mut m, side, s, kit);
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
                    0x818684
                } else {
                    0x687072
                },
            );
            let y = h.y + 0.015;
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
            for i in -1..=1 {
                let dx = i as f32;
                let sign = if lateral {
                    t.at.x.signum() * t.at.z.signum()
                } else {
                    1.
                };
                for k in [-1., 1.] {
                    wall.beam(
                        v(dx * 1.07 - sign * 0.36, k * 0.72, d + 0.063),
                        v(dx * 1.07 + sign * 0.149, 0., d + 0.063),
                        0.083,
                        0.16,
                        if dx == 0. { BONE } else { shell(side) },
                        1.1,
                    );
                }
            }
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
    let moon = v(-49., 31., -103.);
    sky.orb(moon, 27., 23, 0xa95937, 0.8);
    let n = v(0.18, 0.93, -0.31).normalize();
    for (r, w, c) in [
        (31., 0.15, 0xffc890),
        (32., 0.62, 0xcb8b62),
        (33.6, 0.26, 0xffdbb2),
        (35.5, 1.33, 0x8c695f),
        (39., 0.08, 0xffdfc2),
    ] {
        sky.arc(moon, n, r, w, 0.19, [0., TAU], 128, c, 1.22);
    }
    for i in 0..18 {
        let y = i as f32 * 2.8 - 23.;
        let r = (27. * 27. - y * y).max(0.).sqrt();
        sky.arc(
            moon + n * y,
            n,
            r + 0.03,
            0.18,
            0.36,
            [0., TAU],
            80,
            if i % 3 == 0 { 0xc88255 } else { 0x8e452f },
            1.,
        );
    }
    let mut seed = 7231u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for i in 0..750 {
        let a = TAU * rnd();
        let altitude = rnd() * 1.68 - 0.18;
        let at = v(
            a.cos() * altitude.cos(),
            altitude.sin(),
            a.sin() * altitude.cos(),
        ) * 198.;
        let radius = if i % 17 == 0 {
            0.183
        } else {
            0.051 + 0.041 * rnd()
        };
        sky.bar(
            at,
            at + Vec3::Y * radius,
            radius,
            if i % 7 == 0 { 0xffbf7f } else { 0xbcd4e4 },
        );
    }
    for i in 0..57 {
        let a = TAU * i as f32 / 57.;
        let r = 46. + rnd() * 30.;
        let height = 4. + rnd() * 23.;
        let p = v(a.cos() * r, 0., a.sin() * r);
        let width = 2. + rnd() * 6.;
        sky.hull(
            p + Vec3::Y * (height * 0.5 - 25.),
            v(width, height + 50., width),
            0.48,
            0.72,
            v(0., 0., 2.),
            0x152539,
        );
        sky.hull(
            p + Vec3::Y * height,
            v(width * 0.71, 1.34, width * 0.71),
            0.48,
            0.95,
            Vec3::ZERO,
            0x354a62,
        );
        for k in 0..4 {
            let y = height - k as f32 * 2. - 2.;
            sky.beam(
                p + v(0., y, -width * 0.46),
                p + v(0., y, width * 0.46),
                width * 0.78,
                0.109,
                if i % 8 == 0 { 0xf8884b } else { 0x477b90 },
                1.15,
            );
        }
        if i % 4 == 0 {
            sky.bar(
                p + Vec3::Y * height,
                p + Vec3::Y * (height + 7.),
                0.133,
                STEEL,
            );
            sky.glow(
                p + Vec3::Y * (height + 6.91),
                p + Vec3::Y * (height + 7.21),
                0.126,
                EMBER,
            );
        }
    }
    for j in 0..3 {
        let y = j as f32 * 1.4 + 19.;
        sky.arc(
            Vec3::Y * y,
            v(0.13, 1., 0.16).normalize(),
            58.,
            1.55,
            0.31,
            [0., TAU],
            128,
            if j == 1 { 0x2c495d } else { 0x193449 },
            1.,
        );
    }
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
    [BONE, 0x334054, 0xf4aa32][kit.get(9)]
}
pub fn signal(side: usize, kit: Suit) -> u32 {
    [accent(side), 0xd68dff, 0xf9f35d][kit.get(10)]
}
