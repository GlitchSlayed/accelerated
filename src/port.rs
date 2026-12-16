//! Perihelion. Model-space work stays on its collision plate. The dockyard
//! skyline is outside the footprint, not a set of invisible play surfaces.
use crate::{art, geo::*};
use accelerated::arena::{Kind, Tile};
use bevy::prelude::*;
const FERRY: u32 = 0xb04529;
const LIME: u32 = 0xe6c059;
const CIP: u32 = 0x23303a;
const CERAMIC: u32 = 0xbcb9ab;
const SEAM: u32 = 0x718790;
const CHARGE: u32 = 0x63d4f1;

pub fn tile(t: Tile) -> Model {
    if t.grade != Vec3::ZERO {
        return grade(t);
    }
    let h = t.half;
    if matches!(t.kind, Kind::Rail) || t.at.z.abs() > 25. && t.kind != Kind::Deck {
        return art::tile(t);
    }
    if t.kind == Kind::Deck {
        let mut m = art::tile(t);
        let y = h.y + 0.052;
        // Orange verges differentiate the two uninterrupted haul roads.
        let sx = t.at.x.signum();
        if t.at.x.abs() > 13. {
            for lateral in [-0.34, -0.15] {
                m.beam(
                    v(sx * lateral, y, -2.94),
                    v(sx * lateral, y, 2.94),
                    0.09,
                    0.007,
                    FERRY,
                    1.11,
                );
            }
            for z in [-1.52, 1.52] {
                m.beam(
                    v(sx * 1.54, y, z - 0.68),
                    v(sx * 1.54, y, z + 0.68),
                    0.06,
                    0.012,
                    CERAMIC,
                    1.21,
                );
            }
        }
        if t.at.x.abs() < 5. {
            for x in [-1.85, -1.68] {
                m.beam(
                    v(x * sx, y, -2.96),
                    v(x * sx, y, 2.96),
                    0.056,
                    0.018,
                    SEAM,
                    1.22,
                );
            }
            // Three sets of chevrons, aligned to exits at both ends and mid.
            if [3., 9.].contains(&t.at.z.abs()) {
                let z = if t.at.z.abs() == 3. { -2.22 } else { 2.18 } * t.at.z.signum();
                for index in 0..3 {
                    let x = (0.44 + index as f32 * 0.51) * sx;
                    for sign in [-1., 1.] {
                        m.beam(
                            v(x, y, z + sign * 0.52),
                            v(x + sx * 0.3, y, z),
                            0.127,
                            0.01,
                            LIME,
                            1.34,
                        );
                    }
                }
            }
        }
        return m;
    }
    let mut m = Model::default();
    let zero = Vec3::ZERO;
    let size = h * 2.;
    if t.at.y < 3. {
        // Board-formed trench retaining ribs. Recess intake grilles, joints
        // and cold guide strips; wall edges follow the actual collision.
        m.hull(zero, size - v(0.044, 0., 0.04), 0.086, 1., zero, 0x66696a);
        let sign = t.at.z.signum();
        let ink = if sign > 0. { 0x238f9a } else { 0xd85e3e };
        for side in [-1., 1.] {
            let x = side * (h.x - 0.005);
            for z in [-2.91, -1.6, 0., 1.6, 2.91] {
                m.panel(v(x, 0., z), v(0.07, 3.96, 0.12), CIP);
                m.panel(v(x + side * 0.03, -0.2, z), v(0.07, 3.51, 0.053), SEAM);
            }
            m.panel(v(x, 1.52, 0.), v(0.083, 0.49, 6.83), FERRY);
            m.panel(v(x, 1.92, 0.), v(0.11, 0.21, 7.), CIP);
            for i in 0..18 {
                let z = -2.89 + i as f32 * 0.34;
                m.panel(v(x + side * 0.04, 1.54, z), v(0.064, 0.22, 0.22), CIP);
            }
            for z in [-2., 2.] {
                m.glow(
                    v(x + side * 0.054, 1.91, z - 0.72),
                    v(x + side * 0.054, 1.91, z + 0.72),
                    0.058,
                    CHARGE,
                );
                m.panel(v(x, -1.57, z), v(0.095, 0.22, 2.1), ink);
            }
            m.panel(v(0., 0., side * h.z), v(h.x * 1.7, 3.89, 0.036), LIME);
            for y in [-1.55, -0.72, 0.11, 0.94, 1.77] {
                m.panel(v(0., y, side * (h.z + 0.03)), v(0.48, 0.28, 0.038), CIP);
            }
        }
        return m;
    }
    // Floating handoff bridges: the real slab spans the trench, including
    // its underframe, rather than a decorative invisible overhead blocker.
    m.hull(
        zero,
        size - v(0.042, 0.018, 0.044),
        0.13,
        1.,
        zero,
        0x3b454a,
    );
    let y = h.y + 0.006;
    for sign in [-1., 1.] {
        let z = sign * (h.z - 0.042);
        m.panel(v(0., 0., z), v(h.x * 2. - 0.103, 0.48, 0.11), FERRY);
        for i in 0..16 {
            let x = -h.x + 0.27 + i as f32 * (h.x * 2. - 0.54) / 15.;
            m.panel(v(x, -0.02, z + sign * 0.057), v(0.12, 0.23, 0.012), CIP);
        }
        let x = sign * (h.x - 0.16);
        m.beam(
            v(x, y, -h.z + 0.18),
            v(x, y, h.z - 0.18),
            0.097,
            0.017,
            CERAMIC,
            1.12,
        );
        m.panel(
            v(0., -h.y + 0.01, z * 0.84),
            v(h.x * 1.91, 0.099, 0.12),
            CIP,
        );
        m.glow(
            v(-h.x + 0.5, -h.y - 0.04, z * 0.84),
            v(h.x - 0.5, -h.y - 0.04, z * 0.84),
            0.036,
            CHARGE,
        );
        for n in 0..5 {
            let z = sign * (0.16 + n as f32 * (h.z - 0.38) / 4.);
            m.beam(
                v(-h.x + 0.26, y, z),
                v(h.x - 0.26, y, z),
                0.023,
                0.009,
                CIP,
                0.82,
            );
        }
    }
    if t.at.z == 0. {
        for (r, w, ink) in [
            (1.51, 0.083, LIME),
            (1.83, 0.058, CERAMIC),
            (1.98, 0.018, SEAM),
        ] {
            m.ring(v(0., y + 0.021, 0.), Vec3::Y, r, w, ink, 1.44);
        }
        for s in [-1., 1.] {
            for k in 0..11 {
                let z = s * (2.7 + 0.41 * k as f32);
                m.panel(v(0., y, z), v(0.12, 0.013, 0.22), LIME);
            }
        }
    }
    m
}

