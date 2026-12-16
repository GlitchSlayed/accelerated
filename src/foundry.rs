//! The pilot's pressure suit. All visible parts are authored here in metres.
//! Local forward is -Z. Curved glass and its horizon are baked into the mesh,
//! not an imported material or a screen-space overlay.
use crate::{art::signal, geo::*};
use accelerated::equipment::Suit;
use bevy::prelude::*;
use std::f32::consts::TAU;

const RUBBER: u32 = 0x141d27;
const OXIDE: u32 = 0x34404a;
const WEAVE: u32 = 0x4f5c55;
const EDGE: u32 = 0x8f9e9d;
const WARN: u32 = 0xf38c23;
const PARCHMENT: u32 = 0xbec2b1;
const GRAPHITE: u32 = 0x222b32;

fn ceramic(kit: Suit) -> u32 {
    [0x97a59c, 0x4a535e, 0xbf7632][kit.get(9)]
}
fn pigment(side: usize) -> u32 {
    [0x17626a, 0x994939][side]
}

fn stud(m: &mut Model, p: Vec3, r: f32) {
    m.arc(
        p,
        Vec3::Z,
        r * 0.75,
        r * 0.50,
        r * 0.62,
        [0., TAU],
        8,
        0x869495,
        1.05,
    );
    m.bar(
        p - v(r * 0.48, r * 0.28, 0.),
        p + v(r * 0.48, r * 0.28, 0.),
        r * 0.43,
        RUBBER,
    );
}
fn face_window(m: &mut Model, kit: Suit) {
    // The courier canopy extends past the temples. Height varies across its
    // width; each shell family has a different optical taper and brow.
    let lens = |u: f32, t: f32| {
        let h = u.abs();
        let x = u * (0.118 + 0.013 * t);
        let bottom =
            -0.044 + h * 0.014 + 0.017 * h.powi(6) + if kit.get(1) == 2 { h * 0.018 } else { 0. };
        let top = 0.054 - 0.012 * h.powi(6) + 0.008 * (h * 2.65).sin();
        let y = bottom * (1. - t) + top * t;
        let z =
            -0.169 - 0.013 * t + 0.029 * h * h + 0.052 * h.powi(5) + 0.012 * (2. * t - 1.).powi(2);
        v(x, y, z)
    };
    let spectrum = [
        [0x132737, 0x0c4550, 0x178887, 0x6fd8cb, 0xcefcf2, 0x224d5b],
        [0x291d35, 0x5b3570, 0x996eb3, 0xffb5b1, 0xffe1cb, 0x443a68],
        [0x371b10, 0x84412b, 0xe17421, 0xffbc42, 0xffe68e, 0x7f3918],
    ][kit.get(1)];
    const N: usize = 48;
    for k in 0..N {
        let a = 2. * k as f32 / N as f32 - 1.;
        let b = 2. * (k + 1) as f32 / N as f32 - 1.;
        let depth = 0.81 + 0.19 * (3. * a).cos();
        for j in 0..20 {
            let t = j as f32 / 20.;
            let s = t + 0.05;
            let band = if j <= 2 {
                0
            } else if j <= 7 {
                1
            } else if j == 8 {
                0
            } else if j <= 10 {
                2
            } else if j <= 14 {
                3
            } else if j <= 16 {
                4
            } else {
                5
            };
            let bright = matches!(k, 3 | 4 | 10 | 26 | 27 | 35 | 39 | 40 | 41) && j > 8 && j < 17;
            let shade = if bright { 1.91 } else { 1. };
            let gain = if j < 9 {
                0.76 + t * 1.2
            } else {
                2.33 - 1.0 * t
            };
            m.skin(
                &[lens(a, t), lens(b, t), lens(b, s), lens(a, s)],
                Vec3::ZERO,
                spectrum[band],
                depth * shade * gain,
            );
        }
        for t in [0., 1.] {
            m.bar(lens(a, t), lens(b, t), 0.012, RUBBER);
            m.bar(
                lens(a, t) + v(0., 0., -0.006),
                lens(b, t) + v(0., 0., -0.006),
                0.0025,
                EDGE,
            );
        }
    }
    // Thin etched column marks on the inside of the canopy.
    for j in -9..=9 {
        let u = j as f32 * 0.097;
        let point = |t| lens(u, t) - Vec3::Z * 0.0016;
        m.beam(
            point(0.13),
            point(if j % 3 == 0 { 0.228 } else { 0.17 }),
            0.0011,
            0.0011,
            spectrum[4],
            1.5,
        );
    }
}
fn helmet(side: usize, kit: Suit) -> Model {
    let mut m = Model::default();
    let enamel = ceramic(kit);
    let signal = signal(side, kit);
    let paint = pigment(side);
    m.loft(
        Vec3::ZERO,
        &[
            [-0.128, 0.072, 0.078, -0.034],
            [-0.112, 0.087, 0.095, -0.032],
            [-0.068, 0.115, 0.124, -0.008],
            [-0.002, 0.135, 0.138, 0.001],
            [0.055, 0.137, 0.146, 0.004],
            [0.106, 0.115, 0.125, 0.008],
            [0.137, 0.067, 0.076, 0.008],
        ],
        0.82,
        GRAPHITE,
    );
    m.loft(
        Vec3::ZERO,
        &[
            [0.052, 0.138, 0.142, -0.009],
            [0.062, 0.14, 0.145, -0.012],
            [0.082, 0.137, 0.142, -0.011],
            [0.103, 0.127, 0.135, -0.008],
            [0.119, 0.116, 0.119, -0.005],
            [0.136, 0.087, 0.105, 0.],
            [0.142, 0.06, 0.079, 0.],
            [0.144, 0.036, 0.047, 0.],
        ],
        0.78,
        enamel,
    );
    face_window(&mut m, kit);
    for f in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| v(x * f, y, z);
        let z = Vec3::Z;
        // Floating twin brow casting; the seam continues over the dome.
        let brow = if kit.get(0) == 1 { 0.104 } else { 0.09 };
        m.plate(
            &[
                p(0.001, 0.058, -0.183),
                p(0.101, 0.062, -0.156),
                p(0.142, 0.05, -0.099),
                p(0.132, brow, -0.087),
                p(0.072, brow + 0.008, -0.147),
                p(0.001, brow, -0.174),
            ],
            z * 0.023,
            enamel,
        );
        m.filament(
            &[
                p(0.001, 0.057, -0.185),
                p(0.092, 0.061, -0.161),
                p(0.136, 0.055, -0.112),
            ],
            0.0055,
            OXIDE,
            1.,
        );
        let ridge = if kit.get(0) == 2 { 0.038 } else { 0. };
        m.plate(
            &[
                p(0.029, 0.094, -0.169),
                p(0.096, 0.097, -0.131),
                p(0.083, 0.14 + ridge, -0.042),
                p(0.061, 0.144 + ridge, 0.086),
                p(0.024, 0.144, 0.061),
                p(0.017, 0.139, -0.076),
            ],
            -Vec3::Y * 0.025,
            if kit.get(0) == 0 { OXIDE } else { paint },
        );
        m.filament(
            &[
                p(0.063, 0.1, -0.154),
                p(0.048, 0.14, -0.079),
                p(0.047, 0.147, 0.062),
            ],
            0.005,
            PARCHMENT,
            1.,
        );
        let sidewall = p(0.14, 0., 0.005);
        m.contour(sidewall, v(0.038, 0.152, 0.146), RUBBER);
        m.arc(
            p(0.162, -0.011, 0.013),
            Vec3::X,
            0.055,
            0.026,
            0.018,
            [0., TAU],
            12,
            OXIDE,
            1.,
        );
        m.arc(
            p(0.173, -0.011, 0.013),
            Vec3::X,
            0.038,
            0.009,
            0.009,
            [-0.63, 3.85],
            24,
            EDGE,
            1.,
        );
        m.arc(
            p(0.179, -0.011, 0.013),
            Vec3::X,
            0.034,
            0.004,
            0.006,
            [0.31, 2.4],
            24,
            signal,
            3.2,
        );
        m.hull(
            p(0.166, 0.001, 0.018),
            v(0.026, 0.059, 0.059),
            0.68,
            0.84,
            p(0., 0., 0.017),
            paint,
        );
        // A narrow, asymmetric data strip rather than a solid mirrored face.
        m.plate(
            &[
                p(0.132, 0.056, -0.114),
                p(0.121, -0.008, -0.09),
                p(0.158, -0.038, -0.047),
                p(0.169, 0.043, -0.055),
                p(0.155, 0.073, -0.073),
            ],
            z * 0.022,
            enamel,
        );
        let count = if kit.get(1) == 2 { 3 } else { 1 };
        for k in 0..count {
            let y = 0.031 - 0.012 * k as f32;
            m.glow(
                p(0.14, y, -0.105),
                p(0.155, y + 0.004, -0.086),
                0.004,
                signal,
            );
        }
        m.plate(
            &[
                p(0.117, -0.005, -0.110),
                p(0.148, -0.036, -0.077),
                p(0.134, -0.082, -0.084),
                p(0.073, -0.122, -0.149),
                p(0.025, -0.109, -0.174),
                p(0.056, -0.052, -0.165),
            ],
            z * 0.035,
            enamel,
        );
        m.plate(
            &[
                p(0.12, -0.018, -0.119),
                p(0.132, -0.034, -0.103),
                p(0.105, -0.064, -0.138),
                p(0.061, -0.096, -0.167),
                p(0.051, -0.078, -0.176),
                p(0.065, -0.055, -0.169),
            ],
            z * 0.011,
            OXIDE,
        );
        for j in 0..4 {
            let x = 0.068 + 0.011 * j as f32;
            let y = -0.079 + 0.009 * j as f32;
            let z = -0.173 + 0.007 * j as f32;
            m.bar(
                p(x, y, z),
                p(x + 0.009, y + 0.013, z + 0.003),
                0.005,
                RUBBER,
            );
        }
        m.filament(
            &[
                p(0.083, -0.097, -0.151),
                p(0.135, -0.065, -0.091),
                p(0.162, -0.034, -0.038),
            ],
            0.007,
            WARN,
            1.,
        );
        stud(&mut m, p(0.096, -0.081, -0.15), 0.0055);
    }
    m.plate(
        &[
            v(-0.058, -0.058, -0.177),
            v(-0.031, -0.031, -0.17),
            v(0.031, -0.031, -0.17),
            v(0.058, -0.058, -0.177),
            v(0.048, -0.108, -0.183),
            v(0., -0.132, -0.178),
            v(-0.048, -0.108, -0.183),
        ],
        Vec3::Z * 0.069,
        OXIDE,
    );
    m.plate(
        &[
            v(-0.037, -0.06, -0.187),
            v(0.037, -0.06, -0.187),
            v(0.027, -0.1, -0.19),
            v(-0.027, -0.1, -0.19),
        ],
        Vec3::Z * 0.013,
        RUBBER,
    );
    for i in -3..=3 {
        let x = 0.009 * i as f32;
        m.beam(
            v(x, -0.066, -0.189),
            v(x * 0.81, -0.098, -0.192),
            0.002,
            0.0039,
            OXIDE,
            1.,
        );
    }
    m.glow(
        v(-0.013, -0.111, -0.186),
        v(0.013, -0.111, -0.186),
        0.0026,
        signal,
    );
    // Serial lamp and a raised radio tab give the left side a different read.
    m.contour(v(-0.139, 0.079, -0.037), v(0.055, 0.039, 0.128), GRAPHITE);
    m.glow(
        v(-0.152, 0.08, -0.104),
        v(-0.127, 0.08, -0.104),
        0.009,
        signal,
    );
    m.bar(
        v(-0.153, 0.038, 0.042),
        v(-0.17, 0.155, 0.072),
        0.008,
        OXIDE,
    );
    m.bar(v(-0.17, 0.155, 0.072), v(-0.172, 0.172, 0.076), 0.009, WARN);
    m
}
/// A real maintenance alcove, shared by Dispatch and the close-up rig.
/// Recessed waveguide slots provide the only large light sources in the set.
pub fn bay() -> Model {
    let mut m = Model::default();
    m.panel(v(0., -0.09, 0.), v(12., 0.18, 10.), OXIDE);
    m.panel(v(0., 2.2, 5.), v(25., 6., 0.44), 0x161f2a);
    m.arc(
        v(-0.45, 1.5, 2.25),
        Vec3::Z,
        1.94,
        0.55,
        0.28,
        [0., TAU],
        96,
        GRAPHITE,
        1.,
    );
    for n in 0..36 {
        let a = n as f32 * TAU / 36.;
        m.arc(
            v(-0.45, 1.5, 2.09),
            Vec3::Z,
            1.79,
            0.23,
            0.15,
            [a, a + 0.15],
            6,
            OXIDE,
            0.86,
        );
        m.arc(
            v(-0.45, 1.5, 1.985),
            Vec3::Z,
            1.68,
            0.016,
            0.019,
            [a, a + 0.108],
            5,
            if n % 5 == 0 { WARN } else { 0x86e7ea },
            if n % 5 == 0 { 4. } else { 1.7 },
        );
    }
    for i in -11..=11 {
        let x = 0.47 * i as f32;
        let c = if i % 2 == 0 { 0x293746 } else { 0x192634 };
        m.hull(
            v(x, 1.96, 3.),
            v(0.41, 4.39, 0.39),
            0.19,
            0.92,
            v(0.39, 0., 0.),
            c,
        );
        m.beam(
            v(x - 0.185, 0.35, 2.775),
            v(x + 0.14, 3.7, 2.775),
            0.023,
            0.026,
            if i % 6 == 0 { 0xa1e5dd } else { 0x425662 },
            1.8,
        );
        m.panel(v(x - 0.08, 1.25, 2.78), v(0.31, 0.5, 0.09), GRAPHITE);
    }
    for f in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| v(x * f, y, z);
        for i in 0..5 {
            let x = 1.85 + 0.29 * i as f32;
            m.beam(
                p(x, 0., 1.41),
                p(x + 0.84, 3.8, 1.45),
                0.22,
                0.22,
                WEAVE,
                0.47,
            );
            m.beam(
                p(x + 0.05, 0.1, 1.27),
                p(x + 0.78, 3.5, 1.31),
                0.032,
                0.02,
                if i == 2 { 0xff8a44 } else { EDGE },
                2.,
            );
        }
        m.bar(p(0.87, 0.002, -1.75), p(0.87, 0.002, 2.), 0.024, EDGE);
    }
    for n in 0..12 {
        let a = TAU * n as f32 / 12.;
        m.arc(
            v(-0.43, 0.008, 0.),
            Vec3::Y,
            0.81,
            0.076,
            0.013,
            [a, a + 0.47],
            12,
            EDGE,
            0.72,
        );
        m.arc(
            v(-0.43, 0.015, 0.),
            Vec3::Y,
            0.76,
            0.013,
            0.012,
            [a, a + 0.45],
            12,
            TIDE,
            3.,
        );
    }
    m
}

