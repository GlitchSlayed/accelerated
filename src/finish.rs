//! Local close-up details. These surfaces are decorative, never simulation geometry.
use crate::{
    art::{signal, trim},
    geo::*,
};
use accelerated::{equipment::Suit, sim::Rig};
use bevy::prelude::*;
use std::f32::consts::TAU;

const WEB: u32 = 0x34403e;
const LINER: u32 = 0x151e20;
const ALLOY: u32 = 0x78898c;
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

/// Tileable value noise with machining grain, oxidized pits and handling marks.
/// Albedo only. The generated texture is shared by every panel of the same type.
pub fn brushed() -> Image {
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
            let n = {
                let abrasion = sample(x / 94, y);
                let worn = if abrasion > 0.968 && noise(16) > 0.5 {
                    38.
                } else {
                    0.
                };
                213. + worn
                    + 33. * (fleck - 0.5)
                    + 33. * (noise(32) - 0.5)
                    + 12. * (noise(4) - 0.5)
                    + 24. * (sample(x / 64, y) - 0.5)
                    - if fleck < 0.02 { 78. } else { 0. }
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
        v(0., 1.324, -0.01),
        v(0.294, 0.606, 0.208),
        0.43,
        1.57,
        v(0., 0., -0.022),
        shell(side),
    );
    m.hull(
        v(0., 1.834, -0.048),
        v(0.206, 0.234, 0.218),
        0.72,
        1.04,
        v(0., 0., 0.029),
        trim(kit),
    );
    m.panel(v(0., 1.841, -0.151), v(0.187, 0.078, 0.048), INK);
    m.glow(
        v(-0.078, 1.851, -0.178),
        v(0.078, 1.851, -0.178),
        0.023,
        signal(side, kit),
    );
    m.panel(v(0., 1.104, 0.), v(0.337, 0.099, 0.263), WEB);
    m.hull(
        v(0., 1.488, 0.107),
        v(0.286, 0.356, 0.163),
        0.48,
        0.94,
        Vec3::ZERO,
        SLATE,
    );
    for f in [-1., 1.] {
        m.hull(
            v(0.282 * f, 1.55, 0.),
            v(
                0.155,
                if f < 0. && kit.get(3) == 2 {
                    0.247
                } else {
                    0.187
                },
                0.201,
            ),
            0.55,
            0.69,
            v(-0.026 * f, 0., 0.),
            trim(kit),
        );
        let elbow = v(0.327 * f, 1.28, 0.037);
        m.beam(v(0.27 * f, 1.58, 0.), elbow, 0.126, 0.14, SLATE, 1.);
        m.beam(
            elbow,
            if f < 0. {
                v(-0.342, 0.892, -0.064)
            } else {
                v(0.231, 1.103, -0.278)
            },
            0.096,
            0.103,
            INK,
            1.,
        );
        m.glow(
            v(0.156 * f, 1.591, -0.147),
            v(0., 1.521, -0.167),
            0.017,
            signal(side, kit),
        );
        m.glow(
            v(0.124 * f, 1.546, 0.215),
            v(0., 1.467, 0.212),
            0.022,
            accent(side),
        );
    }
    m
}
pub fn distant_leg(side: usize, sign: f32, kit: Suit) -> Model {
    let mut m = Model::default();
    m.hull(
        v(0., -0.241, -0.029),
        v(0.133, 0.487, 0.157),
        0.46,
        1.27,
        v(0., 0., 0.067),
        shell(side),
    );
    m.hull(
        v(0., -0.729, -0.012),
        v(0.104, 0.498, 0.132),
        0.53,
        1.21,
        v(0., 0., -0.066),
        SLATE,
    );
    m.panel(v(0., -0.483, -0.106), v(0.119, 0.118, 0.088), trim(kit));
    m.hull(
        v(0., -0.992, -0.058),
        v(0.144, 0.141, 0.296),
        0.54,
        0.74,
        v(0., 0., 0.083),
        INK,
    );
    m.warp_stride(sign);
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
    crate::foundry::instrumentation(&mut m, side, light);
    m
}

