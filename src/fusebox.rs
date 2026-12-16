//! Fusebox: the two mail lifts and their numbered sorter bridge.
//! Each surface is attached to a real fracture slot, including the guide paint.
use crate::{art, geo::*};
use accelerated::arena::{Kind, Tile};
use bevy::prelude::*;

const OXIDE: u32 = 0x444851;
const IVORY: u32 = 0xccc5af;
const ASH: u32 = 0x767d7f;
const LETTER: u32 = 0xf9b439;
const LAMP: u32 = 0x60daff;

fn route(m: &mut Model, t: Tile) {
    // A double loop on the lower line. Clip segments to each deck square
    // rather than leaving the routing stripe suspended over a lost tile.
    let y = t.half.y + 0.052;
    let paint = |m: &mut Model, a: Vec2, b: Vec2, w: f32, ink: u32| {
        let c = Vec2::new(t.at.x, t.at.z);
        let low = c - Vec2::splat(2.973);
        let high = c + Vec2::splat(2.973);
        let dir = b - a;
        let mut a0 = 0f32;
        let mut b0 = 1f32;
        for k in 0..2 {
            if dir[k].abs() < 0.00001 {
                if a[k] < low[k] || a[k] > high[k] {
                    return;
                }
            } else {
                let u = (low[k] - a[k]) / dir[k];
                let v = (high[k] - a[k]) / dir[k];
                a0 = a0.max(u.min(v));
                b0 = b0.min(u.max(v));
            }
        }
        if b0 > a0 + 0.0001 {
            let x = a + dir * a0 - c;
            let z = a + dir * b0 - c;
            m.beam(v(x.x, y, x.y), v(z.x, y, z.y), w, 0.009, ink, 1.3);
        }
    };
    for side in [-1., 1.] {
        let path = [
            (0., 0.),
            (4.4, 4.9),
            (6.4, 9.7),
            (9.82, 12.89),
            (10.1, 17.1),
            (6., 20.46),
            (-6., 20.46),
            (-10.1, 17.1),
            (-9.82, 12.89),
            (-6.4, 9.7),
            (-4.4, 4.9),
            (0., 0.),
        ];
        let path = path.map(|(x, z)| Vec2::new(x, side * z));
        for (i, p) in path.windows(2).enumerate() {
            paint(m, p[0], p[1], 0.214, LETTER);
            let d = p[1] - p[0];
            let offset = d.perp().normalize() * side * 0.324;
            paint(m, p[0] + offset, p[1] + offset, 0.054, IVORY);
            if i == 3 || i == 7 {
                for j in 0..4 {
                    let a = p[0].lerp(p[1], 0.18 + 0.18 * j as f32);
                    paint(
                        m,
                        a + offset * 1.65,
                        a + offset * 4.61 + d * 0.056,
                        0.133,
                        IVORY,
                    );
                }
            }
        }
    }
}

