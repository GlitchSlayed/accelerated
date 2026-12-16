//! Original modular freight craft. Every vehicle has four detachable visual
//! sections, shared per paint and frame, independent of the motion proxy.
use crate::geo::*;
use accelerated::convoy::{Drive, FLEET};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub const PARTS: usize = 5;
#[derive(Resource, Default)]
pub struct Library(pub Vec<[Handle<Mesh>; PARTS]>);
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
        Self(all)
    }
    pub fn get(&self, side: usize, frame: u8, module: usize, far: bool) -> &Handle<Mesh> {
        &self.0[(side + usize::from(far) * 2) * FLEET.len() + frame as usize][module]
    }
}
pub fn build(side: usize, index: usize, part: usize) -> Model {
    let mut m = Model::default();
    let spec = &FLEET[index];
    if spec.drive == Drive::Skate {
        return crate::skate::build(side, index, part);
    }
    let paint = [0x285563, 0x823523][side];
    let flare = accent(side);
    let trim = [
        0xefb647, 0xdfdacf, 0xbfa363, 0xf771bf, 0xb19465, 0xab7af7, 0xb0eae4, 0xe5a970, 0xff7658,
        0xafe861,
    ][index];
    let span = [0.56, 0.74, 0.79, 0.77, 0.88, 0.72, 0.61, 0.87, 0.86, 0.77][index];
    let long = [1.31, 1.26, 1.41, 1.13, 1.39, 1.21, 1.51, 1.37, 1.36, 1.18][index];
    let y = if spec.drive == Drive::Track {
        0.43
    } else {
        0.56
    };
    match part {
        0 => {
            m.loft(
                v(0., y, 0.),
                &[
                    [-0.24, 0.47 * span, 0.62 * long, 0.04],
                    [-0.18, 0.79 * span, 0.84 * long, 0.02],
                    [0.03, 0.92 * span, long, -0.04],
                    [0.15, 0.99 * span, 0.94 * long, 0.],
                    [0.19, 0.86 * span, 0.82 * long, 0.06],
                ],
                0.63,
                SLATE,
            );
            m.hull(
                v(0., y + 0.195, -0.40 * long),
                v(span * 1.36, 0.196, long * 1.05),
                0.68,
                0.61,
                v(0., 0., 0.19),
                paint,
            );
            m.beam(
                v(0., y + 0.294, -0.71 * long),
                v(0., y + 0.309, -0.134),
                0.135,
                0.04,
                trim,
                1.,
            );
            m.contour(v(0., y + 0.291, 0.146), v(span * 1.27, 0.341, 0.98), BLACK);
            for f in [-1., 1.] {
                let x = f * span;
                m.glow(
                    v(0.25 * x, y + 0.159, -0.952 * long),
                    v(0.69 * x, y + 0.127, -0.77 * long),
                    0.047,
                    flare,
                );
                m.beam(
                    v(0.66 * x, y + 0.174, 0.723 * long),
                    v(0.8 * x, y + 0.166, -0.61 * long),
                    0.08,
                    0.071,
                    STEEL,
                    1.,
                );
                if spec.crew {
                    m.bar(
                        v(0.53 * x, y + 0.15, 0.78),
                        v(0.57 * x, y + 0.61, 0.83),
                        0.071,
                        0x657472,
                    );
                    m.bar(
                        v(0.53 * x, y + 0.61, 0.83),
                        v(0.59 * x, y + 0.61, 0.338),
                        0.056,
                        SILVER,
                    );
                }
            }
            if spec.crew {
                m.contour(v(0., y + 0.22, 0.826), v(0.718, 0.203, 0.544), INK);
            }
        }
        1 | 2 => {
            let f = if part == 1 { -1. } else { 1. };
            let x = f * span;
            match spec.drive {
                Drive::Track => {
                    let axles = if index == 4 {
                        5
                    } else if index == 2 {
                        3
                    } else {
                        2
                    };
                    for k in 0..axles {
                        let z = long * (-0.62 + 1.24 * k as f32 / (axles - 1) as f32);
                        let r = if index == 4 { 0.245 } else { 0.359 };
                        let p = v(x, r + 0.029, z);
                        m.arc(
                            p,
                            Vec3::X,
                            r * 0.77,
                            r * 0.56,
                            0.251,
                            [0., TAU],
                            24,
                            BLACK,
                            1.,
                        );
                        m.arc(
                            p,
                            Vec3::X,
                            r * 0.41,
                            r * 0.34,
                            0.242,
                            [0., TAU],
                            18,
                            STEEL,
                            1.,
                        );
                        m.ring(
                            p + Vec3::X * f * 0.121,
                            Vec3::X,
                            r * 0.645,
                            0.012,
                            flare,
                            1.9,
                        );
                        for k in 0..6 {
                            let angle = TAU * k as f32 / 6.;
                            m.bar(
                                p,
                                p + v(0., angle.cos(), angle.sin()) * r * 0.57,
                                0.049,
                                SLATE,
                            );
                        }
                    }
                    if index == 4 {
                        m.contour(v(x, 0.565, 0.), v(0.431, 0.519, 2.3), paint);
                        for k in 0..8 {
                            m.panel(
                                v(x * 1.24, 0.54, k as f32 * 0.285 - 0.96),
                                v(0.064, 0.33, 0.205),
                                STEEL,
                            );
                        }
                    } else {
                        m.hull(
                            v(x, y + 0.29, -long * 0.60),
                            v(0.387, 0.141, 0.94),
                            0.57,
                            0.82,
                            v(0., 0., 0.164),
                            paint,
                        );
                    }
                }
                Drive::Skate => unreachable!("skates have their own mesh set"),
                Drive::Air => {
                    let lift = if index == 6 { 0.58 } else { 0.187 };
                    let tip = v(x * 2.21, y + lift, 0.327);
                    m.beam(v(0.48 * x, y, -0.36), tip, 0.465, 0.154, paint, 1.);
                    m.beam(v(0.42 * x, y + 0.17, 0.521), tip, 0.291, 0.12, SLATE, 1.);
                    m.glow(v(x, y + 0.116, -0.246), tip + Vec3::Y * 0.096, 0.04, flare);
                    m.arc(tip, Vec3::Y, 0.42, 0.12, 0.207, [0., TAU], 27, INK, 1.);
                    m.ring(tip + Vec3::Y * 0.104, Vec3::Y, 0.394, 0.048, trim, 2.6);
                    if index == 8 {
                        m.arc(
                            tip,
                            Vec3::Z,
                            0.50,
                            0.093,
                            0.14,
                            [-0.48, 3.63],
                            21,
                            STEEL,
                            1.,
                        );
                    }
                }
            }
        }
        3 => {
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
        }
        4 => {
            m.loft(
                v(0., y + 0.364, -0.114),
                &[
                    [0., span * 0.71, 0.574, 0.],
                    [0.151, span * 0.612, 0.451, 0.09],
                    [0.36, span * 0.41, 0.235, 0.23],
                ],
                0.81,
                0x142a3e,
            );
            m.contour(
                v(0., y + 0.711, 0.079),
                v(span * 0.973, 0.136, 0.541),
                paint,
            );
            match index {
                1 | 4 | 8 => {
                    m.arc(
                        v(0., y + 0.826, 0.314),
                        Vec3::Y,
                        0.328,
                        0.10,
                        0.121,
                        [0., TAU],
                        28,
                        SLATE,
                        1.,
                    );
                    m.contour(v(0., y + 0.936, 0.315), v(0.558, 0.309, 0.482), 0x3e4a4c);
                    m.hull(
                        v(0., y + 1.137, 0.315),
                        v(0.423, 0.123, 0.407),
                        0.479,
                        0.81,
                        Vec3::Z * 0.073,
                        paint,
                    );
                    for f in [-1., 1.] {
                        m.ring(
                            v(0.194 * f, y + 0.99, 0.315),
                            Vec3::X,
                            0.206,
                            0.031,
                            flare,
                            2.1,
                        );
                    }
                }
                _ => {
                    m.hull(
                        v(0., y + 0.746, 0.467),
                        v(0.105, 0.659, 0.491),
                        0.31,
                        0.31,
                        v(0., 0., 0.38),
                        0x657472,
                    );
                }
            }
        }
        _ => unreachable!(),
    }
    layer(&mut m, side, index, part, span, long, y);
    m.soften();
    m
}

