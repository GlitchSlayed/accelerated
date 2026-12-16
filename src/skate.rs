//! Yard skates. Broad split skids use two independent detachable groups.
//! The crew cell, exchange rack and service hood are independent of the skids.
//! All markings and surface seams are built in the mesh; no imported assets.
use crate::geo::*;
use bevy::prelude::*;
use std::f32::consts::TAU;

const RUBBER: u32 = 0x10191d;
const METAL: u32 = 0x526066;
const PLATE: u32 = 0x303c40;
const SEAM: u32 = 0x192328;
const CREAM: u32 = 0xb3ad94;
const GLASS: u32 = 0x132e39;
const HONEY: u32 = 0xd89738;
const VIOLET: u32 = 0x9b8cf2;

#[derive(Clone, Copy)]
struct Livery {
    body: u32,
    plate: u32,
    stripe: u32,
    signal: u32,
    tender: bool,
    relay: bool,
    length: f32,
}

pub fn build(side: usize, index: usize, part: usize) -> Model {
    let suit = Livery {
        body: [0x24535e, 0x8a3e31][side],
        plate: match index {
            3 => 0x646f74,
            5 => 0x737575,
            _ => 0x888974,
        },
        stripe: match index {
            3 => 0x78c4cd,
            5 => VIOLET,
            _ => HONEY,
        },
        signal: accent(side),
        tender: index == 9,
        relay: index == 5,
        length: match index {
            3 => 1.14,
            5 => 1.06,
            _ => 1.00,
        },
    };
    let mut m = Model::default();
    match part {
        0 => keel(&mut m, suit),
        1 | 2 => skid(&mut m, suit, if part == 1 { -1. } else { 1. }),
        3 => carriage(&mut m, suit),
        4 => canopy(&mut m, suit),
        _ => unreachable!(),
    }
    m.soften();
    m
}

// Stack of split stamped fairings, each inset a fraction to catch the sun.
fn keel(m: &mut Model, s: Livery) {
    let l = s.length;
    m.loft(
        v(0., 0.49, 0.),
        &[
            [-0.25, 0.322, 1.11 * l, 0.02],
            [-0.237, 0.413, 1.18 * l, 0.02],
            [-0.181, 0.49, 1.27 * l, 0.],
            [-0.082, 0.558, 1.398 * l, -0.021],
            [0.042, 0.584, 1.432 * l, -0.018],
            [0.185, 0.532, 1.23 * l, 0.061],
            [0.235, 0.425, 1.078 * l, 0.098],
        ],
        0.59,
        SEAM,
    );
    m.loft(
        v(0., 0.498, 0.),
        &[
            [-0.113, 0.529, 1.341 * l, -0.073],
            [-0.061, 0.583, 1.413 * l, -0.084],
            [-0.032, 0.591, 1.434 * l, -0.081],
            [0.018, 0.582, 1.399 * l, -0.067],
        ],
        0.51,
        METAL,
    );
    m.loft(
        v(0., 0.62, -0.86 * l),
        &[
            [-0.135, 0.436, 0.664 * l, 0.],
            [-0.077, 0.45, 0.639 * l, 0.012],
            [0.087, 0.365, 0.424 * l, 0.178],
            [0.117, 0.319, 0.37 * l, 0.192],
        ],
        0.49,
        s.body,
    );
    // Inset identification slit, two set-back recovery eyes and a keel runner.
    for sign in [-1., 1.] {
        m.beam(
            v(0.028 * sign, 0.469, -1.544 * l),
            v(0.326 * sign, 0.50, -1.493 * l),
            0.058,
            0.083,
            RUBBER,
            1.,
        );
        m.glow(
            v(0.041 * sign, 0.475, -1.577 * l),
            v(0.264 * sign, 0.495, -1.542 * l),
            0.016,
            s.signal,
        );
        for k in 0..4 {
            let x = (0.027 + k as f32 * 0.047) * sign;
            m.beam(
                v(x, 0.583, -1.402 * l),
                v(x, 0.703, -1.13 * l),
                0.021,
                0.009,
                PLATE,
                1.,
            );
        }
        let path = [
            v(0.055 * sign, 0.54, -1.551 * l),
            v(0.095 * sign, 0.698, -1.112 * l),
            v(0.115 * sign, 0.74, -0.914 * l),
        ];
        m.filament(&path, 0.024, s.stripe, 1.);
        // Shoulders seat into the lower tray; the dark inset stays with the chassis.
        let x = sign * 0.47;
        m.loft(
            v(x, 0.61, 0.),
            &[
                [-0.22, 0.128, 1.194 * l, -0.08],
                [-0.107, 0.192, 1.226 * l, -0.071],
                [0.07, 0.183, 1.156 * l, -0.025],
                [0.131, 0.147, 1.041 * l, 0.058],
            ],
            0.58,
            PLATE,
        );
        m.plate(
            &[
                v(0.31 * sign, 0.699, -1.139 * l),
                v(0.51 * sign, 0.638, -1.236 * l),
                v(0.645 * sign, 0.694, -0.747 * l),
                v(0.551 * sign, 0.816, -0.137 * l),
                v(0.395 * sign, 0.82, -0.295 * l),
            ],
            Vec3::NEG_Y * 0.11,
            s.plate,
        );
        m.beam(
            v(0.447 * sign, 0.685, -1.189 * l),
            v(0.53 * sign, 0.747, -0.693 * l),
            0.061,
            0.026,
            s.body,
            1.,
        );
        for k in 0..6 {
            let z = 0.52 + 0.08 * k as f32;
            m.beam(
                v(x * 0.68, 0.776, z),
                v(x * 1.13, 0.751, z + 0.024),
                0.047,
                0.033,
                METAL,
                1.,
            );
        }
        for z in [-0.665, 0.562] {
            m.hull(
                v(0.59 * sign, 0.434, z),
                v(0.282, 0.224, 0.273),
                0.48,
                0.85,
                Vec3::Z * 0.052,
                RUBBER,
            );
            m.beam(
                v(0.48 * sign, 0.472, z),
                v(0.785 * sign, 0.497, z + 0.056),
                0.155,
                0.153,
                METAL,
                1.,
            );
            for i in 0..4 {
                let a = 0.52 + 0.048 * i as f32;
                m.hull(
                    v(a * sign, 0.472, z),
                    v(0.019, 0.177, 0.205),
                    0.31,
                    1.,
                    Vec3::ZERO,
                    SEAM,
                );
            }
        }
    }
}

