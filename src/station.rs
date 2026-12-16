//! Lantern Cut / the two platforms. All geometry within reach shares its
//! tile's movement, fracture and restoration; the skyline is outside the court.
use crate::{art, geo::*};
use accelerated::arena::{Kind, Tile};
use bevy::prelude::*;
const AZURE: u32 = 0x376e74;
const TILE: u32 = 0x537e7f;
const NICKEL: u32 = 0x899897;
const PIER: u32 = 0x464b50;
const CARBON: u32 = 0x1b262e;
const AMBER: u32 = 0xff9a38;
const BRASS: u32 = 0xad6232;
const MILK: u32 = 0xffe2ac;
const LAMP: u32 = 0xffae45;
const RAIN: u32 = 0xa2ece5;

fn inclined(t: Tile) -> Model {
    let mut m = Model::default();
    let h = t.half;
    let sign = t.grade.z.signum();
    let at = |x: f32, z: f32| v(x, h.y * z / h.z, sign * z);
    let [a, b, c, d] = [at(-h.x, -h.z), at(h.x, -h.z), at(h.x, h.z), at(-h.x, h.z)];
    let fall = Vec3::Y * h.y * 2.;
    let inside = Vec3::NEG_Y * h.y * 0.5;
    for (points, ink) in [
        (&[a, b, c, d][..], AZURE),
        (&[a, b, c - fall, d - fall], CARBON),
        (&[c, d, d - fall, c - fall], PIER),
        (&[a, d, d - fall], PIER),
        (&[b, c, c - fall], PIER),
    ] {
        m.skin(points, inside, ink, 1.);
    }
    for side in [-1., 1.] {
        for (offset, width, ink) in [
            (0.07, 0.11, CARBON),
            (0.24, 0.095, AMBER),
            (0.49, 0.037, MILK),
        ] {
            let x = side * (h.x - offset);
            m.beam(at(x, -h.z), at(x, h.z), width, 0.048, ink, 1.4);
        }
        for i in 1..11 {
            let dz = h.z * (i as f32 * 0.18 - 0.92);
            let end = at(h.x * side, dz);
            m.beam(end, v(end.x, -h.y, end.z), 0.094, 0.06, CARBON, 1.);
            if i % 3 == 0 {
                m.beam(
                    at(0., dz + 0.35) + Vec3::Y * 0.021,
                    at(side * 0.55, dz) + Vec3::Y * 0.021,
                    0.094,
                    0.014,
                    MILK,
                    1.35,
                );
            }
        }
    }
    for i in 1..36 {
        let z = h.z * (i as f32 / 18. - 1.);
        m.beam(
            at(-h.x + 0.34, z),
            at(h.x - 0.34, z),
            0.047,
            0.026,
            if i % 6 == 0 { NICKEL } else { CARBON },
            1.,
        );
    }
    m
}