fn textile(m: &mut Model, a: Vec3, b: Vec3, width: f32) {
    let dir = (b - a).normalize();
    let across = Vec3::Z.cross(dir).normalize();
    let knots = [
        a - across * width,
        a + across * width,
        b + across * width,
        b - across * width,
    ];
    m.plate(&knots, Vec3::Z * 0.019, WEAVE);
    for f in [-1., 1.] {
        let seam = across * width * f * 0.79 - Vec3::Z * 0.003;
        for n in 0..13 {
            let t = n as f32 / 13.;
            m.bar(
                a.lerp(b, t) + seam,
                a.lerp(b, t + 0.039) + seam,
                0.0016,
                0x949477,
            );
        }
    }
    for n in 0..4 {
        let x = across * (width * 0.40 * (n as f32 - 1.5)) - Vec3::Z * 0.001;
        m.bar(a + x, b + x, 0.0015, 0x41473f);
    }
}
fn chest(m: &mut Model, side: usize, kit: Suit) {
    let paint = pigment(side);
    let light = signal(side, kit);
    let ceramic = ceramic(kit);
    let z = Vec3::Z;
    // Pleated pressure seal, not a cylinder protruding from the collar.
    for j in 0..6 {
        let u = j as f32;
        m.loft(
            Vec3::Y * (1.485 + u * 0.016),
            &[
                [0., 0.112, 0.119, -0.026],
                [0.007, 0.116, 0.128, -0.026],
                [0.014, 0.114, 0.127, -0.026],
                [0.018, 0.104, 0.116, -0.026],
            ],
            0.87,
            if j % 2 == 1 { RUBBER } else { 0x2c373e },
        );
    }
    for f in [-1., 1.] {
        // Pull the clavicle outward, not the shoulder guard. The extra
        // span lives between the sternum and arm socket. Everything beyond
        // the acromion moves together, preserving the width of the casting.
        let p = |x: f32, y: f32, z: f32| {
            let reach = 0.062 * ((x - 0.043) / 0.162).clamp(0., 1.);
            v((x + reach) * f, y, z)
        };
        let plate = |m: &mut Model, coords: &[[f32; 3]], depth: f32, col: u32| {
            m.plate(
                &coords
                    .iter()
                    .map(|&[x, y, z]| p(x, y, z))
                    .collect::<Vec<_>>(),
                z * depth,
                col,
            );
        };
        plate(
            m,
            &[
                [0.001, 1.32, -0.243],
                [0.001, 1.449, -0.247],
                [0.094, 1.485, -0.212],
                [0.186, 1.451, -0.194],
                [0.207, 1.373, -0.173],
                [0.134, 1.283, -0.213],
            ],
            0.046,
            OXIDE,
        );
        plate(
            m,
            &[
                [0.01, 1.332, -0.255],
                [0.01, 1.431, -0.256],
                [0.084, 1.463, -0.229],
                [0.154, 1.441, -0.211],
                [0.169, 1.385, -0.207],
                [0.115, 1.322, -0.236],
            ],
            0.021,
            if kit.get(2) == 0 { 0x515e5e } else { ceramic },
        );
        plate(
            m,
            &[
                [0.022, 1.338, -0.26],
                [0.022, 1.361, -0.259],
                [0.119, 1.36, -0.239],
                [0.11, 1.34, -0.243],
            ],
            0.013,
            RUBBER,
        );
        for n in 0..5 {
            let x = 0.032 + n as f32 * 0.016;
            m.bar(
                p(x, 1.342, -0.269 + x * 0.217),
                p(x + 0.007, 1.356, -0.268 + x * 0.217),
                0.005,
                EDGE,
            );
        }
        for j in 0..3 {
            let y = 1.14 + j as f32 * 0.054;
            let back = -0.191 - j as f32 * 0.017;
            plate(
                m,
                &[
                    [0.008, y, back],
                    [0.121, y + 0.014, back + 0.025],
                    [0.174, y + 0.084, back + 0.047],
                    [0.007, y + 0.065, back - 0.021],
                ],
                0.032,
                if j == 2 { paint } else { GRAPHITE },
            );
        }
        // Split gorget, straps with sewn edges and brass clip.
        plate(
            m,
            &[
                [0.014, 1.454, -0.252],
                [0.098, 1.482, -0.218],
                [0.204, 1.537, -0.147],
                [0.189, 1.571, -0.127],
                [0.103, 1.532, -0.177],
                [0.014, 1.488, -0.208],
            ],
            0.043,
            ceramic,
        );
        m.filament(
            &[
                p(0.008, 1.449, -0.254),
                p(0.101, 1.48, -0.224),
                p(0.199, 1.526, -0.161),
            ],
            0.0064,
            RUBBER,
            0.9,
        );
        m.filament(
            &[
                p(0.029, 1.473, -0.237),
                p(0.115, 1.505, -0.203),
                p(0.175, 1.536, -0.163),
            ],
            0.003,
            EDGE,
            1.1,
        );
        m.filament(
            &[
                p(0.146, 1.56, -0.069),
                p(0.206, 1.58, -0.023),
                p(0.223, 1.582, 0.119),
            ],
            0.024,
            GRAPHITE,
            1.,
        );
        textile(m, p(0.193, 1.47, -0.196), p(0.138, 1.26, -0.234), 0.026);
        let b = p(0.168, 1.38, -0.222);
        m.panel(b, v(0.064, 0.045, 0.023), 0x98836a);
        m.panel(b - z * 0.015, v(0.048, 0.032, 0.015), RUBBER);
        m.beam(
            b + p(0., -0.008, -0.023),
            b + p(0., 0.013, -0.023),
            0.035,
            0.006,
            WEAVE,
            1.,
        );
        for (x, y, z) in [
            (0.025, 1.422, -0.254),
            (0.113, 1.435, -0.226),
            (0.113, 1.373, -0.24),
            (0.159, 1.532, -0.18),
        ] {
            stud(m, p(x, y, z), 0.0054);
        }
        // Raised segmented shoulder casting. One muted body color; only
        // the shoulder edge and identification tabs carry team colors.
        plate(
            m,
            &[
                [0.205, 1.376, -0.175],
                [0.208, 1.477, -0.151],
                [0.273, 1.535, -0.073],
                [0.36, 1.511, -0.068],
                [0.415, 1.421, -0.081],
                [0.408, 1.334, -0.115],
                [0.297, 1.301, -0.184],
            ],
            0.097,
            OXIDE,
        );
        plate(
            m,
            &[
                [0.221, 1.389, -0.19],
                [0.229, 1.468, -0.161],
                [0.28, 1.524, -0.094],
                [0.351, 1.494, -0.085],
                [0.39, 1.417, -0.113],
                [0.37, 1.364, -0.154],
                [0.288, 1.331, -0.201],
            ],
            0.066,
            ceramic,
        );
        m.filament(
            &[
                p(0.22, 1.392, -0.194),
                p(0.286, 1.328, -0.207),
                p(0.395, 1.36, -0.146),
            ],
            0.012,
            paint,
            1.3,
        );
        m.filament(
            &[
                p(0.232, 1.473, -0.164),
                p(0.28, 1.529, -0.097),
                p(0.361, 1.493, -0.088),
            ],
            0.012,
            paint,
            1.,
        );
        m.plate(
            &[
                p(0.363, 1.498, -0.086),
                p(0.407, 1.398, -0.137),
                p(0.428, 1.295, -0.106),
                p(0.44, 1.303, 0.08),
                p(0.414, 1.453, 0.092),
                p(0.376, 1.504, 0.066),
            ],
            p(-0.045, 0., 0.),
            paint,
        );
        m.filament(
            &[
                p(0.391, 1.456, -0.109),
                p(0.419, 1.389, -0.127),
                p(0.433, 1.32, -0.115),
            ],
            0.008,
            WARN,
            1.2,
        );
        let patch = p(0.282, 1.405, -0.204);
        m.panel(patch, v(0.087, 0.093, 0.019), GRAPHITE);
        m.panel(patch - z * 0.011, v(0.079, 0.086, 0.009), WEAVE);
        for n in 0..3 {
            let y = 1.384 + 0.017 * n as f32;
            m.beam(
                p(0.255, y, -0.221),
                p(0.309, y + 0.012, -0.221),
                0.004,
                0.007,
                if n == 2 { light } else { PARCHMENT },
                if n == 2 { 2. } else { 0.83 },
            );
        }
        m.panel(p(0.34, 1.379, -0.18), v(0.018, 0.037, 0.017), WARN);
    }
    // The two sides differ: one unit label, one covered comms port.
    m.panel(v(0.081, 1.4, -0.253), v(0.078, 0.047, 0.014), GRAPHITE);
    for k in 0..15 {
        let x = 0.052 + k as f32 * 0.0041;
        m.bar(
            v(x, 1.393, -0.261),
            v(x, 1.409, -0.261),
            if k % 3 == 1 { 0.0031 } else { 0.0014 },
            PARCHMENT,
        );
    }
    m.glow(
        v(-0.099, 1.411, -0.248),
        v(-0.054, 1.415, -0.26),
        0.005,
        light,
    );
    m.panel(v(0., 1.454, -0.255), v(0.066, 0.041, 0.024), RUBBER);
    let at = v(0., 1.453, -0.27);
    match kit.get(8) {
        0 => m.glow(at - Vec3::X * 0.022, at + Vec3::X * 0.022, 0.005, light),
        1 => m.filament(
            &[
                at + v(-0.016, 0.008, 0.),
                at - Vec3::Y * 0.007,
                at + v(0.016, 0.008, 0.),
            ],
            0.004,
            light,
            3.,
        ),
        _ => m.arc(at, Vec3::Z, 0.013, 0.004, 0.003, [0.4, 5.91], 20, light, 3.),
    }
}

