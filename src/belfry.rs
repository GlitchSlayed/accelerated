//! Bell Throat / drained archive. Each slab carries its own clipped
//! registration marks; no floating track after a quarter breaks away.
use crate::{art, geo::*};
use accelerated::arena::{Kind, Tile};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CONCRETE: u32 = 0x767575;
const PATINA: u32 = 0x519394;
const STEATITE: u32 = 0xb2b3a7;
const BASALT: u32 = 0x222737;
const INDIGO: u32 = 0x313953;
const TIN: u32 = 0x575866;
const GLASS: u32 = 0x102633;
const CUPRIC: u32 = 0xba653b;
const FLASH: u32 = 0xffb074;
const PEARL: u32 = 0xb9e3ff;

fn radial(a: f32, r: f32, y: f32) -> Vec3 {
    v(a.cos() * r, y, a.sin() * r)
}
fn track(m: &mut Model, t: Tile, radius: f32, w: f32, ink: u32, gain: f32) {
    let y = t.half.y + 0.052;
    let centre = Vec3::new(t.at.x, 0., t.at.z);
    let q = centre.abs() - t.half;
    if v(q.x.max(0.), 0., q.z.max(0.)).length() > radius + 0.04
        || (centre.abs() + t.half).length() < radius
    {
        return;
    }
    let n = if radius > 8. { 128 } else { 72 };
    for i in 0..n {
        let p = radial(TAU * i as f32 / n as f32, radius, y) - centre;
        let b = radial(TAU * (i + 1) as f32 / n as f32, radius, y) - centre;
        let mut lo: f32 = 0.;
        let mut hi: f32 = 1.;
        let d = b - p;
        for a in [0, 2] {
            let extent = t.half[a] - 0.025;
            if d[a].abs() < 0.00001 {
                if p[a].abs() > extent {
                    hi = -1.;
                }
            } else {
                let it = (-extent - p[a]) / d[a];
                let end = (extent - p[a]) / d[a];
                lo = lo.max(it.min(end));
                hi = hi.min(it.max(end));
            }
        }
        if hi - lo > 0.01 {
            let u = p + d * lo;
            let q = p + d * hi;
            let l = Vec3::Y.cross(d).normalize() * w * 0.5;
            m.skin(&[u + l, q + l, q - l, u - l], u - Vec3::Y, ink, gain);
        }
    }
}
fn slab(t: Tile) -> Model {
    let mut m = Model::default();
    let h = t.half;
    let y = h.y;
    let high = t.kind != Kind::Deck;
    m.hull(
        Vec3::ZERO,
        2. * h - v(0.026, 0., 0.026),
        0.097,
        0.998,
        Vec3::ZERO,
        if high { CUPRIC } else { BASALT },
    );
    let a = h.x.ceil() as i32;
    let b = h.z.ceil() as i32;
    let dx = (h.x - 0.097) * 2. / a as f32;
    let dz = (h.z - 0.097) * 2. / b as f32;
    for i in 0..a {
        for j in 0..b {
            let p = v(
                (i as f32 - (a - 1) as f32 * 0.5) * dx,
                y - 0.003,
                (j as f32 - (b - 1) as f32 * 0.5) * dz,
            );
            let k = (i * 3 + j * 7 + t.at.z as i32).rem_euclid(5);
            let ink = if high {
                [0x777675, 0x72716e, 0x777471, 0x7f7b75, 0x696b6a][k as usize]
            } else {
                [0x353e52, 0x343f51, 0x303c4d, 0x384356, 0x30394b][k as usize]
            };
            m.panel(p, v(dx - 0.017, 0.054, dz - 0.017), ink);
            if k < 2 {
                m.panel(p + v(0., 0.037, dz * 0.39), v(dx * 0.34, 0.013, 0.084), TIN);
            }
        }
    }
    let (axis, w, l) = if h.x > h.z {
        (Vec3::X, h.z, h.x)
    } else {
        (Vec3::Z, h.x, h.z)
    };
    let across = axis.cross(Vec3::Y);
    for sign in [-1., 1.] {
        let at = |u: f32, vv: f32, yy: f32| axis * u + across * sign * vv + Vec3::Y * yy;
        m.beam(
            at(-l + 0.13, w - 0.16, y + 0.038),
            at(l - 0.13, w - 0.16, y + 0.038),
            0.057,
            0.016,
            if high { STEATITE } else { TIN },
            1.28,
        );
        if high {
            m.glow(
                at(-l + 0.13, w - 0.016, 0.),
                at(l - 0.13, w - 0.016, 0.),
                0.067,
                PEARL,
            );
            for i in [-1., 0., 1.] {
                m.bar(
                    at(-l + 0.2, w * (0.42 + i * 0.24), -y - 0.058),
                    at(l - 0.2, w * (0.42 + i * 0.24), -y - 0.058),
                    0.12,
                    BASALT,
                );
            }
            for i in 0..l.ceil() as i32 {
                let u = -l + 0.58 + i as f32 * 1.92;
                m.bar(
                    at(u, 0., -y - 0.061),
                    at(u, w - 0.23, -y - 0.061),
                    0.118,
                    BASALT,
                );
                if i % 2 == 0 {
                    m.glow(
                        at(u, 0.25, -y - 0.132),
                        at(u, w - 0.33, -y - 0.132),
                        0.086,
                        PEARL,
                    );
                }
            }
        }
    }
    if high {
        for (r, w, c) in [
            (11.54, 0.079, BASALT),
            (11.71, 0.123, CUPRIC),
            (12.21, 0.064, STEATITE),
            (14.81, 0.11, CUPRIC),
            (15.11, 0.064, BASALT),
            (15.26, 0.084, STEATITE),
        ] {
            track(&mut m, t, r, w, c, 1.28);
        }
        if t.at.z == 0. {
            m.ring(v(0., y + 0.055, 0.), Vec3::Y, 2.45, 0.11, BASALT, 1.);
            m.ring(v(0., y + 0.067, 0.), Vec3::Y, 2.54, 0.048, FLASH, 1.8);
        }
    } else {
        for (r, w, c, g) in [
            (2.1, 0.066, PEARL, 1.94),
            (2.42, 0.093, CUPRIC, 1.45),
            (5.9, 0.088, TIN, 1.),
            (6.25, 0.107, PATINA, 1.3),
            (6.44, 0.039, PEARL, 1.74),
            (8.22, 0.054, CUPRIC, 1.24),
            (8.49, 0.11, CUPRIC, 1.21),
            (11.15, 0.064, PEARL, 1.51),
            (13.18, 0.046, PATINA, 1.4),
            (15.52, 0.049, STEATITE, 1.4),
        ] {
            track(&mut m, t, r, w, c, g);
        }
    }
    m
}