fn grade(t: Tile) -> Model {
    let mut m = Model::default();
    let u = t.grade.normalize();
    let n = u.cross(Vec3::Y);
    let l = t.half.dot(u.abs());
    let w = t.half.dot(n.abs());
    let h = t.half.y;
    let pos = |s: f32, p: f32| u * s + n * p + Vec3::Y * (s * h / l);
    let [a, b, c, d] = [pos(-l, -w), pos(-l, w), pos(l, w), pos(l, -w)];
    let inside = Vec3::NEG_Y * h * 0.55;
    let base = Vec3::NEG_Y * h * 2.;
    for (points, ink) in [
        (&[a, b, c, d][..], 0x434a4d),
        (&[a, b, c + base, d + base], CIP),
        (&[c, d, d + base, c + base], CIP),
        (&[a, d, d + base], 0x454b50),
        (&[b, c, c + base], 0x454b50),
    ] {
        m.skin(points, inside, ink, 0.99);
    }
    for side in [-1., 1.] {
        for (inset, width, ink) in [
            (0.13, 0.16, FERRY),
            (0.46, 0.041, CERAMIC),
            (0.72, 0.1, LIME),
        ] {
            let p = side * (w - inset);
            m.beam(pos(-l, p), pos(l, p), width, 0.033, ink, 1.17);
        }
        for k in 1..14 {
            let s = l * (k as f32 / 7. - 1.);
            let p = pos(s, w * side);
            let low = v(p.x, -h, p.z);
            m.beam(p, low, 0.085, 0.09, FERRY, 1.);
            m.beam(
                pos(s, 0.) + Vec3::Y * 0.011,
                pos(s - 0.14, side * 0.66) + Vec3::Y * 0.011,
                0.064,
                0.01,
                if k % 3 == 0 { LIME } else { SEAM },
                1.15,
            );
        }
    }
    m
}