fn skid(m: &mut Model, s: Livery, f: f32) {
    let x = f * 0.762;
    let l = s.length;
    // Continuous sole and inset float pads. No disc suspended below an open fender.
    m.loft(
        v(x, 0.429, -0.06),
        &[
            [-0.259, 0.122, 1.139 * l, 0.075],
            [-0.231, 0.208, 1.22 * l, 0.051],
            [-0.168, 0.255, 1.278 * l, 0.042],
            [-0.044, 0.267, 1.298 * l, 0.],
            [0.074, 0.244, 1.204 * l, 0.013],
            [0.139, 0.216, 1.129 * l, 0.024],
        ],
        0.44,
        RUBBER,
    );
    for z in [-0.719, 0.612] {
        let p = v(x, 0.206, z * l);
        for (r, d, h, col) in [
            (0.226, 0.053, 0.123, PLATE),
            (0.189, 0.027, 0.145, METAL),
            (0.126, 0.029, 0.129, s.signal),
        ] {
            m.arc(
                p,
                Vec3::Y,
                r,
                d,
                h,
                [0., TAU],
                27,
                col,
                if col == s.signal { 2.23 } else { 1. },
            );
        }
    }
    m.loft(
        v(x, 0.552, -0.029),
        &[
            [-0.136, 0.252, 1.313 * l, -0.023],
            [-0.067, 0.276, 1.327 * l, -0.026],
            [0.012, 0.264, 1.302 * l, -0.012],
            [0.123, 0.221, 1.142 * l, 0.038],
            [0.161, 0.174, 1.064 * l, 0.071],
        ],
        0.49,
        s.body,
    );
    m.beam(
        v(1.024 * f, 0.382, -1.022 * l),
        v(1.024 * f, 0.382, 0.907 * l),
        0.044,
        0.151,
        SEAM,
        1.,
    );
    m.glow(
        v(1.049 * f, 0.335, -0.908 * l),
        v(1.049 * f, 0.335, 0.69 * l),
        0.017,
        s.signal,
    );
    let lamp = v(x, 0.503, -1.367 * l);
    m.hull(
        lamp,
        v(0.37, 0.121, 0.128),
        0.45,
        0.83,
        Vec3::Z * 0.012,
        SEAM,
    );
    for k in 0..3 {
        let q = lamp + v((k as f32 - 1.) * 0.087, 0., -0.067);
        m.beam(
            q - Vec3::X * 0.034,
            q + Vec3::X * 0.034,
            0.019,
            0.031,
            0xd9faff,
            3.5,
        );
    }
    // A long shoulder and a removable service strip, separated by exposed rubber.
    for k in 0..3 {
        let z = (-0.76 + 0.683 * k as f32) * l;
        let center = v(x, 0.662, z);
        let col = if k == 1 { s.body } else { s.plate };
        m.loft(
            center,
            &[
                [-0.079, 0.254, 0.341 * l, 0.],
                [-0.035, 0.248, 0.334 * l, 0.],
                [0.055, 0.208, 0.302 * l, 0.025],
                [0.088, 0.175, 0.265 * l, 0.058],
            ],
            0.43,
            col,
        );
        m.bar(
            center + v(0.217 * f, 0.038, -0.199),
            center + v(0.217 * f, 0.038, 0.209),
            0.016,
            METAL,
        );
        for i in 0..3 {
            let u = -0.132 + 0.074 * i as f32;
            m.beam(
                center + v(-0.097, 0.091, u),
                center + v(0.108, 0.091, u + 0.034),
                0.041,
                0.018,
                SEAM,
                1.,
            );
        }
        let c = center + v(f * 0.13, 0.091, 0.166);
        m.beam(
            c - Vec3::X * f * 0.152,
            c + Vec3::X * f * 0.023,
            0.025,
            0.009,
            if k == 1 { CREAM } else { s.stripe },
            1.06,
        );
        for zz in [-0.182, 0.226] {
            let a = center + v(f * 0.139, 0.092, zz);
            m.arc(a, Vec3::Y, 0.022, 0.009, 0.011, [0., TAU], 6, METAL, 1.);
        }
    }
    for i in -3..=3 {
        let z = i as f32 * 0.243;
        m.plate(
            &[
                v(f * 1.041, 0.405, z - 0.112),
                v(f * 1.038, 0.539, z - 0.043),
                v(f * 1.038, 0.539, z + 0.098),
                v(f * 1.041, 0.405, z + 0.03),
            ],
            Vec3::X * (-f * 0.027),
            if i == 0 { s.stripe } else { PLATE },
        );
    }
    if !s.tender {
        let tip = if s.relay { 1.42 } else { 1.094 };
        m.plate(
            &[
                v(x, 0.672, 0.659),
                v(x * 1.11, tip, 1.24),
                v(x * 1.11, tip, 1.404),
                v(x * 1.071, 0.569, 1.114),
            ],
            Vec3::X * f * 0.058,
            PLATE,
        );
        m.filament(
            &[
                v(x * 1.13, tip, 1.246),
                v(x * 1.13, tip, 1.402),
                v(x * 1.089, 0.942, 1.289),
            ],
            0.019,
            s.stripe,
            1.51,
        );
    }
}