fn spoke(t: Tile) -> Model {
    let mut m = Model::default();
    let u = t.grade.normalize();
    let n = u.cross(Vec3::Y);
    let l = t.half.dot(u.abs());
    let w = t.half.dot(n.abs());
    let h = t.half.y;
    let at = |s: f32, p: f32| u * s + n * p + Vec3::Y * (s * h / l);
    let [a, b, c, d] = [at(-l, -w), at(-l, w), at(l, w), at(l, -w)];
    let base = Vec3::NEG_Y * h * 2.;
    for (points, ink) in [
        (&[a, b, c, d][..], TIN),
        (&[a, b, c + base, d + base], BASALT),
        (&[c, d, d + base, c + base], BASALT),
        (&[a, d, d + base], CONCRETE),
        (&[b, c, c + base], CONCRETE),
    ] {
        m.skin(points, base * 0.22, ink, 1.);
    }
    for side in [-1., 1.] {
        for i in 0..13 {
            let t = -l + 0.23 + i as f32 * (l * 2. - 0.46) / 12.;
            let p = at(t, w * side);
            m.bar(p, v(p.x, -h, p.z), 0.106, CUPRIC);
            m.beam(
                at(t, 0.) + Vec3::Y * 0.013,
                at(t, w * side),
                0.034,
                0.022,
                BASALT,
                1.,
            );
            if i % 4 == 1 {
                m.beam(
                    at(t + 0.285, 0.) + Vec3::Y * 0.023,
                    at(t, side * 0.76) + Vec3::Y * 0.023,
                    0.084,
                    0.021,
                    PEARL,
                    1.65,
                );
            }
        }
        for (off, width, ink, gain) in [
            (0.107, 0.19, CUPRIC, 1.4),
            (0.21, 0.045, PEARL, 2.34),
            (0.51, 0.075, STEATITE, 1.),
        ] {
            let x = side * (w - off);
            m.beam(at(-l, x), at(l, x), width, 0.052, ink, gain);
        }
    }
    m
}