fn tower(m: &mut Model, c: Vec3, height: f32, order: usize) {
    let p = |x: f32, y: f32, z: f32| c + v(x, y, z);
    let top = height;
    let r = 1.08;
    let mut last = None;
    for i in 0..=32 {
        let a = std::f32::consts::TAU * i as f32 / 32.;
        let radial = v(a.cos(), 0., a.sin());
        let base = p(0., -3., 0.) + radial * r * 1.42;
        let lip = p(0., top, 0.) + radial * r;
        if let Some((b, l)) = last {
            m.skin(&[b, base, lip, l], p(0., top * 0.37, 0.), CERAMIC, 1.12);
        }
        last = Some((base, lip));
        if i % 4 == 0 {
            m.bar(base, lip, 0.093, SEAM);
        }
    }
    for k in 0..4 {
        m.ring(
            p(0., top - 0.13 - 0.16 * k as f32, 0.),
            Vec3::Y,
            1.11,
            0.17,
            CIP,
            1.,
        );
    }
    for k in 0..order {
        m.ring(
            p(0., top - 1.3 - 0.55 * k as f32, 0.),
            Vec3::Y,
            1.15,
            0.24,
            FERRY,
            1.31,
        );
    }
    for k in 0..3 {
        let y = top - 3.6 - k as f32 * 4.7;
        m.ring(p(0., y, 0.), Vec3::Y, 1.21 + 0.1 * k as f32, 0.14, SEAM, 1.);
    }
    m.ring(p(0., top + 0.02, 0.), Vec3::Y, 1.04, 0.071, CHARGE, 4.);
    m.glow(p(0., top + 0.1, 0.), p(0., top + 0.5, 0.), 0.116, 0xff6844);
}

fn gantry(m: &mut Model, side: f32, z: f32, top: f32) {
    let p = |x: f32, y: f32, d: f32| v(side * x, y, z + d);
    for dz in [-1.32, 1.32] {
        for x in [19.9, 27.4] {
            m.beam(p(x, -2., dz), p(23.2, top, dz), 0.71, 0.68, FERRY, 1.);
            for k in 0..3 {
                let y = 3.79 * k as f32 + 1.17;
                m.beam(p(23.2, y, dz), p(23.2, y + 2.7, dz), 0.22, 0.32, CIP, 1.);
            }
        }
        for up in [0., 1.12] {
            m.beam(
                p(10.2, top + up, dz),
                p(32., top + up, dz),
                0.17,
                0.19,
                FERRY,
                1.14,
            );
        }
        for k in 0..18 {
            let x = 10.2 + k as f32 * 1.19;
            let up = if k % 2 == 0 { 1.12 } else { 0. };
            m.beam(
                p(x, top + up, dz),
                p(x + 1.19, top + 1.12 - up, dz),
                0.134,
                0.16,
                FERRY,
                1.,
            );
        }
        m.beam(
            p(23.3, top, dz),
            p(24.8, top + 4.8, dz),
            0.43,
            0.46,
            FERRY,
            1.17,
        );
        for x in [10.3, 16.5, 31.64] {
            m.bar(p(24.8, top + 4.8, dz), p(x, top + 1.12, dz), 0.058, SEAM);
        }
    }
    m.hull(
        p(29.5, top + 0.74, 0.),
        v(4.5, 2.27, 3.3),
        0.12,
        1.,
        Vec3::ZERO,
        CIP,
    );
    m.hull(
        p(20.5, top - 0.64, 0.),
        v(2.9, 1.31, 2.8),
        0.052,
        1.,
        Vec3::ZERO,
        FERRY,
    );
    for dz in [-1.1, 1.1] {
        m.glow(
            p(19., top - 0.43, dz),
            p(20.77, top - 0.43, dz),
            0.057,
            CHARGE,
        );
        m.bar(p(15.4, top, dz), p(15.4, top - 2.71, dz), 0.033, SEAM);
    }
    m.panel(p(15.4, top - 2.74, 0.), v(1.02, 0.36, 2.68), LIME);
    for k in 0..6 {
        let x = 10.59 + 3.47 * k as f32;
        m.bar(p(x, top, -1.47), p(x, top, 1.47), 0.29, CIP);
        m.glow(
            p(x, top - 0.17, -0.6),
            p(x, top - 0.17, 0.6),
            0.059,
            0xffce7e,
        );
    }
}

