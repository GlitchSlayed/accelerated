//! Local close-up details. These surfaces are decorative, never simulation geometry.
use crate::{
    art::{signal, trim},
    geo::*,
};
use accelerated::{equipment::Suit, sim::Rig};
use bevy::prelude::*;
use std::f32::consts::TAU;

const WEB: u32 = 0x34403e;
const WORN: u32 = 0x807760;
const LINER: u32 = 0x151e20;
const ALLOY: u32 = 0x78898c;
pub fn armor(m: &mut Model, side: usize, kit: Suit) {
    let c = signal(side, kit);
    let edge = trim(kit);
    // Overlapping waist plates with bellows behind the exposed side tabs.
    for i in 0..4 {
        let y = 0.968 + 0.046 * i as f32;
        m.contour(
            v(0., y, -0.112),
            v(0.269 + 0.016 * i as f32, 0.061, 0.158),
            if i % 2 == 0 { WEB } else { 0x495755 },
        );
        m.bar(v(-0.048, y, -0.193), v(0.048, y, -0.193), 0.009, INK);
    }
    m.contour(v(0., 0.917, -0.179), v(0.124, 0.103, 0.073), WORN);
    m.contour(v(0., 0.914, -0.209), v(0.091, 0.06, 0.035), LINER);
    m.glow(v(-0.029, 0.914, -0.229), v(0.032, 0.914, -0.229), 0.009, c);
    // Vented chin guard. Keep the upward sight line clear on each optical family.
    for i in -3..=3 {
        let x = 0.017 * i as f32;
        m.beam(
            v(x * 0.77, 1.563, -0.335),
            v(x, 1.615, -0.336),
            0.010,
            0.008,
            BLACK,
            1.,
        );
    }
    for f in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| v(x * f, y, z);
        m.contour(p(0.142, 1.633, -0.263), v(0.071, 0.082, 0.065), LINER);
        m.ring(p(0.142, 1.632, -0.297), Vec3::Z, 0.025, 0.009, ALLOY, 1.);
        m.orb(p(0.142, 1.632, -0.302), 0.012, 6, c, 2.8);
        m.beam(
            p(0.013, 1.793, -0.325),
            p(0.139, 1.787, -0.309),
            0.015,
            0.021,
            edge,
            1.,
        );
        m.beam(
            p(0.022, 1.888, -0.184),
            p(0.059, 1.841, -0.289),
            0.027,
            0.04,
            SLATE,
            1.,
        );
        for i in 0..4 {
            let x = 0.077 + 0.022 * i as f32;
            m.bar(
                p(x, 1.873 - 0.012 * i as f32, -0.179),
                p(x, 1.811, -0.274),
                0.011,
                INK,
            );
        }
        // A crest of open collars around the neck.
        m.beam(
            p(0.165, 1.489, -0.185),
            p(0.298, 1.548, 0.026),
            0.054,
            0.063,
            WEB,
            1.,
        );
        m.beam(
            p(0.169, 1.516, -0.193),
            p(0.298, 1.574, 0.025),
            0.045,
            0.019,
            ALLOY,
            1.,
        );
        let strap = p(0.281, 1.478, -0.155);
        m.beam(strap, p(0.206, 1.274, -0.216), 0.062, 0.035, WEB, 1.);
        m.contour(p(0.248, 1.391, -0.196), v(0.086, 0.058, 0.054), WORN);
        m.contour(p(0.248, 1.392, -0.222), v(0.059, 0.031, 0.026), INK);
        for k in 0..3 {
            let y = 1.156 + 0.028 * k as f32;
            m.beam(
                p(0.061, y, -0.205),
                p(0.182, y + 0.043, -0.182),
                0.018,
                0.027,
                SLATE,
                1.,
            );
        }
        m.bar(
            p(0.033, 1.428, -0.237),
            p(0.127, 1.446, -0.223),
            0.009,
            BONE,
        );
        for j in 0..2 {
            let x = 0.124 + 0.119 * j as f32;
            let z = -0.149 + 0.052 * j as f32;
            m.contour(p(x, 0.916, z), v(0.111, 0.174, 0.131), WEB);
            m.contour(p(x, 0.957, z - 0.037), v(0.119, 0.075, 0.094), 0x4e5650);
            m.bar(p(x, 0.948, z - 0.083), p(x, 0.87, z - 0.063), 0.018, LINER);
            m.orb(p(x, 0.947, z - 0.082), 0.012, 5, WORN, 1.);
        }
        m.contour(p(0.37, 1.381, -0.193), v(0.133, 0.121, 0.051), WEB);
        for i in 0..3 {
            let h = 1.353 + 0.026 * i as f32;
            m.beam(
                p(0.328, h, -0.221),
                p(0.407, h + 0.014, -0.222),
                0.01,
                0.009,
                if i == 2 { c } else { ALLOY },
                1.,
            );
        }
        m.contour(p(0.416, 1.214, -0.009), v(0.181, 0.199, 0.217), WEB);
        m.ring(p(0.526, 1.091, -0.022), Vec3::X, 0.071, 0.022, ALLOY, 1.);
        for k in 0..4 {
            let x = 0.267 + 0.042 * k as f32;
            m.contour(p(x, 1.123, -0.481), v(0.041, 0.092, 0.071), SLATE);
            m.contour(p(x, 1.151, -0.512), v(0.037, 0.041, 0.031), ALLOY);
            m.bar(
                p(x - 0.014, 1.11, -0.515),
                p(x + 0.014, 1.11, -0.515),
                0.006,
                BLACK,
            );
        }
        m.contour(p(0.261, 1.133, -0.423), v(0.075, 0.115, 0.082), LINER);
        m.bar(p(0.214, 1.276, 0.277), p(0.198, 1.453, 0.34), 0.041, ALLOY);
    }
}