/// Formwork relief for the Floodwall district, with one packed occlusion,
/// roughness and metalness texture. Boards, aggregate, tie sockets, runoff
/// and mineral stains all come from one height field so their highlights
/// stay registered as the camera crosses the court.
pub fn formwork() -> [Image; 3] {
    use bevy::{
        asset::RenderAssetUsages,
        image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    const N: usize = 512;
    fn rough(x: usize, y: usize) -> f32 {
        let mut p = (x as u32).wrapping_mul(0x7f4a7c15) ^ (y as u32).wrapping_mul(0xc1b52453);
        p = (p ^ (p >> 16)).wrapping_mul(0x21f0aaad);
        p = (p ^ (p >> 15)).wrapping_mul(0x735a2d97);
        ((p ^ (p >> 15)) & 65535) as f32 / 65535.
    }
    let mut height = vec![0.; N * N];
    let mut pigment = Vec::with_capacity(N * N * 4);
    let mut orm = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let noise = |w: usize, h: usize| {
                let sample =
                    |i: usize, j: usize| rough((i + x / w) % (N / w), (j + y / h) % (N / h));
                let f = |t: f32| t * t * (3. - 2. * t);
                let u = f((x % w) as f32 / w as f32);
                let v = f((y % h) as f32 / h as f32);
                (sample(0, 0) * (1. - u) + sample(1, 0) * u) * (1. - v)
                    + (sample(0, 1) * (1. - u) + sample(1, 1) * u) * v
                    - 0.5
            };
            let board = rough(x / 256, y / 32) - 0.5;
            let grit = rough(x, y);
            let fleck = noise(2, 2);
            let streak = noise(4, 128) * 0.37 + noise(16, 256) * 0.63;
            let mineral = noise(128, 128) * 0.6 + noise(32, 32) * 0.4;
            let wet = (streak * 3.2 + mineral * 2.4 - 0.26).clamp(0., 1.);
            let grain = noise(32, 2) * 0.62 + noise(64, 4) * 0.38;
            let knot = ((x % 128) as f32 - 64.).hypot((y % 128) as f32 - 48.);
            let hole = (4. - knot).clamp(0., 1.);
            let halo = (7.2 - knot).clamp(0., 1.) - hole;
            let line = if (y % 32 == 0 || x % 256 == 0) && grit > 0.09 {
                1.
            } else {
                0.
            };
            let pit = if grit < 0.038 { 1. } else { 0. };
            let tint = 211.
                + board * 18.
                + mineral * 83.
                + grain * 23.
                + streak * 29.
                + fleck * 31.
                + (grit - 0.5) * 24.
                - line * 31.
                - pit * 63.
                - hole * 103.
                - halo * 14.
                - wet * 45.;
            pigment.extend_from_slice(&[
                (tint + 6. * wet) as u8,
                tint as u8,
                (tint - 8. * wet) as u8,
                255,
            ]);
            height[y * N + x] = board * 0.1 + fleck * 0.21 + grit * 0.096 + grain * 0.053
                - line * 0.18
                - hole * 1.3
                - pit * 0.31;
            orm.extend_from_slice(&[
                (252. - line * 32. - hole * 75. - pit * 44.) as u8,
                (226. + 20. * fleck - 153. * wet) as u8,
                0,
                255,
            ]);
        }
    }
    let mut normal = Vec::with_capacity(N * N * 4);
    let h = |x: usize, y: usize| height[(y % N) * N + x % N];
    for y in 0..N {
        for x in 0..N {
            let n = v(
                h(x + N - 1, y) - h(x + 1, y),
                h(x, y + N - 1) - h(x, y + 1),
                1.12,
            )
            .normalize()
                * 127.
                + Vec3::splat(127.5);
            normal.extend_from_slice(&[n.x as u8, n.y as u8, n.z as u8, 255]);
        }
    }
    fn mapped(mut data: Vec<u8>, format: TextureFormat) -> Image {
        let mut d = N;
        let mut start = 0;
        let mut mips = 1;
        while d > 1 {
            let next = data.len();
            for y in 0..d / 2 {
                for x in 0..d / 2 {
                    let offset = start + 4 * (2 * y * d + x * 2);
                    for channel in 0..4 {
                        let i = offset + channel;
                        let sum = data[i] as u16
                            + data[i + 4] as u16
                            + data[i + 4 * d] as u16
                            + data[i + 4 * d + 4] as u16;
                        data.push(((sum + 2) / 4) as u8);
                    }
                }
            }
            d /= 2;
            start = next;
            mips += 1;
        }
        let mut img = Image::new_uninit(
            Extent3d {
                width: N as u32,
                height: N as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            format,
            RenderAssetUsages::RENDER_WORLD,
        );
        img.texture_descriptor.mip_level_count = mips;
        img.data = Some(data);
        img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            min_filter: ImageFilterMode::Linear,
            mag_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 4,
            ..default()
        });
        img
    }
    [
        mapped(pigment, TextureFormat::Rgba8UnormSrgb),
        mapped(normal, TextureFormat::Rgba8Unorm),
        mapped(orm, TextureFormat::Rgba8Unorm),
    ]
}

#[cfg(test)]
mod surface_tests {
    #[test]
    fn all_cast_channels_supply_the_entire_mip_pyramid() {
        let maps = super::formwork();
        let bytes = (0..10)
            .map(|mip| 4 * (512usize >> mip).pow(2))
            .sum::<usize>();
        for map in maps {
            assert_eq!(map.texture_descriptor.mip_level_count, 10);
            assert_eq!(map.data.unwrap().len(), bytes);
        }
    }
}