pub fn skyline() -> Model {
    let mut m = Model::default();
    crate::viaduct::skyline(&mut m);
    for sign in [-1., 1.] {
        // Crane booms only overhang the high clearance zone.
        gantry(&mut m, sign, sign * 15.7, 15.9);
        gantry(&mut m, sign, -sign * 22.7, 20.8);
        for (k, z) in [-11.4, 0., 11.4].into_iter().enumerate() {
            // One, two and three oxide bands mark the transfer slots.
            tower(
                &mut m,
                v(21.85 * sign, 0., z),
                if k == 1 { 22.05 } else { 16.41 },
                k + 1,
            );
        }
        for k in -5..=5 {
            let z = k as f32 * 5.92;
            let h = if k % 3 == 0 { 10.2 } else { 7.67 };
            m.hull(
                v(20.2 * sign, -3.36, z),
                v(3.16, h + 11., 5.9),
                0.21,
                1.,
                Vec3::ZERO,
                0x435461,
            );
            m.panel(v(20.2 * sign, 0.5 * h + 2.17, z), v(3.13, 0.27, 5.76), CIP);
            for n in 0..5 {
                let x = 18.75 + if n % 2 == 0 { 0.19 } else { 0. };
                m.beam(
                    v(sign * x, 0., z - 2.58 + 1.2 * n as f32),
                    v(sign * x, h * 0.52 + 1.99, z - 2.58 + 1.2 * n as f32),
                    0.27,
                    0.35,
                    SEAM,
                    1.06,
                );
            }
            m.glow(
                v(18.44 * sign, h * 0.5 + 2.1, z - 2.45),
                v(18.44 * sign, h * 0.5 + 2.1, z + 2.45),
                0.06,
                LIME,
            );
        }
        for column in -3i32..=3 {
            let x = column as f32 * 5.44;
            for row in 0..(2 + column.unsigned_abs() % 3) {
                let y = row as f32 * 2.28 + 0.8;
                let ink = match (column.unsigned_abs() + row) % 4 {
                    0 => 0x884636,
                    1 => 0x3b5e66,
                    2 => 0x76868a,
                    _ => 0x383f49,
                };
                let q = |u: f32, vv: f32, w: f32| v(x + u, y + vv, (34.7 + w) * sign);
                m.hull(
                    q(0., 0., 0.),
                    v(5.26, 2.24, 2.33),
                    0.147,
                    1.,
                    Vec3::ZERO,
                    ink,
                );
                for i in -7..=7 {
                    m.bar(
                        q(i as f32 * 0.32, -0.94, -1.19),
                        q(i as f32 * 0.32, 0.94, -1.19),
                        0.062,
                        ink,
                    );
                }
                m.bar(q(-2.48, 0.91, -1.19), q(2.48, 0.91, -1.19), 0.07, CIP);
            }
        }
    }
    m
}