fn carriage(m: &mut Model, s: Livery) {
    let z = 1.221 * s.length;
    m.hull(
        v(0., 0.521, z),
        v(1.13, 0.41, 0.47),
        0.31,
        0.83,
        Vec3::Z * 0.031,
        PLATE,
    );
    let rear = z + 0.249;
    for f in [-1., 1.] {
        let x = 0.324 * f;
        let c = v(x, 0.524, rear);
        for (r, w, h, col, g) in [
            (0.174, 0.037, 0.153, RUBBER, 1.),
            (0.144, 0.033, 0.159, METAL, 1.),
            (0.114, 0.017, 0.134, s.signal, 2.3),
        ] {
            m.arc(c, Vec3::Z, r, w, h, [0., TAU], 26, col, g);
        }
        for j in 0..14 {
            let u = TAU * j as f32 / 14.;
            m.beam(
                c + v(0.119 * u.cos(), 0.119 * u.sin(), 0.075),
                c + v(0.146 * (u + 0.203).cos(), 0.146 * (u + 0.203).sin(), 0.091),
                0.019,
                0.014,
                RUBBER,
                1.,
            );
        }
        m.hull(
            v(x, 0.753, z),
            v(0.528, 0.151, 0.455),
            0.44,
            0.81,
            -Vec3::Z * 0.061,
            s.body,
        );
        m.glow(
            v(x - f * 0.124, 0.774, rear - 0.021),
            v(x + f * 0.14, 0.774, rear - 0.021),
            0.028,
            0xff6731,
        );
        let edge = v(f * 0.554, 0.36, rear);
        m.filament(
            &[
                edge - v(0., 0., 0.321),
                edge,
                edge - v(f * 0.328, 0.031, 0.),
            ],
            0.048,
            METAL,
            1.,
        );
    }
    for k in 0..5 {
        let y = 0.405 + 0.067 * k as f32;
        m.beam(
            v(-0.103, y, rear),
            v(0.103, y, rear),
            0.09,
            0.038,
            METAL,
            1.,
        );
    }
}