// Close-range panels follow the four detachable groups. Unit stripes and
// conduit colors are local paint: no geometry belongs to the physics model.
fn layer(m: &mut Model, side: usize, index: usize, part: usize, span: f32, long: f32, y: f32) {
    let drive = FLEET[index].drive;
    let steel = 0x657273;
    let seam = 0x122027;
    let finish = [0x246069, 0x923d30][side];
    let light = accent(side);
    let ceramic = [
        0xa4a897, 0x68767b, 0x838a76, 0x707883, 0x99866f, 0x6f7373, 0x8c999b, 0x828771, 0x887a70,
        0x9b9b83,
    ][index];
    let ztail = long * 0.896;
    for f in [-1., 1.] {
        let x = span * f;
        match part {
            0 => {
                // Twin sloped shoulders, open center keel and nose carriage.
                let high = if index == 4 { 0.37 } else { 0.302 };
                m.hull(
                    v(x * 0.72, y + 0.12, -long * 0.23),
                    v(span * 0.57, 0.26, long * 1.41),
                    0.57,
                    0.81,
                    v(-x * 0.116, 0., 0.083),
                    seam,
                );
                m.hull(
                    v(x * 0.696, y + 0.195, -long * 0.313),
                    v(span * 0.53, high, long * 1.21),
                    0.48,
                    0.79,
                    v(-x * 0.078, 0., 0.171),
                    ceramic,
                );
                m.hull(
                    v(x * 0.471, y + 0.328, -long * 0.38),
                    v(span * 0.213, 0.09, long * 0.74),
                    0.61,
                    0.87,
                    Vec3::Z * 0.091,
                    finish,
                );
                m.bar(
                    v(x * 0.44, y + 0.379, -long * 0.59),
                    v(x * 0.44, y + 0.38, -long * 0.26),
                    0.017,
                    light,
                );
                for k in 0..7 {
                    let z = 0.11 + k as f32 * 0.093;
                    m.beam(
                        v(x * 0.53, y + 0.214, z),
                        v(x * 0.888, y + 0.244, z - 0.052),
                        0.055,
                        0.031,
                        steel,
                        1.,
                    );
                }
                let a = v(x * 0.72, y + 0.14, -long * 0.94);
                m.hull(a, v(0.269, 0.15, 0.19), 0.31, 0.91, Vec3::ZERO, seam);
                m.glow(
                    a + v(-0.084, 0., -0.10),
                    a + v(0.084, 0., -0.10),
                    0.032,
                    0xd8f2fa,
                );
                m.beam(
                    v(x * 0.77, y - 0.066, -long * 0.85),
                    v(x * 1.037, y - 0.081, long * 0.61),
                    0.079,
                    0.131,
                    0x465157,
                    1.,
                );
                for t in 0..4 {
                    let z = long * (0.26 + t as f32 * 0.109);
                    m.bar(
                        v(0.096 * f, y + 0.265, z),
                        v(0.37 * f, y + 0.225, z + 0.037),
                        0.044,
                        seam,
                    );
                }
            }
            1 | 2 if (part == 1) == (f < 0.) => match drive {
                Drive::Track => {
                    let n = match index {
                        2 => 3,
                        4 => 5,
                        _ => 2,
                    };
                    let r = if index == 4 { 0.245 } else { 0.359 };
                    for k in 0..n {
                        let z = long * (-0.62 + 1.24 * k as f32 / (n - 1) as f32);
                        let at = v(x, r + 0.029, z);
                        for j in 0..25 {
                            let theta = TAU * j as f32 / 25.;
                            let p = at + v(0., theta.cos(), theta.sin()) * r * 1.044;
                            let d = v(0., -theta.sin(), theta.cos()) * 0.021;
                            m.beam(
                                p - Vec3::X * 0.126 - d,
                                p + Vec3::X * 0.126 + d,
                                r * 0.174,
                                0.041,
                                if j % 2 == 0 { 0x242d33 } else { 0x30383e },
                                1.,
                            );
                        }
                        let cap = at + Vec3::X * 0.149 * f;
                        m.arc(
                            cap,
                            Vec3::X,
                            r * 0.34,
                            r * 0.367,
                            0.046,
                            [0., TAU],
                            24,
                            steel,
                            1.,
                        );
                        m.arc(
                            cap,
                            Vec3::X,
                            r * 0.198,
                            r * 0.209,
                            0.058,
                            [0., TAU],
                            12,
                            finish,
                            1.,
                        );
                        if k == 0 || k == n - 1 {
                            let deflector = at + Vec3::Y * r * 1.197;
                            m.hull(
                                deflector,
                                v(0.439, 0.144, 0.73),
                                0.42,
                                0.82,
                                Vec3::Z * 0.144,
                                ceramic,
                            );
                            m.beam(
                                deflector + v(0.171 * f, 0.014, 0.208),
                                deflector + v(0.171 * f, -0.016, -0.199),
                                0.042,
                                0.053,
                                seam,
                                1.,
                            );
                            m.bar(
                                deflector + v(-0.11, 0.024, 0.387),
                                deflector + v(0.11, 0.024, 0.387),
                                0.039,
                                light,
                            );
                        }
                    }
                }
                Drive::Skate => unreachable!("skates have their own mesh set"),
                Drive::Air => {
                    let lift = if index == 6 { 0.58 } else { 0.187 };
                    let tip = v(x * 2.21, y + lift, 0.327);
                    // Interrupted nacelle lip and precise radial stator cuts.
                    m.arc(
                        tip,
                        Vec3::Y,
                        0.43,
                        0.168,
                        0.242,
                        [0., TAU],
                        48,
                        0x323c44,
                        1.,
                    );
                    m.arc(
                        tip + Vec3::Y * 0.128,
                        Vec3::Y,
                        0.443,
                        0.123,
                        0.036,
                        [0., TAU],
                        48,
                        steel,
                        1.,
                    );
                    m.arc(
                        tip + Vec3::Y * 0.118,
                        Vec3::Y,
                        0.348,
                        0.037,
                        0.041,
                        [0., TAU],
                        44,
                        light,
                        2.8,
                    );
                    for k in 0..15 {
                        let a = TAU * k as f32 / 15.;
                        let rad = |offset: f32| v((a + offset).cos(), 0., (a + offset).sin());
                        m.beam(
                            tip + rad(0.) * 0.121,
                            tip + rad(0.24) * 0.36 + Vec3::Y * 0.032,
                            0.063,
                            0.014,
                            seam,
                            1.,
                        );
                        if k % 3 == 0 {
                            m.arc(
                                tip + Vec3::Y * 0.152,
                                Vec3::Y,
                                0.425,
                                0.131,
                                0.038,
                                [a, a + 0.86],
                                8,
                                ceramic,
                                1.,
                            );
                        }
                    }
                    m.arc(tip, Vec3::Y, 0.117, 0.092, 0.166, [0., TAU], 18, steel, 1.);
                    m.plate(
                        &[
                            v(x * 0.44, y + 0.193, -long * 0.82),
                            tip + v(-0.17 * f, -0.1, -0.219),
                            tip + v(-0.304 * f, 0., 0.212),
                            v(x * 0.44, y + 0.322, 0.487),
                        ],
                        Vec3::NEG_Y * 0.117,
                        ceramic,
                    );
                    m.beam(
                        v(x * 0.646, y + 0.175, -0.8),
                        tip + v(-0.178 * f, 0.023, -0.41),
                        0.099,
                        0.053,
                        finish,
                        1.,
                    );
                    let quarter = v(x * 0.83, y + 0.159, long * 0.57);
                    let rake = if index == 7 { 0.44 } else { 0.66 };
                    m.plate(
                        &[
                            quarter - Vec3::Z * 0.52,
                            quarter + v(f * 0.27, rake, 0.19),
                            quarter + v(f * 0.281, rake, 0.44),
                            quarter + Vec3::Z * 0.342,
                        ],
                        Vec3::X * f * 0.076,
                        ceramic,
                    );
                    m.beam(
                        quarter + v(f * 0.18, rake * 0.55, 0.218),
                        quarter + v(f * 0.309, rake, 0.328),
                        0.158,
                        0.061,
                        finish,
                        1.,
                    );
                    m.glow(
                        quarter + v(f * 0.29, rake, 0.219),
                        quarter + v(f * 0.29, rake, 0.362),
                        0.034,
                        light,
                    );
                }
            },
            3 => {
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
            4 => {
                let edge = v(x * 0.572, y + 0.42, 0.);
                m.beam(
                    edge + v(0., -0.144, -0.565),
                    edge + v(-0.161 * x, 0.272, -0.168),
                    0.058,
                    0.075,
                    steel,
                    1.,
                );
                m.beam(
                    edge + v(0., -0.076, 0.372),
                    edge + v(-0.098 * x, 0.245, 0.219),
                    0.098,
                    0.121,
                    ceramic,
                    1.,
                );
                m.hull(
                    edge + v(-x * 0.118, 0.092, 0.219),
                    v(0.177, 0.402, 0.392),
                    0.47,
                    0.77,
                    v(-0.122 * x, 0., 0.102),
                    finish,
                );
                m.bar(
                    edge + v(-x * 0.138, 0.224, 0.408),
                    edge + v(0., -0.021, 0.341),
                    0.022,
                    light,
                );
                for i in 0..5 {
                    let z = 0.018 + 0.054 * i as f32;
                    m.bar(
                        edge + v(0.028 * f, -0.034, z),
                        edge + v(0.026 * f, 0.066, z + 0.04),
                        0.032,
                        steel,
                    );
                }
                let deck = v(x * 0.343, y + 0.771, 0.182);
                m.hull(
                    deck,
                    v(0.153, 0.084, 0.396),
                    0.35,
                    0.9,
                    Vec3::Z * 0.035,
                    ceramic,
                );
                m.beam(
                    deck + v(0., 0.041, 0.212),
                    deck + v(0., 0.062, 0.016),
                    0.041,
                    0.028,
                    seam,
                    1.,
                );
            }
            _ => {}
        }
    }
}

// Keep a coherent silhouette and damaged groups beyond the close detail range.
pub fn distant(side: usize, index: usize, part: usize) -> Model {
    let mut m = Model::default();
    let drive = FLEET[index].drive;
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
            if drive == Drive::Air {
                m.beam(
                    v(0.269 * f, 0.596, 0.),
                    v(1.483 * f, 0.898, 0.338),
                    0.613,
                    0.227,
                    STEEL,
                    1.,
                );
                m.arc(
                    v(1.483 * f, 0.898, 0.338),
                    Vec3::Y,
                    0.389,
                    0.174,
                    0.184,
                    [0., TAU],
                    8,
                    c,
                    1.,
                );
            } else {
                m.hull(
                    v(0.727 * f, 0.417, 0.),
                    v(0.41, 0.568, 2.139),
                    0.33,
                    0.96,
                    Vec3::ZERO,
                    0x2c333a,
                );
            }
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