/// Ribbed, ceramic housing for the fictional display rigs. These are only
/// external render meshes. The sport simulation never reads the decoration.
pub fn instrumentation(m: &mut Model, side: usize) {
    let paint = pigment(side);
    m.hull(
        v(0., 0.233, 0.037),
        v(0.168, 0.057, 0.36),
        0.52,
        0.84,
        v(0., 0., -0.025),
        OXIDE,
    );
    for f in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| v(x * f, y, z);
        m.plate(
            &[
                p(0.076, 0.258, -0.127),
                p(0.109, 0.199, -0.103),
                p(0.118, 0.184, 0.19),
                p(0.09, 0.24, 0.241),
                p(0.057, 0.264, 0.174),
            ],
            p(-0.017, -0.015, 0.),
            paint,
        );
        m.filament(
            &[
                p(0.073, 0.26, -0.107),
                p(0.062, 0.267, 0.145),
                p(0.092, 0.243, 0.223),
            ],
            0.008,
            EDGE,
            1.,
        );
        for k in 0..5 {
            let z = k as f32 * 0.034 - 0.091;
            m.beam(
                p(0.053, 0.267, z),
                p(0.022, 0.267, z + 0.017),
                0.012,
                0.008,
                RUBBER,
                1.,
            );
        }
        m.beam(
            p(0.066, 0.267, 0.122),
            p(0.066, 0.264, 0.148),
            0.009,
            0.007,
            WARN,
            1.5,
        );
        for n in 0..8 {
            let z = -0.29 + 0.021 * n as f32;
            m.beam(
                p(0.09, 0.219, z),
                p(0.082, 0.244, z + 0.005),
                0.014,
                0.009,
                if n == 7 { WARN } else { WEAVE },
                1.,
            );
        }
        m.plate(
            &[
                p(0.118, 0.189, -0.245),
                p(0.13, 0.099, -0.215),
                p(0.149, 0.083, -0.031),
                p(0.147, 0.218, 0.03),
                p(0.129, 0.204, -0.042),
            ],
            p(-0.019, 0., 0.),
            OXIDE,
        );
    }
    m.plate(
        &[
            v(-0.046, 0.265, 0.066),
            v(0.046, 0.265, 0.066),
            v(0.059, 0.262, 0.159),
            v(0.038, 0.262, 0.199),
            v(-0.041, 0.262, 0.199),
            v(-0.06, 0.262, 0.161),
        ],
        -Vec3::Y * 0.021,
        RUBBER,
    );
    for k in 0..7 {
        let x = (k as f32 - 3.) * 0.011;
        m.beam(
            v(x, 0.268, 0.103),
            v(x, 0.268, 0.146),
            0.0064,
            0.0035,
            if k == 3 { WARN } else { GRAPHITE },
            1.,
        );
    }
    m.beam(
        v(-0.036, 0.266, 0.176),
        v(0.034, 0.266, 0.176),
        0.005,
        0.004,
        EDGE,
        1.,
    );
}