fn signal(side: f32) -> Model {
    let mut m = Model::default();
    m.hull(
        v(0., 0.54, 0.),
        v(3.32, 0.49, 1.5),
        0.13,
        0.95,
        Vec3::ZERO,
        PIER,
    );
    m.hull(
        v(0., -0.48, 0.),
        v(3.32, 0.39, 1.46),
        0.11,
        1.03,
        Vec3::ZERO,
        CARBON,
    );
    for x in [-1.33, 0., 1.33] {
        m.panel(v(x, 0.76, 0.), v(0.24, 0.15, 1.54), BRASS);
        m.hull(
            v(x, -0.72, 0.),
            v(0.32, 0.17, 1.22),
            0.06,
            1.,
            Vec3::ZERO,
            NICKEL,
        );
    }
    for i in -2..=2 {
        let x = i as f32 * 0.616;
        m.beam(v(x, -0.28, 0.), v(x, 0.34, 0.), 0.51, 1.04, LAMP, 3.9);
        for y in [-0.3, 0.33] {
            m.ring(v(x, y, 0.), Vec3::Y, 0.308, 0.054, BRASS, 1.);
        }
        m.glow(v(x, -0.707, -0.45), v(x, -0.707, 0.45), 0.085, MILK);
    }
    for s in [-1., 1.] {
        for i in -3..=3 {
            let x = i as f32 * 0.525;
            m.bar(v(x, -0.48, s * 0.63), v(x, 0.53, s * 0.63), 0.043, CARBON);
        }
        m.beam(
            v(-1.5, 0.53, s * 0.755),
            v(1.5, 0.53, s * 0.755),
            0.071,
            0.104,
            LAMP,
            4.1,
        );
    }

    // Two tension lines and a messenger cable carry the signal across
    // the cut. These are thin decorative wires, not invisible platforms.
    for z in [-0.46, 0.46] {
        let span = |x: f32| v(x * side, 4.8 - 0.004 * (x + 3.1).powi(2), z);
        for i in -5..=3 {
            let x = i as f32 * 4.;
            let start = if i == -5 { -21.6 } else { x };
            let end = if i == 3 { 15.4 } else { x + 4. };
            m.bar(span(start), span(end), 0.066, CARBON);
            if i % 2 == 0 {
                m.bar(
                    span(start) - Vec3::Y * 0.048,
                    span(start) - Vec3::Y * 0.31,
                    0.066,
                    BRASS,
                );
            }
        }
        for x in [-1.33, 1.33] {
            let a = v(side * x, 0.78, z);
            let b = span(x);
            m.bar(a, b, 0.046, CARBON);
            m.bar(a, a + Vec3::Y * 0.36, 0.083, BRASS);
            m.bar(b, b - Vec3::Y * 0.52, 0.107, BRASS);
        }
        for x in [-21.6, 15.4] {
            let p = span(x);
            m.bar(p, v(p.x, 0.32, z), 0.164, PIER);
            m.bar(p, v(p.x, 0.35, z * 4.16), 0.059, CARBON);
        }
    }
    m
}
fn platform(t: Tile) -> Model {
    let mut m = Model::default();
    let h = t.half;
    m.hull(Vec3::ZERO, h * 2., 0.084, 1., Vec3::ZERO, PIER);
    let pad = t.kind == Kind::Pillar;
    let y = h.y + 0.022;
    for x in -3..=3 {
        let z = 0.;
        let span = 2. * (h.x - 0.06) / 7.;
        m.panel(
            v(x as f32 * span, y - 0.023, z),
            v(span - 0.016, 0.044, h.z * 2. - 0.26),
            if x % 2 == 0 { TILE } else { AZURE },
        );
        m.panel(
            v(x as f32 * span, -h.y - 0.09, z),
            v(0.095, 0.18, h.z * 2. - 0.19),
            CARBON,
        );
    }
    for side in [-1., 1.] {
        let z = (h.z - 0.09) * side;
        let x = (h.x - 0.09) * side;
        m.beam(
            v(-h.x + 0.2, y, z),
            v(h.x - 0.2, y, z),
            0.11,
            0.013,
            AMBER,
            1.4,
        );
        m.beam(
            v(x, y, -h.z + 0.11),
            v(x, y, h.z - 0.11),
            0.15,
            0.023,
            AMBER,
            1.4,
        );
        m.glow(
            v(side * h.x, 0., -h.z + 0.12),
            v(side * h.x, 0., h.z - 0.12),
            0.073,
            LAMP,
        );
        m.glow(
            v(-h.x + 0.18, -0.01, h.z * side),
            v(h.x - 0.18, -0.01, h.z * side),
            0.051,
            MILK,
        );
        for n in -5..=5 {
            let z = (h.z - 0.25) * n as f32 / 5.;
            m.bar(
                v(-h.x + 0.13, -h.y - 0.14, z),
                v(h.x - 0.13, -h.y - 0.14, z),
                0.061,
                CARBON,
            );
            if n % 4 == 0 {
                m.glow(
                    v(-h.x + 0.31, -h.y - 0.18, z),
                    v(h.x - 0.31, -h.y - 0.18, z),
                    0.058,
                    RAIN,
                );
            }
        }
        if pad {
            for n in 0..18 {
                let z = -h.z + 0.34 + n as f32 * (h.z * 2. - 0.68) / 17.;
                m.panel(v(x * 0.89, y, z), v(0.076, 0.026, 0.131), MILK);
            }
        }
    }
    if pad {
        for (rad, width, gain, ink) in [
            (1.62, 0.16, 1., CARBON),
            (1.74, 0.093, 1.86, MILK),
            (1.87, 0.031, 2.74, AMBER),
        ] {
            m.ring(v(0., y + 0.012, 0.), Vec3::Y, rad, width, ink, gain);
        }
    }
    m
}
fn screen(t: Tile) -> Model {
    let mut m = Model::default();
    let h = t.half;
    let turns = h.x < h.z;
    let pos = |x, y, z| if turns { v(z, y, x) } else { v(x, y, z) };
    let w = h.x.max(h.z);
    let d = h.x.min(h.z);
    let mut body = h * 2.;
    if turns {
        body.x -= 0.106;
    } else {
        body.z -= 0.106;
    }
    m.hull(Vec3::ZERO, body, 0.12, 0.99, Vec3::ZERO, PIER);
    let side = usize::from(t.at.z < 0.);
    for s in [-1., 1.] {
        for i in -4..=4 {
            let x = i as f32 * (2. * w - 0.12) / 9.;
            let width = (2. * w - 0.12) / 9. - 0.013;
            for j in 0..4 {
                let dy = (h.y * 2. - 0.45) / 4.;
                let y = (j as f32 + 0.5) * dy - h.y + 0.19;
                let ceramic = match (i + j * 2 + 6) % 4 {
                    0 => 0x456c6c,
                    1 => 0x507370,
                    _ => 0x46716e,
                };
                m.panel(
                    pos(x, y, s * (d - 0.053)),
                    pos(width, dy - 0.009, 0.065),
                    ceramic,
                );
            }
            if i % 3 == 0 {
                m.panel(
                    pos(x, 0., s * (d - 0.011)),
                    pos(0.088, 2. * h.y - 0.24, 0.052),
                    NICKEL,
                );
            }
        }
        for (y, col, wid) in [
            (-h.y + 0.122, CARBON, 0.204),
            (h.y - 0.22, BRASS, 0.266),
            (h.y - 0.45, BONE, 0.073),
        ] {
            m.beam(
                pos(-w + 0.16, y, s * d),
                pos(w - 0.16, y, s * d),
                wid,
                0.061,
                col,
                1.,
            );
        }
        m.glow(
            pos(-w + 0.21, h.y - 0.21, s * (d + 0.035)),
            pos(w - 0.21, h.y - 0.21, s * (d + 0.035)),
            0.076,
            if turns { RAIN } else { accent(side) },
        );
        if !turns {
            // Broken arrows at the two blind ticket-hall exits.
            for sign in [-1., 1.] {
                for j in 0..3 {
                    let x = sign * (w - 0.39 - j as f32 * 0.46);
                    let p = pos(x, 0., s * (d + 0.082));
                    for sy in [-1., 1.] {
                        m.beam(
                            p,
                            p + pos(-sign * 0.32, 0.45 * sy, 0.),
                            0.107,
                            0.05,
                            if j == 0 { MILK } else { AMBER },
                            1.6,
                        );
                    }
                }
            }
        }
    }
    m
}