fn canopy(m: &mut Model, s: Livery) {
    let roof = if s.tender { 1.264 } else { 1.124 };
    let dy = roof - 1.12;
    m.loft(
        Vec3::ZERO,
        &[
            [0.625, 0.527, 0.795, -0.047],
            [0.767, 0.493, 0.782, 0.009],
            [0.81, 0.479, 0.738, 0.04],
            [roof - 0.042, 0.342, 0.394, 0.191],
            [roof, 0.278, 0.34, 0.213],
        ],
        0.53,
        GLASS,
    );
    // Layered window gaskets frame the smoked cabin. The utility hood is
    // taller; a cable saddle and twin spools replace the old floating icon.
    for f in [-1., 1.] {
        let nose = v(f * 0.426, 0.772, -0.565);
        let brow = v(f * 0.322, roof - 0.034, -0.15);
        m.beam(nose, brow, 0.062, 0.052, METAL, 1.);
        let ledge = [
            v(f * 0.46, 0.751, -0.437),
            v(f * 0.491, 0.781, 0.341),
            v(f * 0.393, 0.854, 0.661),
        ];
        m.filament(&ledge, 0.057, SEAM, 1.);
        m.beam(
            v(f * 0.493, 0.747, 0.352),
            v(f * 0.33, roof, 0.368),
            0.15,
            0.085,
            s.body,
            1.,
        );
        m.plate(
            &[
                v(f * 0.49, 0.688, 0.579),
                v(f * 0.348, roof - 0.013, 0.54),
                v(f * 0.304, roof - 0.03, 0.71),
                v(f * 0.418, 0.712, 1.057),
            ],
            Vec3::X * (-f * 0.084),
            s.plate,
        );
        for k in 0..4 {
            let inset = k as f32 * 0.035;
            let c = v(
                f * (0.399 + 0.35 * inset),
                roof - 0.113 - inset,
                0.624 + 0.59 * inset,
            );
            m.beam(c, c + Vec3::Z * 0.129, 0.024, 0.014, SEAM, 1.);
        }
        m.beam(
            v(0.011 * f, 0.781, -0.79),
            v(0.422 * f, 0.781, -0.623),
            0.077,
            0.053,
            RUBBER,
            1.,
        );
        m.beam(
            v(0.135 * f, 0.777, -0.361),
            v(0.453 * f, 0.761, -0.542),
            0.044,
            0.033,
            PLATE,
            1.,
        );
        let q = v(f * 0.353, roof + 0.033, -0.062);
        m.beam(
            q - Vec3::Z * 0.101,
            q + Vec3::Z * 0.414,
            0.081,
            0.074,
            PLATE,
            1.,
        );
        for j in [0., 0.075] {
            m.beam(
                q + v(f * 0.046, 0.003, j),
                q + v(f * 0.046, 0.003, j + 0.055),
                0.011,
                0.028,
                s.stripe,
                1.62,
            );
        }
    }
    m.beam(
        v(0., 0.749, -0.811),
        v(0., roof - 0.012, -0.221),
        0.032,
        0.05,
        SEAM,
        1.,
    );
    m.loft(
        v(0., roof, 0.202),
        &[
            [-0.038, 0.379, 0.456, 0.],
            [-0.013, 0.411, 0.45, 0.],
            [0.038, 0.376, 0.425, 0.018],
            [0.056, 0.333, 0.376, 0.009],
        ],
        0.51,
        s.body,
    );
    for x in [-0.167, 0., 0.167] {
        m.beam(
            v(x, roof + 0.059, -0.064),
            v(x, roof + 0.059, 0.428),
            0.097,
            0.019,
            PLATE,
            1.,
        );
    }
    for f in [-1., 1.] {
        // Framed wraparound quarterlights and inset registry strips.
        let top = v(0.31 * f, roof - 0.036, -0.202);
        let foot = v(0.392 * f, 0.781, -0.715);
        let chin = v(0.021 * f, 0.804, -0.729);
        m.beam(foot, top, 0.043, 0.05, METAL, 1.);
        m.beam(chin, foot, 0.04, 0.05, SEAM, 1.);
        m.beam(top, top - Vec3::X * f * 0.313, 0.06, 0.03, RUBBER, 1.);
        for k in 0..4 {
            let p = foot.lerp(top, 0.14 + 0.045 * k as f32) - v(0., 0., 0.019);
            m.bar(
                p - Vec3::X * f * 0.019,
                p + Vec3::X * f * 0.02,
                0.009,
                CREAM,
            );
        }
        // Serrated sacrificial cheek and swept handrail.
        let hinge = v(f * 0.547, 0.701, -0.728);
        m.contour(hinge, v(0.124, 0.134, 0.203), SEAM);
        m.arc(
            hinge + Vec3::Z * (-0.103),
            Vec3::Z,
            0.044,
            0.013,
            0.02,
            [0., TAU],
            13,
            METAL,
            1.,
        );
        m.filament(
            &[
                hinge,
                hinge + v(-f * 0.041, 0.113, 0.066),
                hinge + v(-f * 0.102, 0.164, 0.397),
            ],
            0.027,
            METAL,
            1.,
        );
        for k in 0..5 {
            let z = -1.073 + k as f32 * 0.047;
            let y = 0.69 + (k as f32) * 0.012;
            m.beam(
                v(0.411 * f, y, z),
                v(0.558 * f, y + 0.005, z + 0.034),
                0.028,
                0.048,
                PLATE,
                1.,
            );
        }
    }
    m.beam(
        v(0., 0.766, -0.83),
        v(0., roof + 0.006, -0.241),
        0.061,
        0.055,
        METAL,
        1.,
    );
    if s.tender {
        for f in [-1., 1.] {
            let p = v(0.206 * f, 1.022 + dy, 0.876);
            m.hull(
                p,
                v(0.388, 0.514, 0.501),
                0.44,
                0.91,
                Vec3::Z * 0.051,
                METAL,
            );
            for k in 0..9 {
                let c = p + Vec3::Z * (0.04 * k as f32 - 0.152);
                m.arc(
                    c,
                    Vec3::Z,
                    0.249,
                    0.035,
                    0.036,
                    [0., TAU],
                    19,
                    if k % 4 == 0 { HONEY } else { RUBBER },
                    1.,
                );
            }
            let q = v(f * 0.272, roof + 0.106, 0.461);
            m.filament(
                &[
                    q - v(0., 0.129, 0.408),
                    q - Vec3::Z * 0.359,
                    q,
                    q + v(0., -0.091, 0.163),
                ],
                0.042,
                HONEY,
                1.,
            );
            m.hull(
                v(0.417 * f, 0.983, 0.829),
                v(0.081, 0.386, 0.353),
                0.22,
                0.93,
                Vec3::Z * 0.025,
                s.body,
            );
        }
    } else if s.relay {
        for f in [-1., 1.] {
            let q = v(f * 0.252, roof + 0.075, 0.455);
            m.beam(q, q + v(-f * 0.05, 0.27, 0.28), 0.085, 0.099, SEAM, 1.);
            m.glow(
                q + v(-f * 0.05, 0.27, 0.28),
                q + v(-f * 0.05, 0.27, 0.602),
                0.035,
                VIOLET,
            );
        }
    }
}