/// Runner frame: 1.98 m with a 1.06 m hip pivot. The pressure liner traces
/// the joints; the external casting stops short of flexion at the elbow/knee.
pub fn runner(side: usize, kit: Suit) -> Model {
    bind_runner(side, kit, &mut crate::stride::Cuts::default())
}

pub fn bind_runner(side: usize, kit: Suit, cuts: &mut crate::stride::Cuts) -> Model {
    let mut m = Model::default();
    let paint = pigment(side);
    let ceramic = ceramic(kit);
    let c = signal(side, kit);
    m.loft(
        Vec3::ZERO,
        &[
            [0.962, 0.079, 0.075, 0.017],
            [1.016, 0.152, 0.115, 0.016],
            [1.082, 0.172, 0.125, 0.007],
            [1.145, 0.146, 0.11, 0.009],
            [1.217, 0.123, 0.093, 0.001],
            [1.283, 0.14, 0.109, -0.005],
            [1.336, 0.164, 0.118, -0.006],
            [1.393, 0.191, 0.124, -0.009],
            [1.456, 0.22, 0.137, -0.01],
            [1.503, 0.236, 0.141, -0.017],
            [1.559, 0.252, 0.134, -0.014],
            [1.613, 0.244, 0.112, -0.004],
            [1.642, 0.204, 0.106, -0.005],
            [1.669, 0.134, 0.086, -0.007],
            [1.694, 0.085, 0.082, -0.017],
        ],
        0.875,
        0x242d33,
    );
    for j in 0..5 {
        let t = j as f32;
        let w = 0.123 + 0.009 * (t - 1.4).abs();
        m.loft(
            v(0., 1.157 + 0.046 * t, 0.),
            &[
                [0., w - 0.012, 0.102, -0.012],
                [0.012, w, 0.109, -0.014],
                [0.039, w + 0.004, 0.119, -0.016],
                [0.045, w - 0.006, 0.107, -0.014],
            ],
            0.73,
            if j == 0 { WEAVE } else { GRAPHITE },
        );
        m.plate(
            &[
                v(-w * 0.48, 1.193 + 0.046 * t, -0.143),
                v(w * 0.48, 1.193 + 0.046 * t, -0.143),
                v(w * 0.3, 1.166 + 0.046 * t, -0.144),
                v(0., 1.157 + 0.046 * t, -0.146),
                v(-w * 0.3, 1.166 + 0.046 * t, -0.144),
            ],
            Vec3::Z * 0.028,
            if kit.get(2) == 1 || j == 3 {
                paint
            } else {
                0x404a51
            },
        );
    }
    let mut vest = Model::default();
    chest(&mut vest, side, kit);
    m.add(vest, v(0., 0.166, 0.), Quat::IDENTITY, v(0.699, 1., 0.716));
    m.contour(v(0., 1.606, 0.099), v(0.307, 0.21, 0.153), GRAPHITE);
    m.contour(v(0., 1.115, -0.015), v(0.329, 0.074, 0.255), WEAVE);
    m.panel(v(0., 1.111, -0.156), v(0.089, 0.067, 0.022), 0x887a65);
    m.panel(v(0., 1.11, -0.169), v(0.065, 0.036, 0.017), RUBBER);
    m.glow(v(-0.017, 1.11, -0.178), v(0.017, 1.11, -0.178), 0.005, c);
    for f in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| v(f * x, y, z);
        for k in 0..2 {
            let t = k as f32;
            let x = 0.079 + 0.068 * t;
            let z = -0.122 + 0.045 * t;
            m.contour(p(x, 1.098, z), v(0.07, 0.107, 0.085), WEAVE);
            m.contour(p(x, 1.126, z - 0.026), v(0.067, 0.046, 0.065), 0x62695d);
            m.bar(p(x, 1.13, z - 0.061), p(x, 1.06, z - 0.049), 0.014, RUBBER);
            stud(&mut m, p(x, 1.111, z - 0.063), 0.006);
        }
        // A long continuous lat seam and three interleaved side panels
        // join the broad chest to the narrow waist. They hug the ribcage.
        m.plate(
            &[
                p(0.115, 1.258, -0.067),
                p(0.112, 1.371, -0.126),
                p(0.172, 1.491, -0.138),
                p(0.222, 1.522, -0.091),
                p(0.235, 1.474, -0.038),
                p(0.18, 1.357, -0.026),
            ],
            p(-0.036, 0., 0.044),
            OXIDE,
        );
        m.filament(
            &[
                p(0.107, 1.223, -0.089),
                p(0.131, 1.311, -0.097),
                p(0.171, 1.391, -0.113),
                p(0.208, 1.458, -0.105),
                p(0.215, 1.504, -0.106),
            ],
            0.009,
            paint,
            1.48,
        );
        for k in 0..3 {
            let t = k as f32;
            let x = 0.139 + t * 0.019;
            let y = 1.243 + t * 0.043;
            m.plate(
                &[
                    p(x - 0.043, y, -0.112),
                    p(x - 0.041, y + 0.031, -0.118),
                    p(x + 0.023, y + 0.084, -0.04),
                    p(x + 0.016, y + 0.045, -0.022),
                ],
                p(-0.022, 0., 0.031),
                if k == 0 { paint } else { GRAPHITE },
            );
        }
        m.plate(
            &[
                p(0.116, 1.275, 0.069),
                p(0.1, 1.417, 0.108),
                p(0.186, 1.612, 0.109),
                p(0.24, 1.568, 0.066),
                p(0.222, 1.457, 0.04),
            ],
            p(-0.034, 0., -0.036),
            OXIDE,
        );
        // Sweep the pressure seal onto the trapezius. The raised rim of
        // the collar sits on this backing rather than floating over the clavicle.
        m.plate(
            &[
                p(0.067, 1.613, -0.135),
                p(0.056, 1.695, -0.112),
                p(0.119, 1.712, -0.086),
                p(0.177, 1.69, -0.078),
                p(0.232, 1.633, -0.065),
                p(0.18, 1.594, -0.112),
            ],
            p(0., 0., 0.139),
            GRAPHITE,
        );
        m.filament(
            &[
                p(0.1, 1.694, -0.09),
                p(0.18, 1.67, -0.082),
                p(0.219, 1.621, -0.088),
            ],
            0.008,
            OXIDE,
            1.23,
        );
        // A different shape at each shoulder, without a second spherical shell.
        if kit.get(3) == 0 {
            m.filament(
                &[
                    p(0.207, 1.651, -0.081),
                    p(0.263, 1.702, -0.033),
                    p(0.322, 1.651, -0.067),
                ],
                0.015,
                paint,
                1.,
            );
        } else if kit.get(3) == 1 {
            for j in 0..3 {
                let y = 1.51 + j as f32 * 0.044;
                m.beam(
                    p(0.35, y, -0.082),
                    p(0.352, y + 0.035, 0.065),
                    0.027,
                    0.013,
                    ceramic,
                    1.,
                );
            }
        } else if f < 0. {
            m.hull(
                p(0.316, 1.605, -0.022),
                v(0.096, 0.186, 0.167),
                0.59,
                0.78,
                p(-0.051, 0., 0.019),
                ceramic,
            );
        }
        if kit.get(6) == 1 {
            m.hull(
                p(0.169, 1.587, 0.138),
                v(0.077, 0.383, 0.092),
                0.51,
                0.42,
                p(0.097, 0., 0.085),
                paint,
            );
        } else {
            m.beam(
                p(0.108, 1.265, 0.106),
                p(0.183, 1.692, 0.114),
                0.064,
                0.109,
                OXIDE,
                1.,
            );
            m.glow(p(0.11, 1.31, 0.173), p(0.177, 1.634, 0.177), 0.008, c);
        }
        if f < 0. || kit.get(7) == 2 {
            let l = [0.16, 0.317, 0.46][kit.get(7)];
            for n in 0..3 {
                let q = n as f32 - 1.;
                m.beam(
                    p(0.151, 1.137, 0.08 + q * 0.03),
                    p(0.219, 1.126 - l, 0.131 + q * 0.036),
                    0.041,
                    0.017,
                    if n == 1 { paint } else { OXIDE },
                    1.,
                );
            }
            m.bar(p(0.151, 1.118, 0.037), p(0.219, 1.126 - l, 0.092), 0.008, c);
        }
        let first = m.points().len();
        let fore = arm(&mut m, side, f, kit);
        cuts.arms[usize::from(f > 0.)] = [first, fore, m.points().len()];
    }
    if kit.get(6) == 2 {
        m.ring(v(0., 1.558, 0.189), v(-0.11, 0.32, 1.), 0.267, 0.016, c, 2.);
    } else {
        m.ring(v(0., 1.458, 0.175), Vec3::Z, 0.101, 0.037, OXIDE, 1.);
        m.ring(v(0., 1.458, 0.201), Vec3::Z, 0.081, 0.009, c, 3.);
    }
    if kit.get(2) == 0 {
        textile(
            &mut m,
            v(0.19, 1.591, -0.168),
            v(-0.121, 1.296, -0.156),
            0.016,
        );
    } else if kit.get(2) == 2 {
        for f in [-1., 1.] {
            m.bar(
                v(0.122 * f, 1.354, -0.136),
                v(0.18 * f, 1.606, -0.145),
                0.023,
                ceramic,
            );
        }
    }
    cuts.helmet = m.points().len();
    m.add(
        helmet(side, kit),
        v(0., 1.832, -0.043),
        Quat::from_euler(EulerRot::YXZ, 0.236, -0.091, -0.035),
        v(0.706, 0.828, 0.753),
    );
    m
}