fn chime() -> Model {
    let mut m = Model::default();
    for i in 0..28 {
        let a = i as f32 * TAU / 28.;
        let p = radial(a, 0.82, 0.);
        m.beam(
            p - Vec3::Y * 2.37,
            p + Vec3::Y * 2.48,
            0.176,
            0.136,
            if i % 3 == 0 { CUPRIC } else { BASALT },
            1.,
        );
        if i % 2 == 0 {
            m.glow(radial(a, 0.93, -1.88), radial(a, 0.93, 1.58), 0.052, PEARL);
        }
    }
    for (y, r, w, col) in [
        (-2.49, 1., 0.29, CUPRIC),
        (-2.21, 1.02, 0.083, PEARL),
        (-1.57, 0.97, 0.12, TIN),
        (1.34, 0.98, 0.21, CUPRIC),
        (1.74, 0.98, 0.14, TIN),
        (2.35, 0.98, 0.32, TIN),
    ] {
        m.ring(Vec3::Y * y, Vec3::Y, r, w, col, 1.4);
    }
    m.orb(Vec3::NEG_Y * 2.11, 0.57, 14, PEARL, 2.89);
    for i in 0..4 {
        let a = TAU * 0.25 * i as f32;
        m.bar(radial(a, 0.77, 2.32), radial(a, 10.65, 38.55), 0.063, TIN);
    }
    m
}
fn screen(t: Tile) -> Model {
    let mut m = Model::default();
    let h = t.half;
    let thin = h.x < h.z;
    let w = h.x.max(h.z);
    let d = h.x.min(h.z);
    let pos = |x, y, z| if thin { v(z, y, x) } else { v(x, y, z) };
    m.hull(
        Vec3::ZERO,
        h * 2. - pos(0.036, 0.052, 0.164),
        0.096,
        0.998,
        Vec3::ZERO,
        BASALT,
    );
    for s in [-1., 1.] {
        for i in -6..=6 {
            let x = i as f32 * w * 0.151;
            m.panel(
                pos(x, 0., s * (d - 0.066)),
                pos(w * 0.14, 2. * h.y - 0.32, 0.071),
                if i % 3 == 0 { INDIGO } else { GLASS },
            );
            m.panel(
                pos(x + w * 0.067, 0., s * (d - 0.021)),
                pos(0.053, 2. * h.y - 0.164, 0.055),
                if i % 4 == 0 { CUPRIC } else { TIN },
            );
            let n = (31 * i + 7 * (t.at.z as i32)).rem_euclid(13);
            if n < 6 {
                let y = 0.195 * (n as f32 - 4.);
                m.beam(
                    pos(x, y, s * d),
                    pos(x, y + 0.354, s * d),
                    0.077,
                    0.043,
                    if n % 3 == 0 { PEARL } else { FLASH },
                    1.96,
                );
            }
        }
        for y in [-h.y + 0.22, h.y - 0.22] {
            m.beam(
                pos(-w + 0.1, y, s * d),
                pos(w - 0.1, y, s * d),
                0.151,
                0.046,
                CUPRIC,
                1.,
            );
            m.glow(
                pos(-w + 0.18, y + 0.15, s * d),
                pos(w - 0.18, y + 0.15, s * d),
                0.038,
                PEARL,
            );
        }
    }
    if t.kind == Kind::Canopy {
        for z in [-1.65, 1.65] {
            m.bar(v(0., h.y, z), v(t.at.x.signum() * 5.6, 40.19, z), 0.07, TIN);
        }
    }
    m
}