pub fn tile(t: Tile) -> Model {
    let h = t.half;
    if t.kind == Kind::Deck {
        let mut m = art::tile(t);
        route(&mut m, t);
        return m;
    }
    if t.kind == Kind::Rail || t.at.z.abs() > 23.0 {
        return art::tile(t);
    }
    let mut m = Model::default();
    let lane = t.at.x.signum();
    let panel = match t.kind {
        Kind::Pillar => 0x343e4b,
        Kind::Cover => 0x8e6231,
        _ => 0x212b34,
    };
    m.hull(Vec3::ZERO, h * 2., 0.062, 1., Vec3::ZERO, panel);
    for side in [-1., 1.] {
        let cap = h.y * side;
        m.hull(
            v(0., cap * 0.943, 0.),
            v(h.x * 2.014, (h.y * 0.132).min(0.199), h.z * 2.012),
            0.137,
            1.,
            Vec3::ZERO,
            ASH,
        );
        let z = (h.z + 0.037) * side;
        let x = (h.x + 0.043) * side;
        match t.kind {
            Kind::Pillar if t.at.z.abs() > 10. => {
                // The two marker panels point away from the blind middle.
                m.panel(v(0., 0., z), v(6.38, 3.17, 0.061), INK);
                for i in 0..10 {
                    let y = -1.408 + i as f32 * 0.312;
                    m.beam(
                        v(-3.073, y, z * 1.066),
                        v(3.073, y, z * 1.066),
                        0.084,
                        0.284,
                        OXIDE,
                        1.,
                    );
                    m.bar(
                        v(-3.073, y - 0.112, z * 1.116),
                        v(3.073, y - 0.112, z * 1.116),
                        0.024,
                        ASH,
                    );
                }
                for imp in [-1., 1.] {
                    let x = imp * 3.191;
                    m.hull(
                        v(x, 0., z),
                        v(0.392, 3.78, 0.226),
                        0.479,
                        0.997,
                        Vec3::ZERO,
                        ASH,
                    );
                    m.bar(
                        v(x, -1.244, z + side * 0.121),
                        v(x, 1.244, z + side * 0.121),
                        0.055,
                        INK,
                    );
                    m.glow(
                        v(x, 0.418, z + side * 0.151),
                        v(x, 1.233, z + side * 0.151),
                        0.041,
                        LAMP,
                    );
                }
                let rz = z + side * 0.134;
                for i in 0..3 {
                    let c = (i as f32 - 1.) * 1.418 * lane;
                    for dir in [-1., 1.] {
                        m.beam(
                            v(c - 0.48 * lane, dir * 0.959, rz),
                            v(c + 0.47 * lane, 0., rz),
                            0.027,
                            0.295,
                            if i == 2 { IVORY } else { LETTER },
                            1.23,
                        );
                    }
                }
                m.beam(
                    v(-2.85, 1.811, z),
                    v(2.85, 1.811, z),
                    0.087,
                    0.078,
                    LETTER,
                    1.8,
                );
                m.glow(
                    v(-1.716, 1.783, z + side * 0.081),
                    v(1.716, 1.783, z + side * 0.081),
                    0.042,
                    0xffdd98,
                );
            }
            Kind::Pillar => {
                m.panel(v(x, 0., 0.), v(0.073, h.y * 1.814, h.z * 1.879), INK);
                for j in -4..=4 {
                    let p = j as f32 * 0.612;
                    m.panel(
                        v(x * 1.017, 0., p),
                        v(0.174, 3.718, 0.384),
                        if j == 0 { IVORY } else { ASH },
                    );
                    m.beam(
                        v(x * 1.173, -0.997, p),
                        v(x * 1.173, 1.004, p),
                        0.121,
                        0.024,
                        INK,
                        1.,
                    );
                }
                m.glow(v(0., -1.092, z), v(0., 1.237, z), 0.09, LAMP);
            }
            Kind::Canopy => {
                m.beam(v(-h.x, 0., z), v(h.x, 0., z), 0.095, 0.348, IVORY, 1.);
                m.glow(
                    v(-h.x, 0.058, z + side * 0.06),
                    v(h.x, 0.058, z + side * 0.06),
                    0.051,
                    LAMP,
                );
                m.panel(v(0., cap, 0.), v(h.x * 1.93, 0.022, h.z * 1.83), INK);
                for j in -11..=11 {
                    let x = j as f32 * 0.365;
                    let y = cap * 1.091;
                    m.beam(
                        v(x, y, -h.z + 0.081),
                        v(x, y, h.z - 0.081),
                        0.291,
                        0.046,
                        if j % 6 == 0 { LETTER } else { ASH },
                        1.,
                    );
                }
                for n in [0.24, 0.79] {
                    let at = v(h.x * (2. * n - 1.), cap * 1.226, 0.);
                    m.beam(
                        at - Vec3::Z * h.z,
                        at + Vec3::Z * h.z,
                        0.12,
                        0.039,
                        IVORY,
                        1.,
                    );
                }
            }
            Kind::Cover => {
                for j in 0..6 {
                    let x = (j as f32 - 2.5) * 0.599;
                    m.hull(
                        v(x, 0., z),
                        v(0.47, 1.63 * h.y, 0.149),
                        0.441,
                        1.,
                        Vec3::ZERO,
                        if j % 3 == 0 { LETTER } else { OXIDE },
                    );
                    m.beam(
                        v(x, -h.y * 0.517, z + side * 0.078),
                        v(x, h.y * 0.517, z + side * 0.078),
                        0.039,
                        0.021,
                        SLATE,
                        1.,
                    );
                }
                let y = h.y + 0.035;
                m.bar(
                    v(x * 0.819, y, -h.z * 0.931),
                    v(x * 0.819, y, h.z * 0.931),
                    0.063,
                    LETTER,
                );
                m.bar(
                    v(-h.x * 0.814, y, z * 0.89),
                    v(h.x * 0.814, y, z * 0.89),
                    0.064,
                    IVORY,
                );
                for j in 0..8 {
                    let p = x * 0.031 * side + j as f32 * 0.226;
                    m.beam(
                        v(-h.x * 0.67, y, p * side),
                        v(h.x * 0.67, y, p * side),
                        0.061,
                        0.015,
                        INK,
                        1.,
                    );
                }
            }
            _ => {}
        }
    }
    m
}