fn arm(m: &mut Model, side: usize, f: f32, kit: Suit) -> usize {
    let paint = pigment(side);
    let c = signal(side, kit);
    let extended = f < 0.;
    let a = v(0.27 * f, 1.575, 0.);
    let elbow = if extended {
        v(-0.329, 1.28, 0.037)
    } else {
        v(0.324, 1.277, 0.036)
    };
    let wrist = if extended {
        v(-0.342, 0.986, -0.041)
    } else {
        v(0.247, 1.137, -0.227)
    };
    let mut sleeve = Model::default();
    sleeve.loft(
        Vec3::ZERO,
        &[
            [-0.073, 0.049, 0.059, 0.],
            [-0.038, 0.071, 0.081, 0.],
            [0.014, 0.089, 0.097, 0.],
            [0.052, 0.087, 0.099, -0.005],
            [0.098, 0.072, 0.081, -0.005],
            [0.135, 0.074, 0.084, -0.01],
            [0.173, 0.078, 0.094, -0.015],
            [0.204, 0.069, 0.081, -0.011],
            [0.246, 0.053, 0.059, 0.],
            [0.292, 0.049, 0.049, 0.],
            [0.326, 0.059, 0.053, 0.],
        ],
        0.84,
        0x222e39,
    );
    sleeve.loft(
        Vec3::ZERO,
        &[
            [0.073, 0.072, 0.078, 0.],
            [0.085, 0.08, 0.092, -0.007],
            [0.103, 0.079, 0.091, -0.009],
            [0.108, 0.074, 0.087, -0.01],
        ],
        0.78,
        WEAVE,
    );
    sleeve.loft(
        Vec3::ZERO,
        &[
            [0.108, 0.078, 0.09, -0.007],
            [0.113, 0.079, 0.092, -0.007],
            [0.122, 0.076, 0.089, -0.008],
        ],
        0.86,
        paint,
    );
    // Fitted biceps inserts curve into a narrower elbow, with a seam
    // along each edge rather than another cylindrical upper-arm guard.
    for sign in [-1., 1.] {
        let edge = |x: f32, y, z| v(sign * x, y, z);
        sleeve.plate(
            &[
                edge(0.004, 0.124, -0.098),
                edge(0.046, 0.118, -0.084),
                edge(0.073, 0.16, -0.06),
                edge(0.059, 0.201, -0.057),
                edge(0.018, 0.236, -0.074),
                edge(0.006, 0.176, -0.113),
            ],
            Vec3::Z * 0.018,
            0x364449,
        );
        sleeve.filament(
            &[
                edge(0.05, 0.116, -0.083),
                edge(0.073, 0.16, -0.062),
                edge(0.06, 0.204, -0.06),
                edge(0.024, 0.235, -0.073),
            ],
            0.0048,
            WEAVE,
            1.1,
        );
    }
    for n in 0..4 {
        sleeve.ring(
            v(0., 0.241 + n as f32 * 0.015, 0.),
            Vec3::Y,
            0.053,
            0.007,
            OXIDE,
            1.,
        );
    }
    let q = Quat::from_rotation_arc(Vec3::NEG_Y, (elbow - a).normalize())
        * Quat::from_rotation_z(std::f32::consts::PI);
    m.add(sleeve, a, q, Vec3::ONE);
    m.contour(elbow, v(0.111, 0.112, 0.124), RUBBER);
    m.ring(elbow + Vec3::X * f * 0.051, Vec3::X, 0.035, 0.009, EDGE, 1.);
    let fore_start = m.points().len();
    let mut fore = Model::default();
    fore.loft(
        Vec3::ZERO,
        &[
            [-0.026, 0.046, 0.054, 0.],
            [0.009, 0.058, 0.062, -0.001],
            [0.078, 0.072, 0.075, 0.],
            [0.138, 0.061, 0.072, 0.],
            [0.22, 0.045, 0.061, -0.004],
            [0.281, 0.039, 0.047, 0.],
            [0.3, 0.035, 0.043, 0.],
        ],
        0.78,
        GRAPHITE,
    );
    fore.plate(
        &[
            v(-0.06, 0.041, -0.048),
            v(-0.018, 0.026, -0.079),
            v(0.059, 0.061, -0.051),
            v(0.041, 0.213, -0.056),
            v(0.014, 0.251, -0.058),
            v(-0.045, 0.223, -0.053),
        ],
        Vec3::Z * 0.058,
        paint,
    );
    fore.filament(
        &[
            v(0.003, 0.046, -0.078),
            v(0.004, 0.11, -0.079),
            v(0.007, 0.207, -0.065),
        ],
        0.009,
        EDGE,
        1.,
    );
    fore.ring(v(0., 0.252, 0.), Vec3::Y, 0.05, 0.015, RUBBER, 1.);
    match kit.get(4) {
        0 => fore.glow(v(0.017, 0.072, -0.074), v(0.019, 0.138, -0.073), 0.007, c),
        1 => fore.ring(v(0., 0.209, 0.), Vec3::Y, 0.058, 0.009, ceramic(kit), 1.),
        _ => {
            for n in 0..3 {
                fore.panel(
                    v(0., 0.13 + n as f32 * 0.028, -0.067),
                    v(0.066, 0.019, 0.012),
                    ceramic(kit),
                );
            }
        }
    }
    let q = Quat::from_rotation_arc(Vec3::NEG_Y, (wrist - elbow).normalize())
        * Quat::from_rotation_z(std::f32::consts::PI);
    m.add(fore, elbow, q, v(1., elbow.distance(wrist) / 0.3, 1.));
    let palm = if extended {
        wrist + v(0., -0.058, -0.017)
    } else {
        v(0.23, 1.103, -0.278)
    };
    m.orb(wrist, 0.042, 8, RUBBER, 1.);
    m.beam(wrist, palm, 0.064, 0.065, RUBBER, 1.);
    // The trail hand rests half curled; the forward hand wraps over its
    // grip. Four offset knuckles, a separate thumb and three flexion creases.
    if extended {
        m.contour(palm, v(0.057, 0.1, 0.084), RUBBER);
        m.plate(
            &[
                palm + v(-0.027, 0.044, -0.029),
                palm + v(-0.027, 0.037, 0.031),
                palm + v(-0.033, -0.022, 0.036),
                palm + v(-0.034, -0.043, -0.019),
                palm + v(-0.033, -0.019, -0.039),
            ],
            Vec3::X * 0.014,
            OXIDE,
        );
        for (i, reach) in [0.033, 0.042, 0.04, 0.03].into_iter().enumerate() {
            let t = i as f32 - 1.5;
            let root = palm + v(-0.009, -0.038 + t.abs() * 0.004, t * 0.021);
            let first = root + v(0.004, -reach, -0.005);
            let second = first + v(0.016, -reach * 0.62, -0.003);
            let tip = second + v(0.017, -0.009, -0.002);
            m.orb(root, 0.013, 6, OXIDE, 1.);
            m.bar(root, first, 0.019, WEAVE);
            m.orb(first, 0.011, 6, RUBBER, 1.);
            m.bar(first, second, 0.018, OXIDE);
            m.bar(second, tip, 0.016, RUBBER);
            m.orb(tip, 0.008, 5, RUBBER, 1.);
        }
        let thumb = palm + v(0.021, -0.017, -0.054);
        m.bar(palm + v(0.011, 0.025, -0.022), thumb, 0.028, WEAVE);
        m.orb(thumb, 0.015, 6, OXIDE, 1.);
        m.bar(thumb, thumb + v(0.018, -0.028, 0.002), 0.022, RUBBER);
    } else {
        m.contour(palm + v(0., 0., 0.006), v(0.096, 0.086, 0.09), RUBBER);
        for i in 0..4 {
            let t = i as f32 - 1.5;
            let root = palm + v(t * 0.023, 0.039 - t * 0.004, -0.01);
            let first = root + v(-0.002, -0.014, -0.036 + t.abs() * 0.005);
            let second = first + v(-0.004, -0.031, 0.002);
            let tip = second + v(-0.002, -0.018, 0.019);
            m.bar(root, first, 0.022, OXIDE);
            m.orb(first, 0.013, 6, WEAVE, 1.);
            m.bar(first, second, 0.021, GRAPHITE);
            m.orb(second, 0.0115, 6, OXIDE, 1.);
            m.bar(second, tip, 0.019, RUBBER);
            m.bar(
                first - Vec3::Z * 0.011,
                second - Vec3::Z * 0.01,
                0.008,
                0x556263,
            );
        }
        let thumb = palm + v(-0.042, -0.011, -0.036);
        m.bar(palm + v(-0.035, 0.016, 0.021), thumb, 0.029, WEAVE);
        m.orb(thumb, 0.015, 7, OXIDE, 1.);
        m.bar(thumb, thumb + v(0.032, -0.012, -0.012), 0.023, GRAPHITE);
    }
    fore_start
}