pub fn tile(t: Tile) -> Model {
    if t.grade != Vec3::ZERO {
        return inclined(t);
    }
    if t.kind == Kind::Canopy && t.at.y > 8. {
        return signal(t.at.x.signum());
    }
    if t.half.y < 0.25 {
        return platform(t);
    }
    if (t.kind == Kind::Cover || t.kind == Kind::Pillar) && t.at.z.abs() < 25. {
        return screen(t);
    }
    let h = t.half;
    if t.kind == Kind::Deck {
        let mut m = Model::default();
        m.hull(
            Vec3::ZERO,
            2. * h - v(0.033, 0., 0.033),
            0.058,
            1.,
            Vec3::ZERO,
            CARBON,
        );
        let y = h.y;
        let east = t.at.x.signum();
        let south = t.at.z.signum();
        let inner = t.at.x.abs() < 5.;
        for i in -2i32..=2 {
            for j in -2i32..=2 {
                let wet = match (i * 17 + j * 2 + t.at.z as i32).rem_euclid(5) {
                    0 => 0x465052,
                    1 => 0x414c4e,
                    _ => 0x475255,
                };
                let x = i as f32 * 1.187;
                let z = j as f32 * 1.187;
                m.panel(v(x, y, z), v(1.173, 0.037, 1.173), wet);
                if (i + j * 3).rem_euclid(5) == 0 {
                    for c in [-1., 1.] {
                        m.panel(
                            v(x + 0.51 * c, y + 0.019, z - 0.46),
                            v(0.069, 0.009, 0.043),
                            NICKEL,
                        );
                    }
                }
            }
        }
        for (u, w, c) in if inner {
            [
                (-2.19, 0.083, AZURE),
                (-2.36, 0.041, RAIN),
                (2.65, 0.026, NICKEL),
            ]
        } else {
            [
                (1.26, 0.125, BRASS),
                (1.52, 0.066, MILK),
                (-2.47, 0.016, NICKEL),
            ]
        } {
            m.beam(
                v(east * u, y + 0.026, -2.96),
                v(east * u, y + 0.026, 2.96),
                w,
                0.012,
                c,
                1.24,
            );
        }
        if inner && t.at.z.abs() < 5. {
            for radius in [2.84, 3.02, 3.16] {
                for i in 0..16 {
                    let point = |u: usize| {
                        let a = 0.019 + u as f32 * 1.53 / 16.;
                        v(
                            east * (a.cos() * radius - 3.),
                            y + 0.032,
                            south * (a.sin() * radius - 3.),
                        )
                    };
                    m.beam(
                        point(i),
                        point(i + 1),
                        if radius == 3.02 { 0.089 } else { 0.023 },
                        0.014,
                        AMBER,
                        1.54,
                    );
                }
            }
        }
        if t.at.z.abs() > 22. {
            for i in 0..10 {
                m.panel(
                    v(-2.7 + i as f32 * 0.6, y + 0.025, -2.45 * south),
                    v(0.34, 0.012, 0.148),
                    accent(usize::from(south < 0.)),
                );
            }
        }
        return m;
    }
    if t.kind == Kind::Rail && t.at.x.abs() > 18. {
        let mut m = screen(t);
        let s = -t.at.x.signum();
        if t.at.y > 5. {
            m.panel(v(s * 0.607, 0.17, 0.), v(0.13, 2.18, 5.48), CARBON);
            for z in -5..=5 {
                let wet = z as f32 * 0.47;
                m.beam(
                    v(s * 0.701, -0.8, wet),
                    v(s * 0.701, 1.19, wet),
                    0.092,
                    0.046,
                    NICKEL,
                    1.,
                );
                m.glow(
                    v(s * 0.704, -0.61, wet + 0.11),
                    v(s * 0.704, 1.03, wet + 0.11),
                    0.024,
                    BRASS,
                );
            }
        }
        return m;
    }
    art::tile(t)
}