pub fn tile(t: Tile) -> Model {
    if t.grade != Vec3::ZERO {
        return spoke(t);
    }
    if t.kind == Kind::Deck || t.half.y < 0.25 {
        return slab(t);
    }
    if t.kind == Kind::Cover && t.at.y > 8. {
        return chime();
    }
    if t.kind == Kind::Rail || t.at.z.abs() < 23. {
        return screen(t);
    }
    art::tile(t)
}
fn arch(a: f32, height: f32, width: f32, length: f32, n: f32) -> Vec3 {
    let c = a.cos();
    let s = a.sin();
    v(
        width * c.signum() * c.abs().powf(n),
        height,
        length * s.signum() * s.abs().powf(n),
    )
}
pub fn vault() -> Model {
    let mut m = Model::default();
    let path = [
        (-6., 19.8, 32.4, 0.49),
        (8.6, 19.8, 32.4, 0.49),
        (10.61, 21.72, 33.4, 0.51),
        (15.69, 21.61, 33.3, 0.52),
        (18.37, 23.84, 35.7, 0.62),
        (25.42, 23.63, 35.4, 0.64),
        (30.12, 21.3, 31.6, 0.73),
        (36.88, 19.17, 25.85, 0.84),
        (42.55, 16.6, 19.92, 0.91),
        (45.76, 12.3, 13.27, 0.96),
        (47.22, 9.8, 9.8, 1.),
        (49.1, 9.8, 9.8, 1.),
    ];
    let tiers = [
        PIER_COLOR, CONCRETE, GLASS, INDIGO, GLASS, PIER_COLOR, TIN, INDIGO, PIER_COLOR, TIN, GLASS,
    ];
    let n = 88;
    for i in 0..n {
        let point = |j: usize, ds: f32, k: f32| {
            let (y, rx, rz, ex) = path[j];
            arch((i as f32 + ds) * TAU / n as f32, y, rx * k, rz * k, ex)
        };
        for (j, &col) in tiers.iter().enumerate() {
            let a = point(j, 0., 1.);
            let b = point(j, 1., 1.);
            let c = point(j + 1, 1., 1.);
            let d = point(j + 1, 0., 1.);
            let toward = v(a.x * 2.5, a.y + 24., a.z * 2.5);
            m.skin(&[a, b, c, d], toward, col, 1.);
            if i % 2 == 0 {
                let outer = if i % 4 == 0 { CUPRIC } else { TIN };
                m.beam(
                    point(j, 0., 0.978),
                    point(j + 1, 0., 0.978),
                    0.51,
                    0.42,
                    outer,
                    1.18,
                );
                if (5..=9).contains(&j) {
                    m.beam(
                        point(j, 0., 0.949),
                        point(j + 1, 0., 0.949),
                        0.084,
                        0.19,
                        if i % 4 == 0 { FLASH } else { PATINA },
                        1.26,
                    );
                }
            }
            if j == 2 || j == 4 {
                for k in 0..4 {
                    let t = 0.1 + 0.214 * k as f32;
                    let p = point(j, t, 0.983);
                    let q = point(j + 1, t, 0.983);
                    m.bar(p, q, 0.104, TIN);
                    if (i + 7 * k) % 4 == 0 {
                        m.glow(
                            p.lerp(q, 0.21),
                            p.lerp(q, 0.78),
                            0.066,
                            if i % 3 == 1 { FLASH } else { PEARL },
                        );
                    }
                }
            }
            if [1, 2, 3, 5, 7, 9, 10, 11].contains(&(j + 1)) {
                let p = point(j + 1, 0., 0.961);
                let q = point(j + 1, 1., 0.961);
                m.beam(p, q, 0.41, 0.6, if j == 9 { STEATITE } else { BASALT }, 1.);
                if j % 2 == 0 || j >= 8 {
                    m.glow(
                        p - Vec3::Y * 0.33,
                        q - Vec3::Y * 0.33,
                        0.154,
                        if j >= 8 { FLASH } else { PEARL },
                    );
                }
            }
        }
    }
    // The archive crane walks across the rim; the eclipse remains open
    // through the middle rather than intersected by a solid ceiling.
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let p = radial(a, 9.66, 47.7);
        let q = radial(a, 9.66, 53.4);
        m.beam(p, q, 0.29, 0.4, BASALT, 1.);
        m.glow(q - Vec3::Y * 0.37, q, 0.13, CUPRIC);
    }
    m.ring(v(0., 52.6, 0.), Vec3::Y, 9.66, 0.27, CUPRIC, 1.);
    m
}
const PIER_COLOR: u32 = 0x575763;