pub fn stride(side: usize, f: f32, kit: Suit) -> Model {
    let mut m = Model::default();
    let paint = pigment(side);
    let c = signal(side, kit);
    let ceramic = ceramic(kit);
    // Different fore/aft offsets above and below the knee give the support
    // leg a slight bend while the trailing ankle sits behind the pelvis.
    let p = |x: f32, y: f32, z: f32| v(x + f * (-y) * 0.072, y, z + f * y * 0.137);
    let sections = |m: &mut Model, cuts: &[[f32; 4]], color: u32| {
        let mut part = Model::default();
        part.loft(Vec3::ZERO, cuts, 0.86, color);
        part.warp_stride(f);
        m.add(part, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE);
    };
    sections(
        &mut m,
        &[
            [-1.008, 0.043, 0.066, -0.023],
            [-0.956, 0.045, 0.067, 0.003],
            [-0.831, 0.052, 0.059, 0.002],
            [-0.722, 0.071, 0.085, -0.005],
            [-0.651, 0.066, 0.078, -0.022],
            [-0.566, 0.052, 0.058, -0.052],
            [-0.495, 0.066, 0.064, -0.072],
            [-0.413, 0.065, 0.08, -0.051],
            [-0.328, 0.074, 0.084, -0.044],
            [-0.237, 0.089, 0.105, -0.031],
            [-0.134, 0.097, 0.115, 0.],
            [0., 0.082, 0.099, 0.012],
            [0.047, 0.067, 0.08, 0.01],
        ],
        0x263238,
    );
    sections(
        &mut m,
        &[
            [-0.253, 0.087, 0.105, -0.031],
            [-0.241, 0.092, 0.109, -0.032],
            [-0.175, 0.101, 0.114, -0.021],
        ],
        WEAVE,
    );
    sections(
        &mut m,
        &[
            [-0.362, 0.081, 0.092, -0.041],
            [-0.336, 0.08, 0.094, -0.042],
        ],
        WEAVE,
    );
    for n in 0..4 {
        m.ring(
            p(0., -0.437 - n as f32 * 0.036, -0.059),
            Vec3::Y,
            0.067,
            0.008,
            RUBBER,
            1.,
        );
    }
    let mut plate = |outline: &[[f32; 3]], col: u32| {
        m.plate(
            &outline
                .iter()
                .map(|&[x, y, z]| p(x * f, y, z))
                .collect::<Vec<_>>(),
            Vec3::Z * 0.047,
            col,
        );
    };
    plate(
        &[
            [-0.05, -0.153, -0.137],
            [0.026, -0.089, -0.142],
            [0.082, -0.139, -0.125],
            [0.075, -0.306, -0.131],
            [0.003, -0.378, -0.145],
            [-0.048, -0.345, -0.145],
        ],
        paint,
    );
    plate(
        &[
            [-0.061, -0.446, -0.134],
            [0., -0.421, -0.153],
            [0.067, -0.451, -0.132],
            [0.056, -0.527, -0.136],
            [0., -0.565, -0.139],
            [-0.057, -0.516, -0.132],
        ],
        ceramic,
    );
    plate(
        &[
            [-0.052, -0.581, -0.118],
            [0.012, -0.557, -0.123],
            [0.057, -0.589, -0.099],
            [0.035, -0.856, -0.067],
            [-0.001, -0.914, -0.068],
            [-0.038, -0.804, -0.086],
        ],
        OXIDE,
    );
    m.filament(
        &[
            p(0.004, -0.46, -0.157),
            p(0.004, -0.502, -0.165),
            p(0.003, -0.544, -0.148),
        ],
        0.011,
        GRAPHITE,
        1.,
    );
    m.ring(
        p(0.064 * f, -0.499, -0.075),
        Vec3::X,
        0.037,
        0.009,
        EDGE,
        1.,
    );
    for k in 0..3 {
        let y = -0.222 - k as f32 * 0.026;
        m.bar(
            p(-0.034, y, -0.144),
            p(0.032, y - 0.01, -0.144),
            0.006,
            GRAPHITE,
        );
    }
    match kit.get(5) {
        0 => m.filament(
            &[
                p(0.011, -0.61, -0.119),
                p(0.01, -0.692, -0.108),
                p(0.003, -0.859, -0.074),
            ],
            0.009,
            c,
            2.4,
        ),
        1 => {
            for x in [-0.022, 0.022] {
                m.bar(p(x, -0.616, -0.115), p(x, -0.83, -0.082), 0.009, ceramic);
            }
        }
        _ => m.hull(
            p(f * 0.05, -0.849, 0.03),
            v(0.062, 0.141, 0.101),
            0.56,
            0.44,
            v(f * 0.023, 0., 0.028),
            paint,
        ),
    }
    let mut boot = Model::default();
    boot.loft(
        Vec3::ZERO,
        &[
            [0., 0.069, 0.155, -0.062],
            [0.023, 0.074, 0.164, -0.064],
            [0.047, 0.071, 0.154, -0.062],
            [0.073, 0.063, 0.133, -0.054],
            [0.106, 0.057, 0.088, -0.017],
            [0.143, 0.055, 0.069, 0.],
            [0.169, 0.05, 0.065, 0.],
        ],
        0.62,
        RUBBER,
    );
    boot.hull(
        v(0., 0.054, -0.147),
        v(0.137, 0.049, 0.144),
        0.46,
        0.75,
        v(0., 0., 0.033),
        OXIDE,
    );
    for j in 0..4 {
        boot.bar(
            v(-0.04, 0.073 + j as f32 * 0.014, -0.131 + j as f32 * 0.018),
            v(0.04, 0.073 + j as f32 * 0.014, -0.131 + j as f32 * 0.018),
            0.007,
            WEAVE,
        );
    }
    boot.beam(
        v(0.054 * f, 0.054, -0.161),
        v(0.062 * f, 0.096, 0.02),
        0.021,
        0.036,
        paint,
        1.,
    );
    boot.bar(
        v(0.065 * f, 0.074, -0.144),
        v(0.07 * f, 0.109, 0.026),
        0.006,
        EDGE,
    );
    boot.ring(v(0., 0.147, 0.), Vec3::Y, 0.058, 0.007, WEAVE, 1.);
    boot.panel(v(0., 0.063, 0.089), v(0.083, 0.041, 0.026), OXIDE);
    boot.glow(v(-0.028, 0.069, 0.104), v(0.028, 0.069, 0.104), 0.008, c);
    for n in 0..7 {
        boot.panel(
            v(0., 0.008, n as f32 * 0.042 - 0.188),
            v(0.133, 0.016, 0.024),
            GRAPHITE,
        );
    }
    m.add(
        boot,
        p(0., -1.063, 0.),
        Quat::from_rotation_y(-f * 0.189),
        Vec3::ONE,
    );
    m
}