fn mast(m: &mut Model, at: Vec3, w: f32, high: f32, seed: i32) {
    let mid = at + v(0., (high - 7.) * 0.5, 0.);
    m.hull(
        mid,
        v(w, high + 7., w * 0.87),
        0.46,
        0.987,
        Vec3::ZERO,
        if seed % 2 == 0 { 0x273744 } else { 0x394047 },
    );
    let cap = at + Vec3::Y * high;
    m.panel(cap + Vec3::Y * 0.47, v(w * 0.74, 1.26, w * 0.72), CARBON);
    let s = -at.x.signum();
    let face = |y, z| at + v(s * (w * 0.51), y, z);
    for n in 0..(high / 1.92) as i32 {
        let y = n as f32 * 1.92 + 0.62;
        let z0 = -w * 0.37;
        m.beam(face(y, z0), face(y, -z0), 0.61, 0.06, CARBON, 1.);
        for j in -2..=2 {
            let p = (n * 79 + seed * 31 + j * 17).rem_euclid(23);
            let col = if p < 9 { RAIN } else { MILK };
            if p < 13 {
                let z = j as f32 * w * 0.143;
                m.beam(
                    face(y, z - w * 0.052) + Vec3::X * s * 0.044,
                    face(y, z + w * 0.052) + Vec3::X * s * 0.044,
                    0.27,
                    0.062,
                    col,
                    if p < 3 { 1.65 } else { 0.58 },
                );
            }
        }
    }
    m.panel(
        cap + v(s * w * 0.23, 1.4, 1.04),
        v(w * 0.17, 2.83, w * 0.24),
        PIER,
    );
    m.bar(cap, cap + Vec3::Y * 4.45, 0.075, NICKEL);
    m.glow(cap + Vec3::Y * 4.21, cap + Vec3::Y * 4.54, 0.11, 0xff5a32);
}
pub fn exchange() -> Model {
    let mut m = Model::default();
    for side in [-1., 1.] {
        for i in -6i32..=6 {
            let j = (i * 39 + side as i32 * 17).rem_euclid(13);
            let x = side * (37. + (j % 4) as f32 * 3.46);
            let z = i as f32 * 9.31;
            mast(&mut m, v(x, 0., z), 7.77, 21. + j as f32 * 2.7, i);
        }
        for i in -3i32..=3 {
            if i == 0 || (i == -1 && side < 0.) {
                continue;
            }
            let j = (i * 5 + side as i32 * 3).rem_euclid(9);
            mast(
                &mut m,
                v(i as f32 * 11.97, 0., side * (51. + j as f32 * 2.48)),
                9.55,
                16. + j as f32 * 3.2,
                i,
            );
        }
        // Open-sided station shell: paired arches and the bare tram
        // conduits recede along the high line, clear of every grapple slot.
        for i in -4..=4 {
            let z = i as f32 * 7.87;
            let p = |x, y| v(side * x, y, z);
            m.hull(
                p(21.4, 3.8),
                v(2.42, 18.13, 1.95),
                0.29,
                0.82,
                Vec3::ZERO,
                PIER,
            );
            for offset in [-0.71, 0.71] {
                let a = p(21.4, 11.83) + Vec3::Z * offset;
                let b = p(17.6, 16.71) + Vec3::Z * offset;
                let c = p(8.71, 19.04) + Vec3::Z * offset;
                m.beam(a, b, 0.59, 0.51, NICKEL, 1.);
                m.beam(b, c, 0.59, 0.4, PIER, 1.);
                m.beam(a, c, 0.27, 0.26, CARBON, 1.);
                m.bar(p(20.21, 2.2) + Vec3::Z * offset, a, 0.23, AZURE);
            }
            m.beam(p(19.98, 7.61), p(19.98, 11.61), 0.12, 0.1, AMBER, 2.63);
            m.beam(p(10.1, 17.75), p(15.25, 15.1), 0.12, 0.12, MILK, 2.7);
        }
        for (x, y, width, ink) in [
            (21., 10.14, 1.5, PIER),
            (21., 11.43, 0.25, NICKEL),
            (17.5, 16.71, 0.62, BRASS),
            (8.7, 19.04, 0.36, PIER),
        ] {
            m.beam(
                v(side * x, y, -43.),
                v(side * x, y, 43.),
                width,
                width * 0.87,
                ink,
                1.,
            );
        }
        // Abandoned cars outside the high-side glass.
        for i in -2..=2 {
            let z = i as f32 * 9.27;
            m.hull(
                v(side * 21.13, 11.84, z),
                v(2.26, 2.19, 8.91),
                0.24,
                0.93,
                Vec3::ZERO,
                AZURE,
            );
            m.panel(v(side * 19.97, 11.84, z), v(0.05, 0.936, 8.29), CARBON);
            for j in -4..=4 {
                let dz = z + j as f32 * 0.89;
                m.panel(v(side * 19.89, 11.84, dz), v(0.09, 1.06, 0.072), NICKEL);
            }
            m.glow(
                v(side * 19.84, 11.22, z - 4.17),
                v(side * 19.84, 11.22, z + 4.17),
                0.084,
                AMBER,
            );
        }
        for z in [-34., 34.] {
            let a = v(22.1 * side, 10.7, z);
            let b = v(10.16 * side, 14.03, z);
            let c = v(0., 14.03, z);
            m.beam(a, b, 0.83, 0.94, PIER, 1.);
            m.beam(b, c, 0.85, 0.94, PIER, 1.);
            for u in [0.6, 1.94] {
                m.bar(b + Vec3::Y * u, c + Vec3::Y * u, 0.176, CARBON);
            }
            m.glow(b - Vec3::Y * 0.55, c - Vec3::Y * 0.55, 0.129, MILK);
        }
    }
    m
}