pub fn boot(m: &mut Model, side: usize, s: f32, kit: Suit) {
    let p = |x: f32, y: f32, z: f32| v(x * s, y, z);
    m.contour(p(0., -0.174, -0.02), v(0.204, 0.349, 0.248), WEB);
    m.contour(p(0., -0.195, -0.125), v(0.147, 0.191, 0.084), shell(side));
    for k in 0..3 {
        let y = -0.124 - k as f32 * 0.027;
        m.beam(
            p(0.049, y, -0.165),
            p(-0.044, y - 0.016, -0.166),
            0.012,
            0.018,
            LINER,
            1.,
        );
    }
    m.contour(p(0., -0.397, -0.192), v(0.183, 0.141, 0.092), SLATE);
    m.contour(p(0., -0.402, -0.221), v(0.128, 0.097, 0.059), trim(kit));
    m.bar(
        p(0.04, -0.403, -0.252),
        p(-0.036, -0.403, -0.252),
        0.013,
        INK,
    );
    m.contour(p(0., -0.636, -0.005), v(0.165, 0.244, 0.211), WEB);
    for i in 0..4 {
        let y = -0.597 - 0.032 * i as f32;
        m.contour(p(0., y, -0.092), v(0.142, 0.028, 0.051), SLATE);
    }
    m.contour(p(0., -0.829, -0.207), v(0.211, 0.112, 0.136), LINER);
    m.contour(p(0., -0.818, -0.187), v(0.19, 0.108, 0.143), STEEL);
    for i in 0..6 {
        m.panel(
            p(0., -0.888, -0.232 + 0.071 * i as f32),
            v(0.214, 0.045, 0.034),
            LINER,
        );
    }
}
pub fn cuff(m: &mut Model, side: usize, s: f32, kit: Suit) {
    for i in 0..5 {
        let z = 0.101 + 0.027 * i as f32;
        m.contour(
            v(0.081 * s, 0.007, z),
            v(0.033, 0.093, 0.022),
            if i == 4 { shell(side) } else { WEB },
        );
    }
    for k in 0..4 {
        m.contour(
            v(-0.004 * s, 0.068 - 0.042 * k as f32, -0.066),
            v(0.071, 0.036, 0.053),
            trim(kit),
        );
    }
    m.ring(v(-0.081 * s, 0.02, 0.216), Vec3::X, 0.046, 0.015, WORN, 1.);
}
pub fn tool(m: &mut Model, side: usize, rig: Rig) {
    for f in [-1., 1.] {
        let p = v(0.244 * f, 0.808, -0.071);
        if rig == Rig::Pulse {
            for i in 0..14 {
                let a = i as f32 * TAU / 14.;
                let d = v(0., a.sin(), a.cos());
                m.arc(
                    p,
                    Vec3::X,
                    0.254,
                    0.054,
                    0.047,
                    [a, a + 0.36],
                    7,
                    if i % 3 == 0 { shell(side) } else { ALLOY },
                    1.,
                );
                m.orb(p + d * 0.253 + Vec3::X * 0.023 * f, 0.015, 5, LINER, 1.);
            }
            m.ring(p, Vec3::X, 0.213, 0.01, accent(side), 3.);
        } else {
            for i in 0..7 {
                let a = i as f32 * 0.345 - 1.2;
                m.arc(
                    v(f * 0.036, 0.731, 0.128),
                    Vec3::X,
                    0.509,
                    0.016,
                    0.018,
                    [a, a + 0.28],
                    9,
                    SLATE,
                    1.,
                );
            }
        }
    }
}

