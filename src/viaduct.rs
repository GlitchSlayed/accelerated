//! Lighting and scenery for the transfer station. The backdrop has no collision.
//! All playable geometry remains attached to the original breakable parts.
use crate::geo::*;
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use std::f32::consts::{PI, TAU};

fn grain(i: i32, j: i32) -> f32 {
    let t = (i as u32).wrapping_mul(1_664_525) ^ (j as u32).wrapping_mul(51_390_423);
    let t = (t ^ (t >> 15)).wrapping_mul(0x3c6ef35f);
    ((t ^ (t >> 14)) & 65535) as f32 / 65535.
}
fn waves(x: f32, y: f32) -> f32 {
    let u = x.floor();
    let v = y.floor();
    let ease = |a: f32| a * a * (3. - 2. * a);
    let at = |i, j| grain(u as i32 + i, v as i32 + j);
    let p = ease(x - u);
    let q = ease(y - v);
    (at(0, 0) * (1. - p) + at(1, 0) * p) * (1. - q) + (at(0, 1) * (1. - p) + at(1, 1) * p) * q
}
fn light(dir: Vec3) -> Vec3 {
    if dir.y < 0. {
        return v(0.31, 0.405, 0.48).lerp(v(0.024, 0.061, 0.118), (-dir.y * 1.4).min(1.));
    }
    let elev = dir.y;
    let haze = (-elev * 3.1).exp();
    let sky = v(0.016, 0.042, 0.115).lerp(v(0.284, 0.417, 0.516), haze);
    let sun = v(-0.315, 0.332, -1.).normalize();
    let flare = dir.dot(sun).max(0.);
    let mut tint = sky + v(0.89, 0.405, 0.152) * (flare.powi(6) * 0.5 + flare.powi(87) * 0.35);
    let d = dir.x / (0.21 + elev);
    let u = dir.z / (0.21 + elev);
    let mut fog = 0.;
    for (frequency, amplitude) in [(2.8, 0.49), (6.5, 0.27), (14., 0.158), (26., 0.079)] {
        fog += waves(d * frequency + 2., u * frequency * 0.46) * amplitude;
    }
    // Broken steam banks above the causeway. Several frequencies eat into
    // the edge of the high layer rather than drawing a single opaque cloud.
    let fringe = waves(d * 43.2, u * 22.1) * 0.115 + waves(d * 81., u * 37.) * 0.048;
    let density = ((fog + fringe - 0.498) * 4.25).clamp(0., 1.);
    let strength = density * (0.4 + 0.56 * haze.sqrt());
    tint = tint.lerp(
        v(0.13, 0.18, 0.253) + v(0.72, 0.37, 0.29) * flare.powi(15),
        strength,
    );
    let edge = (1. - (density - 0.55).abs() * 1.85).max(0.);
    tint += v(0.93, 0.48, 0.21) * edge * flare.powi(24) * 0.24;
    let moon = v(-0.524, 0.497, -1.).normalize();
    let delta = dir - moon;
    let rim = delta.length() / 0.194;
    if rim < 1. {
        let normal = delta / 0.194 - moon * (1. - rim * rim).sqrt();
        let axial = normal.dot(v(0.2, 0.95, 0.161));
        let bands = (axial * 46. + waves(normal.x * 4., axial * 11.) * 4.).sin();
        let dust = waves(normal.x * 14., axial * 90.) * 0.17 + bands * 0.042;
        let warm = (normal.dot(v(0.8, -0.31, 0.07)) + 0.14).max(0.);
        let high = v(1.22, 0.69, 0.296) * (0.92 + dust);
        let planet = v(0.017, 0.024, 0.04) + high * warm + v(1.0, 0.48, 0.24) * rim.powi(29) * 0.66;
        tint = tint.lerp(planet, (1. - haze * 0.78).clamp(0., 1.));
    }
    let line = dir.dot(v(0.15, 0.89, 0.34).normalize()).abs();
    if line < 0.007 && dir.z < 0. && dir.x < 0.19 && dir.x > -0.84 {
        tint += v(0.39, 0.18, 0.09) * (1. - line / 0.007);
    }
    tint + v(1.4, 0.69, 0.32) * (flare.powi(540) * 0.86 + flare.powi(3000) * 4.6)
}
/// Direction-based colors avoid texture seams as the player spins. The dome
/// follows the camera, unlike the distant structural ring.
pub fn atmosphere() -> Mesh {
    const WIDTH: u32 = 736;
    const HEIGHT: u32 = 292;
    let mut xyz = Vec::new();
    let mut colors = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for j in 0..=HEIGHT {
        let y = (j as f32 / HEIGHT as f32 - 0.5) * PI;
        for i in 0..=WIDTH {
            let x = i as f32 / WIDTH as f32 * TAU;
            let d = v(x.sin() * y.cos(), y.sin(), -x.cos() * y.cos());
            xyz.push((d * 245.).to_array());
            colors.push(light(d).extend(1.).to_array());
            normals.push((-d).to_array());
            if i < WIDTH && j < HEIGHT {
                let a = j * (WIDTH + 1) + i;
                let c = a + WIDTH + 1;
                indices.extend_from_slice(&[a, a + 1, c, c, a + 1, c + 1]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, xyz)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

pub fn skyline(m: &mut Model) {
    for k in 0..30 {
        let a = TAU * k as f32 / 30.;
        let radial = v(a.sin(), 0., a.cos());
        let tangent = v(a.cos(), 0., -a.sin());
        let reach = 37. + grain(k, 3) * 27.;
        let height = if k % 6 == 1 {
            32.
        } else {
            8. + grain(k, 2) * 15.
        };
        let p = radial * reach;
        let at = |x: f32, y: f32, z: f32| p + tangent * x + Vec3::Y * (y + height) + radial * z;
        let paint = if k % 3 == 0 { 0x334454 } else { 0x263545 };
        m.beam(at(0., -41., 0.), at(1., 0., 0.), 5.3, 6.1, paint, 0.97);
        m.beam(
            at(-4., -29., 0.),
            at(-2., 0.7, 0.),
            2.62,
            5.25,
            0x44566b,
            1.,
        );
        m.beam(
            at(0., -3.4, -3.35),
            at(0., -11., -3.53),
            0.69,
            0.35,
            0x121f2b,
            1.,
        );
        for j in 1..=9 {
            let h = -1.45 * j as f32;
            for q in 0..4 {
                let x = q as f32 * 0.83 - 2.1;
                if grain(j, k * 4 + q) > 0.4 {
                    m.bar(
                        at(x, h, -3.46),
                        at(x + 0.38, h, -3.46),
                        0.081,
                        if q == 3 { 0xffb95b } else { 0x88ceda },
                    );
                }
            }
        }
        if k % 3 == 0 {
            m.bar(at(-2., 0., 0.), at(-2., 6., 0.), 0.121, SLATE);
            m.glow(at(-2., 5.88, 0.), at(-2., 6.15, 0.), 0.158, EMBER);
            m.beam(at(-2., 1.43, 0.), at(5.7, 1.43, 0.), 0.21, 0.35, SLATE, 1.);
            m.bar(at(-2., 3.5, 0.), at(5.7, 1.43, 0.), 0.047, 0x253542);
        }
    }
    let n = v(-0.18, 1., 0.097).normalize();
    for (y, r, w, d, c) in [
        (14.2, 66., 1.1, 2.15, 0x203346),
        (15.7, 66., 0.8, 0.14, 0x152132),
        (16.5, 66., 0.83, 0.077, 0xfaa445),
    ] {
        m.arc(Vec3::Y * y, n, r, w, d, [0., TAU], 180, c, 1.);
    }
    for i in 0..90 {
        let angle = TAU * i as f32 / 90.;
        m.arc(
            Vec3::Y * 14.59,
            n,
            66.,
            1.32,
            2.97,
            [angle, angle + 0.012],
            2,
            0x2d4252,
            1.,
        );
    }
}

pub fn grating(m: &mut Model, h: f32) {
    for sign in [-1., 1.] {
        let x = 2.789 * sign;
        m.panel(v(x, h, 0.), v(0.144, 0.009, 3.38), 0x171c23);
        for k in 0..29 {
            let z = k as f32 * 0.114 - 1.58;
            m.beam(
                v(x - 0.067, h + 0.007, z),
                v(x + 0.067, h + 0.007, z),
                0.049,
                0.009,
                0x56606a,
                1.,
            );
        }
        for z in [-2.46, 2.46] {
            m.panel(
                v(2.588 * sign, h + 0.005, z),
                v(0.28, 0.008, 0.053),
                0x4b5659,
            );
            m.panel(
                v(2.588 * sign, h + 0.01, z),
                v(0.111, 0.006, 0.046),
                0x171e24,
            );
        }
    }
}
pub fn station(wall: &mut Model, w: f32, h: f32, d: f32, side: usize, level: f32) {
    let panel = if level > 6. { 0x56666a } else { 0x757771 };
    for x in [-1., 1.] {
        let at = |a: f32, b: f32, z: f32| v(x * a * w, b * h, z + d);
        wall.panel(at(0.413, 0., 0.06), v(w * 0.813, h * 1.60, 0.073), panel);
        for y in [-0.69, -0.32, 0.32, 0.69] {
            for k in [0.087, 0.71] {
                wall.panel(at(k, y, 0.094), v(0.045, 0.049, 0.009), 0x31363e);
            }
        }
        wall.hull(
            at(0.91, 0., 0.029),
            v(0.28, h * 1.92, 0.277),
            0.41,
            0.66,
            v(x * 0.17, 0., 0.),
            0x252b36,
        );
        wall.hull(
            at(0.89, 0.11, 0.132),
            v(0.146, h * 1.09, 0.15),
            0.52,
            0.74,
            v(x * 0.05, 0., 0.),
            0x5e6868,
        );
        wall.beam(
            at(0.82, -0.69, 0.127),
            at(0.82, 0.57, 0.127),
            0.023,
            0.056,
            0x1e262c,
            1.,
        );
        wall.beam(
            at(0.82, 0.57, 0.128),
            at(0.82, 0.72, 0.128),
            0.033,
            0.066,
            accent(side),
            2.65,
        );
        wall.panel(
            at(0.41, -0.636, 0.102),
            v(w * 0.81, 0.094, 0.019),
            pigment(side),
        );
        wall.panel(at(0.64, -0.47, 0.105), v(0.43, 0.119, 0.038), 0x394049);
        for k in 0..6 {
            let px = 0.59 + 0.022 * k as f32;
            wall.bar(
                at(px, -0.48, 0.131),
                at(px + 0.009, -0.45, 0.131),
                0.028,
                GOLD,
            );
        }
    }
    if level > 5. {
        wall.panel(
            v(0., -h * 0.81, d + 0.137),
            v(w * 1.73, 0.244, 0.32),
            0x131e2b,
        );
        for k in -6..=6 {
            let x = k as f32 * 0.359;
            wall.panel(v(x, -h * 0.79, d + 0.29), v(0.101, 0.248, 0.076), 0x485157);
        }
    }
}
fn pigment(side: usize) -> u32 {
    [0x21717b, 0x924334][side]
}

/// Seven broad stencil strokes for cast panel numbers; no external font.
fn digit(m: &mut Model, p: Vec3, n: usize, w: f32, ink: u32) {
    let glyph = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f][n % 10];
    let seg = [
        (-0.38, 1., 0.38, 1.),
        (0.5, 0.88, 0.5, 0.088),
        (0.5, -0.088, 0.5, -0.88),
        (-0.38, -1., 0.38, -1.),
        (-0.5, -0.088, -0.5, -0.88),
        (-0.5, 0.088, -0.5, 0.88),
        (-0.38, 0., 0.38, 0.),
    ];
    for (i, (x, y, s, t)) in seg.into_iter().enumerate() {
        if glyph & (1 << i) != 0 {
            let a = p + v(x * w, y * w, 0.);
            let b = p + v(s * w, t * w, 0.);
            m.beam(a, b, w * 0.18, w * 0.18, ink, 1.);
        }
    }
}

pub fn support(m: &mut Model, t: accelerated::arena::Tile) {
    use accelerated::arena::Kind;
    let h = t.half;
    let side = usize::from(t.at.z < 0.);
    let c = accent(side);
    let dye = pigment(side);
    let n = if t.at.x < 0. { 1 } else { 2 };
    let plate = 0x454e53;
    let cast = 0x8c918a;
    for f in [-1., 1.] {
        let at = |x: f32, y: f32, z: f32| v(f * x * h.x, y * h.y, f * (z + h.z));
        let mut local = Model::default();
        match t.kind {
            Kind::Pillar => {
                let fwd = h.z + 0.108;
                local.panel(
                    v(0., 0., h.z + 0.031),
                    v(h.x * 1.77, h.y * 1.82, 0.132),
                    cast,
                );
                for r in [-1., 1.] {
                    local.beam(
                        v(0.57 * r, -2.72, fwd),
                        v(0.57 * r, 2.71, fwd),
                        0.071,
                        0.054,
                        plate,
                        1.,
                    );
                    local.hull(
                        v(0.68 * r, -1.73, 0.),
                        v(0.189, 2.8, h.z * 1.82),
                        0.37,
                        0.92,
                        v(-0.04 * r, 0., 0.),
                        0x626d73,
                    );
                    for j in -2..=2 {
                        let z = j as f32 * 0.93;
                        local.panel(
                            v(0.74 * r, 1.21, z),
                            v(0.078, 3.23, 0.894),
                            if j == 0 { dye } else { 0x657073 },
                        );
                        local.panel(v(0.789 * r, 0.24, z), v(0.018, 0.126, 0.937), 0x161e28);
                        local.bar(
                            v(0.795 * r, 0.13, z),
                            v(0.795 * r, 0.37, z),
                            0.055,
                            0xa8a798,
                        );
                    }
                    local.beam(
                        v(0.785 * r, 2.24, -2.26),
                        v(0.785 * r, 2.24, 2.26),
                        0.046,
                        0.12,
                        c,
                        2.6,
                    );
                }
                local.panel(v(0., 0.59, fwd), v(1.06, 1.63, 0.036), dye);
                local.panel(v(0., 1.09, fwd + 0.024), v(1.06, 0.077, 0.017), c);
                digit(&mut local, v(-0.183, 0.55, fwd + 0.039), 0, 0.258, 0xd5d4c4);
                digit(&mut local, v(0.183, 0.55, fwd + 0.039), n, 0.258, 0xd5d4c4);
                local.panel(v(0., -1.204, fwd), v(0.84, 0.7, 0.077), 0x16202a);
                for i in 0..6 {
                    local.panel(
                        v(0., -1.451 + i as f32 * 0.097, fwd + 0.037),
                        v(0.793, 0.037, 0.081),
                        plate,
                    );
                }
            }
            Kind::Cover => {
                let z = h.z + 0.058;
                local.panel(v(0., 0., z), v(3.34, 1.18, 0.126), plate);
                local.hull(
                    v(0., 0., z + 0.036),
                    v(3.31, 1.06, 0.129),
                    0.56,
                    0.95,
                    Vec3::ZERO,
                    dye,
                );
                local.beam(
                    v(-1.43, 0.436, z + 0.11),
                    v(1.44, 0.436, z + 0.11),
                    0.016,
                    0.047,
                    c,
                    3.8,
                );
                for r in [-1., 1.] {
                    local.hull(
                        v(1.67 * r, 0., 0.),
                        v(0.322, 1.63, 1.84),
                        0.48,
                        0.92,
                        v(-r * 0.119, 0., 0.),
                        0x4b5456,
                    );
                    local.panel(v(1.67 * r, 0., z + 0.03), v(0.12, 0.766, 0.127), 0x252b35);
                    local.beam(
                        v(1.67 * r, 0.26, z + 0.101),
                        v(1.67 * r, 0.38, z + 0.101),
                        0.014,
                        0.027,
                        0xffad49,
                        2.,
                    );
                    local.panel(v(1.884 * r, -0.041, 0.), v(0.051, 0.934, 1.204), plate);
                    local.panel(v(1.92 * r, -0.043, 0.), v(0.026, 0.72, 0.99), dye);
                    for j in -3..=3 {
                        let u = j as f32 * 0.107;
                        local.bar(
                            v(1.94 * r, -0.161, u),
                            v(1.94 * r, 0.124, u + 0.073),
                            0.046,
                            0x232a30,
                        );
                    }
                }
                digit(&mut local, v(-1.11, -0.012, z + 0.12), 0, 0.23, 0xc8caaf);
                digit(&mut local, v(-0.74, -0.012, z + 0.12), n, 0.23, 0xc8caaf);
                for j in 0..7 {
                    let x = 0.27 + 0.149 * j as f32;
                    local.beam(
                        v(x, -0.235, z + 0.119),
                        v(x + 0.183, 0.13, z + 0.119),
                        0.071,
                        0.026,
                        0x19232c,
                        1.,
                    );
                }
            }
            Kind::Canopy => {
                local.panel(v(0., h.y + 0.012, 0.), v(4.19, 0.05, 6.38), cast);
                for n in -2..=2 {
                    local.panel(
                        v(n as f32 * 0.828, h.y + 0.044, 0.),
                        v(0.03, 0.011, 6.26),
                        plate,
                    );
                }
                local.beam(
                    v(-2.14, 0.03, h.z + 0.042),
                    v(2.14, 0.03, h.z + 0.042),
                    0.12,
                    0.27,
                    0x24303b,
                    1.,
                );
                local.beam(
                    v(-1.88, -0.09, h.z + 0.107),
                    v(1.88, -0.09, h.z + 0.107),
                    0.029,
                    0.056,
                    c,
                    3.1,
                );
                for j in -3..=3 {
                    let z = j as f32 * 0.95;
                    local.bar(v(-2.11, -h.y, z), v(2.11, -h.y, z), 0.123, plate);
                    local.bar(v(2.31, 0., z), v(2.31, 0., z + 0.56), 0.152, 0x948064);
                }
            }
            _ => return,
        }
        m.add(
            local,
            Vec3::ZERO,
            Quat::from_rotation_y(if f > 0. { 0. } else { PI }),
            Vec3::ONE,
        );
        m.bar(at(-0.57, -0.77, 0.07), at(-0.11, -0.77, 0.07), 0.034, c);
    }
}

/// A defunct tidal lock sits outside each end wall. The tall casts carry an
/// interrupted deck above the middle sightline. No decorative object crosses
/// a grapple lane or occupies a tile when a playable wall opens up.
pub fn floodwall(sky: &mut Model) {
    const CAST: u32 = 0x8a8980;
    const TARMAC: u32 = 0x343b3e;
    const ENAMEL: u32 = 0xb4542b;
    const TRIM: u32 = 0xc4b087;
    const SEAL: u32 = 0x15202a;
    for end in [-1., 1.] {
        let mut lock = Model::default();
        for f in [-1., 1.] {
            let p = |x: f32, y: f32, z: f32| v(f * x, y, z);
            let tall = if f > 0. { 21. } else { 12.6 };
            // Deep reveals and splayed supports for a nearby transfer tower.
            lock.hull(
                p(19.6, 2., -44.),
                v(10., 18., 12.),
                0.3,
                0.87,
                p(-2.1, 0., 0.6),
                0x535b60,
            );
            lock.hull(
                p(18.4, tall * 0.5 - 2., -40.),
                v(6.35, tall + 4., 7.5),
                0.22,
                0.76,
                p(-4., 0., -2.6),
                CAST,
            );
            lock.hull(
                p(11.7, 1.25, -37.2),
                v(4.5, 20., 5.),
                0.35,
                0.67,
                p(6.1, 0., -1.),
                CAST,
            );
            lock.hull(
                p(10.8, 1.56, -35.7),
                v(1.51, 19.5, 1.53),
                0.17,
                1.,
                p(6.1, 0., -1.),
                TARMAC,
            );
            lock.hull(
                p(12.45, 1.6, -35.41),
                v(1.08, 19.8, 1.72),
                0.2,
                1.,
                p(6.2, 0., -1.),
                TRIM,
            );
            lock.panel(p(16.85, 11.25, -38.), v(12.31, 2.09, 7.1), TARMAC);
            lock.panel(p(16.85, 12.42, -38.), v(13.03, 0.46, 7.57), CAST);
            lock.panel(p(16.85, 11.36, -34.41), v(11.8, 1.06, 0.29), SEAL);
            lock.panel(p(16.85, 11.86, -34.22), v(11.96, 0.13, 0.18), ENAMEL);
            for j in 0..12 {
                let x = 11.68 + j as f32 * 0.93;
                lock.panel(p(x, 11.27, -34.26), v(0.09, 1., 0.32), TARMAC);
                if j % 4 != 3 {
                    lock.beam(
                        p(x + 0.15, 11.52, -34.16),
                        p(x + 0.73, 11.52, -34.16),
                        0.073,
                        0.09,
                        0xffbd6b,
                        4.7,
                    );
                }
            }
            for j in 0..3 {
                let x = 15.2 + j as f32 * 1.22;
                lock.panel(p(x, tall * 0.5 + 1., -36.7), v(0.87, tall - 1., 0.75), SEAL);
                lock.panel(
                    p(x, tall * 0.5 + 1.2, -36.25),
                    v(0.39, tall - 1., 0.42),
                    if j == 2 { ENAMEL } else { TARMAC },
                );
            }
            lock.hull(
                p(16.6, tall + 0.51, -40.),
                v(6.35, 1.48, 8.52),
                0.11,
                1.02,
                Vec3::ZERO,
                TARMAC,
            );
            lock.panel(p(16.6, tall + 1.32, -40.), v(6.69, 0.308, 8.67), TRIM);
            for i in 0..4 {
                let x = 14.62 + i as f32 * 1.47;
                lock.panel(p(x, tall + 1.9, -36.1), v(0.065, 0.99, 0.067), SEAL);
            }
            for h in [tall + 1.92, tall + 2.4] {
                lock.bar(p(14.6, h, -36.1), p(19.04, h, -36.1), 0.071, SEAL);
            }
            if f > 0. {
                lock.panel(p(12.2, 16.6, -38.3), v(4.63, 9.4, 4.47), CAST);
                lock.panel(p(10.03, 16.6, -37.89), v(0.58, 9.4, 4.91), TARMAC);
                lock.panel(p(12.4, 16.87, -35.99), v(3.87, 6.93, 0.2), ENAMEL);
                for j in 0..2 {
                    digit(
                        &mut lock,
                        p(11.49 + j as f32 * 1.72, 17.3, -35.85),
                        j + 1,
                        1.23,
                        0xd1c8ad,
                    );
                }
                lock.bar(
                    p(14.16, tall, -38.),
                    p(14.16, tall + 6.47, -38.),
                    0.143,
                    SEAL,
                );
                lock.glow(
                    p(14.16, tall + 6.47, -38.),
                    p(14.16, tall + 6.71, -38.),
                    0.17,
                    EMBER,
                );
            }
            // Outboard sun-breakers and recessed crane-bay windows.
            for k in 0..4 {
                let z = -26. + k as f32 * 7.43;
                let ht = 15. + grain(k, 3) * 6.;
                lock.hull(
                    p(24.5, ht * 0.5 - 2.1, z),
                    v(6.4, ht + 4.2, 7.32),
                    0.12,
                    0.85,
                    p(3.7, 0., 0.),
                    0x646d6c,
                );
                lock.panel(p(21.84, 11.6, z), v(1.72, 2.73, 7.41), SEAL);
                lock.panel(p(21.22, 13.32, z), v(2.81, 0.49, 7.46), CAST);
                lock.panel(p(21.25, 10.3, z), v(2.52, 0.39, 7.49), TARMAC);
                lock.hull(
                    p(20.86, 6., z + 3.48),
                    v(3.82, 16., 1.05),
                    0.2,
                    0.6,
                    p(3.79, 0., 0.),
                    CAST,
                );
                for j in 0..6 {
                    let x = z - 3.2 + j as f32 * 1.19;
                    lock.bar(p(20.93, 10.45, x), p(20.93, 13.26, x), 0.14, 0x555a57);
                    lock.beam(
                        p(20.94, 12.56, x),
                        p(20.94, 12.56, x + 0.79),
                        0.1,
                        0.09,
                        0xffbe73,
                        2.9,
                    );
                }
            }
            let deck = |x: f32| p(x, 9.14, -38.);
            lock.beam(deck(4.26), deck(13.9), 1.78, 0.74, CAST, 1.);
            for j in 0..8 {
                let x = 4.3 + j as f32 * 1.24;
                lock.bar(p(x, 9.42, -37.21), p(x, 10.63, -37.21), 0.07, TARMAC);
            }
            lock.bar(p(4.3, 10.62, -37.21), p(13.1, 10.62, -37.21), 0.08, TARMAC);
            lock.bar(p(4.3, 10.16, -37.21), p(13.1, 10.16, -37.21), 0.06, TARMAC);
            for j in 0..3 {
                let x = 8.1 + j as f32 * 1.63;
                lock.beam(
                    p(x, 5.54, -38.),
                    p(x - 2.73, 8.89, -38.),
                    0.95,
                    0.61,
                    TARMAC,
                    1.,
                );
            }
        }
        for n in 0..3 {
            let point = |i: usize| {
                let t = i as f32 / 30.;
                let sag = (2. * t - 1.).powi(2);
                v(
                    -14.7 + 29.8 * t,
                    12.3 + t * 3.5 - (1. - sag) * (5. - n as f32 * 0.74),
                    -40. - n as f32 * 0.36,
                )
            };
            for j in 0..30 {
                lock.bar(point(j), point(j + 1), 0.057, SEAL);
            }
        }
        sky.add(
            lock,
            Vec3::ZERO,
            Quat::from_rotation_y(if end > 0. { 0. } else { PI }),
            Vec3::ONE,
        );
    }
}