/// Tileable value noise with steel grain, aggregate pits and broad water stains.
/// Albedo only. The generated texture is shared by every panel of the same type.
pub fn patina(concrete: bool) -> Image {
    use bevy::{
        asset::RenderAssetUsages,
        image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    const N: usize = 512;
    let sample = |a: usize, b: usize| {
        let mut h = (a as u32).wrapping_mul(731_123) ^ (b as u32).wrapping_mul(12_169_429);
        h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
        h = (h ^ (h >> 15)).wrapping_mul(0x846ca68b);
        ((h ^ (h >> 16)) & 65535) as f32 / 65535.
    };
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let noise = |unit: usize| {
                let (a, b) = (x / unit, y / unit);
                let (p, q) = (
                    (x % unit) as f32 / unit as f32,
                    (y % unit) as f32 / unit as f32,
                );
                let at = |i, j| sample(i % (N / unit), j % (N / unit));
                let l = at(a, b) * (1. - p) + at(a + 1, b) * p;
                let r = at(a, b + 1) * (1. - p) + at(a + 1, b + 1) * p;
                l * (1. - q) + r * q
            };
            let fleck = sample(x, y);
            let n = if concrete {
                218. + 33. * (fleck - 0.5)
                    + 25. * (noise(16) - 0.5)
                    + 26. * (noise(128) - 0.5)
                    + 13. * (noise(4) - 0.5)
                    - if fleck < 0.036 { 58. } else { 0. }
            } else {
                235. + 24. * (fleck - 0.5)
                    + 13. * (noise(32) - 0.5)
                    + 13. * (sample(x / 46, y) - 0.5)
                    - if fleck < 0.008 { 47. } else { 0. }
            } as u8;
            data.extend_from_slice(&[n, n, n, 255]);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        min_filter: ImageFilterMode::Linear,
        mag_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

/// Distance models retain the team, signal, shoulder silhouette and motion
/// silhouette but omit individual seams, knuckles, buckles and surface fittings.
pub fn distant_body(side: usize, kit: Suit) -> Model {
    let mut m = Model::default();
    m.hull(
        v(0., 1.18, 0.),
        v(0.35, 0.64, 0.28),
        0.45,
        1.27,
        v(0., 0., -0.03),
        shell(side),
    );
    m.hull(
        v(0., 1.685, -0.063),
        v(0.281, 0.304, 0.298),
        0.59,
        0.94,
        v(0., 0., 0.035),
        trim(kit),
    );
    m.panel(v(0., 1.702, -0.179), v(0.282, 0.115, 0.131), INK);
    m.glow(
        v(-0.102, 1.71, -0.249),
        v(0.102, 1.71, -0.249),
        0.019,
        signal(side, kit),
    );
    m.panel(v(0., 0.916, 0.), v(0.386, 0.134, 0.311), WEB);
    m.hull(
        v(0., 1.26, 0.173),
        v(0.348, 0.469, 0.219),
        0.59,
        0.86,
        Vec3::ZERO,
        SLATE,
    );
    for f in [-1., 1.] {
        let h = if f < 0. && kit.get(3) == 2 {
            0.309
        } else {
            0.23
        };
        m.hull(
            v(f * 0.291, 1.386, -0.022),
            v(0.215, h, 0.256),
            0.55,
            0.74,
            v(-0.048 * f, 0., 0.),
            trim(kit),
        );
        m.beam(
            v(0.306 * f, 1.32, 0.),
            v(0.36 * f, 1.043, 0.),
            0.129,
            0.148,
            SLATE,
            1.,
        );
        m.beam(
            v(0.36 * f, 1.043, 0.),
            v(0.269 * f, 1.109, -0.385),
            0.122,
            0.134,
            INK,
            1.,
        );
        m.glow(
            v(0.143 * f, 1.425, -0.166),
            v(0., 1.28, -0.172),
            0.023,
            signal(side, kit),
        );
        m.glow(
            v(0.147 * f, 1.324, 0.285),
            v(0., 1.175, 0.291),
            0.027,
            accent(side),
        );
    }
    m
}
pub fn distant_leg(side: usize, sign: f32, kit: Suit) -> Model {
    let mut m = Model::default();
    m.hull(
        v(0., -0.231, 0.),
        v(0.154, 0.398, 0.198),
        0.49,
        1.31,
        v(-0.047 * sign, 0., 0.081),
        shell(side),
    );
    m.hull(
        v(0., -0.591, -0.032),
        v(0.157, 0.406, 0.182),
        0.53,
        1.12,
        v(0., 0., -0.11),
        SLATE,
    );
    m.panel(v(0., -0.416, -0.129), v(0.168, 0.156, 0.189), trim(kit));
    m.hull(
        v(0., -0.834, -0.045),
        v(0.207, 0.16, 0.382),
        0.55,
        0.84,
        v(0., 0., 0.086),
        INK,
    );
    m
}

/// The league's portable light instruments, built from rings, ceramic and neon.
pub fn instrument(side: usize, rig: Rig) -> Model {
    let mut m = Model::default();
    let a = accent(side);
    if rig == Rig::Nocturne {
        let rose = 0xfc378c;
        m.contour(v(0., 0.02, 0.), v(0.077, 0.497, 0.09), LINER);
        for k in 0..12 {
            let y = k as f32 * 0.034 - 0.176;
            m.ring(
                v(0., y, 0.),
                Vec3::Y,
                0.043,
                0.012,
                if k % 3 == 0 { rose } else { SLATE },
                1.,
            );
        }
        m.ring(v(0., 0.241, 0.), Vec3::Y, 0.139, 0.038, ALLOY, 1.);
        m.ring(v(0., 0.26, 0.), Vec3::Y, 0.124, 0.012, rose, 3.);
        let point = |k: f32| {
            let u = k / 27.;
            v(0., 0.257 + u * 1.134, u * u * 0.195 - u * 0.13)
        };
        for k in 0..27 {
            let t = k as f32;
            let p = point(t);
            let q = point(t + 1.);
            let width = if k > 23 {
                0.084 * (28. - t) * 0.21
            } else {
                0.084
            };
            m.beam(p, q, 0.052, width, 0x351535, 1.3);
            m.beam(
                p - Vec3::Z * width * 0.47,
                q - Vec3::Z * width * 0.47,
                0.043,
                0.022,
                rose,
                7.,
            );
            for f in [-1., 1.] {
                if k % 4 != 0 {
                    m.glow(p + Vec3::X * 0.028 * f, q + Vec3::X * 0.028 * f, 0.008, a);
                }
            }
        }
        m.glow(point(27.), point(28.4), 0.015, rose);
        m.bar(v(0., -0.192, 0.024), v(0.048, -0.46, 0.139), 0.029, rose);
        return m;
    }
    let (span, light, count) = match rig {
        Rig::Glint => (0.492, a, 2),
        Rig::Chorus => (0.653, 0xa667ff, 3),
        _ => (0.856, GOLD, 5),
    };
    m.contour(v(0., 0.029, 0.), v(0.093, 0.303, 0.131), LINER);
    m.contour(v(0., 0.134, -0.054), v(0.212, 0.19, 0.566), WEB);
    m.contour(v(0., 0.164, 0.086), v(0.187, 0.157, 0.358), shell(side));
    for sign in [-1., 1.] {
        let p = |x: f32, y: f32, z: f32| v(sign * x, y, z);
        m.beam(
            p(0.118, 0.111, 0.184),
            p(0.087, 0.126, -span),
            0.042,
            0.084,
            ALLOY,
            1.,
        );
        m.glow(p(0.124, 0.136, 0.189), p(0.107, 0.143, -span), 0.015, light);
        m.contour(p(0.095, 0.168, 0.087), v(0.048, 0.099, 0.239), SLATE);
        for j in 0..5 {
            let z = 0.126 - 0.048 * j as f32;
            m.beam(
                p(0.121, 0.169, z),
                p(0.126, 0.216, z - 0.025),
                0.017,
                0.017,
                if j == 0 { a } else { ALLOY },
                1.2,
            );
        }
    }
    for i in 0..count {
        let z = -0.238 - (span - 0.209) * i as f32 / count as f32;
        let p = v(0., 0.146, z);
        let r = if rig == Rig::Aureole { 0.148 } else { 0.102 };
        m.arc(p, Vec3::Z, r, 0.036, 0.068, [0.23, 5.94], 35, INK, 1.);
        m.arc(
            p + Vec3::Z * 0.038,
            Vec3::Z,
            r,
            0.014,
            0.014,
            [0.29, 5.89],
            36,
            light,
            4.,
        );
        m.orb(p, 0.046, 7, light, 3.);
    }
    m.contour(v(0., 0.167, 0.264), v(0.165, 0.126, 0.043), INK);
    for j in 0..3 {
        let y = 0.18 - 0.026 * j as f32;
        m.glow(
            v(-0.049, y, 0.29),
            v(0.041 - j as f32 * 0.017, y, 0.29),
            0.009,
            light,
        );
    }
    if rig == Rig::Aureole {
        m.arc(
            v(0., 0.267, -0.05),
            Vec3::Z,
            0.081,
            0.023,
            0.119,
            [-0.28, 3.49],
            21,
            ALLOY,
            1.,
        );
        m.ring(v(0., 0.266, 0.008), Vec3::Z, 0.064, 0.009, light, 2.);
    }
    m
}
