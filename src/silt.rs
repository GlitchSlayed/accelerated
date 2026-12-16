//! Siltglass / northern settling pans. Salt seams stay attached to the
//! collision tiles. Every object outside the walls is background scenery.
use crate::{art, geo::*};
use accelerated::arena::{Kind, Tile};
use bevy::prelude::*;
use std::f32::consts::TAU;
const CHALK: u32 = 0xd6cda8;
const SALT: u32 = 0xe4e0d0;
const ROSE: u32 = 0x8587b2;
const LILAC: u32 = 0xaf9edf;
const TIDEWAY: u32 = 0x223139;
const GLASS: u32 = 0x47627c;
const WET: u32 = 0x26333e;
const OLIVE: u32 = 0x666f68;
const SUN: u32 = 0xd68a35;

pub fn tile(t: Tile) -> Model {
    let h = t.half;
    let mut m = Model::default();
    if t.grade != Vec3::ZERO {
        let s = t.grade.z.signum();
        let p = |x, z| v(x, z * t.grade.z, z);
        let a = p(-h.x, -h.z * s);
        let b = p(h.x, -h.z * s);
        let c = p(h.x, h.z * s);
        let d = p(-h.x, h.z * s);
        let floor = -2. * Vec3::Y * h.y;
        let inside = Vec3::NEG_Y * h.y * 0.6;
        let ramp = t.kind == Kind::Canopy;
        m.skin(&[a, b, c, d], inside, if ramp { 0x908b93 } else { WET }, 1.);
        for pts in [
            &[a, b, c + floor, d + floor][..],
            &[c, d, d + floor, c + floor],
            &[a, d, d + floor],
            &[b, c, c + floor],
        ] {
            m.skin(pts, inside, OLIVE, 1.);
        }
        for side in [-1., 1.] {
            let x = side * (h.x - 0.15);
            let z = h.z - 0.12;
            let ink = if ramp { LILAC } else { CHALK };
            m.beam(p(x, -z), p(x, z), 0.11, 0.028, ink, 1.06);
            for n in -4..=4 {
                let z = n as f32 * 0.54;
                m.beam(
                    p(x - side * 0.06, z),
                    p(x - side * 0.27, z),
                    0.038,
                    0.022,
                    ROSE,
                    1.,
                );
            }
        }
        // Repeated fluting follows the grade rather than floating in space.
        for j in -8..=8 {
            let x = (h.x - 0.39) * j as f32 / 8.;
            m.beam(
                p(x, -h.z + 0.24),
                p(x, h.z - 0.24),
                0.011,
                0.014,
                if j % 4 == 0 { GLASS } else { TIDEWAY },
                1.,
            );
        }
        for z in [-h.z + 0.14, h.z - 0.14] {
            let ink = if z * s < 0. { SALT } else { CHALK };
            m.beam(p(-h.x + 0.16, z), p(h.x - 0.16, z), 0.16, 0.029, ink, 1.08);
        }
        return m;
    }
    if t.kind == Kind::Deck {
        let lip = t.at.x.abs() > 12.;
        let island = t.at.z.abs() < 6. && !lip;
        let side = usize::from(t.at.z < 0.);
        let stone = if lip {
            0xb09f83
        } else if island {
            0x869096
        } else {
            0x858883
        };
        m.hull(
            Vec3::ZERO,
            h * 2. - v(0.018, 0., 0.018),
            0.058,
            1.,
            Vec3::ZERO,
            stone,
        );
        for x in [-2.81, 2.81] {
            m.panel(v(x, h.y, 0.), v(0.026, 0.025, 5.98), TIDEWAY);
            for z in [-2.66, -1.39, 0., 1.39, 2.66] {
                m.panel(v(x, h.y + 0.018, z), v(0.14, 0.012, 0.064), OLIVE);
            }
        }
        for j in -2..=2 {
            m.panel(
                v(0., h.y, j as f32 * 1.18 + 0.546),
                v(5.96, 0.013, 0.011),
                OLIVE,
            );
        }
        if lip {
            let x = -t.at.x.signum() * 2.47;
            m.panel(v(x, h.y, 0.), v(0.172, 0.019, 5.98), SALT);
            m.panel(v(x * 0.9, h.y, 0.), v(0.067, 0.019, 5.98), TIDEWAY);
            for i in -3..=3 {
                m.panel(
                    v(x * 0.71, h.y, i as f32 * 0.83),
                    v(0.74, 0.026, 0.118),
                    0x977849,
                );
            }
        }
        if island {
            let start = TAU
                * 0.25
                * match (t.at.x > 0., t.at.z > 0.) {
                    (true, false) => 0.,
                    (false, false) => 1.,
                    (false, true) => 2.,
                    (true, true) => 3.,
                };
            if t.at.x.abs() < 6. {
                for (r, w, c) in [
                    (2.1, 0.066, SALT),
                    (2.27, 0.09, SUN),
                    (3.4, 0.104, SALT),
                    (3.57, 0.032, TIDEWAY),
                ] {
                    m.arc(
                        v(-t.at.x, h.y + 0.006, -t.at.z),
                        Vec3::Y,
                        r,
                        w,
                        0.013,
                        [start + 0.011, start + TAU * 0.25 - 0.011],
                        18,
                        c,
                        1.,
                    );
                }
            }
        }
        if !lip && t.at.z.abs() >= 18. {
            let c = accent(side);
            m.panel(v(0., h.y, -t.at.z.signum() * 2.73), v(5.94, 0.031, 0.11), c);
            if t.at.x.abs() < 6. {
                m.beam(
                    v(-t.at.x, h.y * 1.02, -2.98),
                    v(-t.at.x, h.y * 1.02, 2.98),
                    0.13,
                    0.025,
                    c,
                    1.31,
                );
            }
        }
        return m;
    }

    if t.kind == Kind::Rail {
        let mut rail = art::tile(t);
        if t.at.y > 5. {
            let side = t.at.x.abs() > 17.9;
            let n = if side {
                -Vec3::X * t.at.x.signum()
            } else {
                -Vec3::Z * t.at.z.signum()
            };
            let cross = n.cross(Vec3::Y);
            let sw = h.dot(cross.abs());
            let front = n * h.dot(n.abs());
            for (y, height, c) in [
                (1.46, 1.11, CHALK),
                (0.79, 0.13, LILAC),
                (2.14, 0.18, TIDEWAY),
            ] {
                rail.beam(
                    front - cross * (sw - 0.024) + Vec3::Y * y,
                    front + cross * (sw - 0.024) + Vec3::Y * y,
                    0.092,
                    height,
                    c,
                    1.,
                );
            }
            for j in -2..=2 {
                let p = front + n * 0.05 + cross * j as f32 * 1.11;
                rail.beam(
                    p + Vec3::Y * 1.08,
                    p + Vec3::Y * 1.86,
                    0.041,
                    0.055,
                    OLIVE,
                    1.,
                );
            }
        }
        return rail;
    }
    if t.at.z.abs() > 25. {
        return art::tile(t);
    }
    let side = usize::from(t.at.z < 0.);
    if t.kind == Kind::Pillar && h.x < 0.4 {
        // Frosted ceramic fins. Vertical louvers and mineral tide levels
        // describe a continuous, opaque wall rather than a see-through pane.
        m.hull(Vec3::ZERO, h * 2., 0.075, 1., Vec3::ZERO, GLASS);
        for s in [-1., 1.] {
            let p = |y, z| v(h.x * s, y, z);
            for j in -7..=7 {
                let z = j as f32 * 0.456;
                let mat = match (j + 7) % 4 {
                    0 => 0x5d6588,
                    1 => 0x70729b,
                    2 => 0x767fad,
                    _ => 0x717f9a,
                };
                m.panel(p(0., z), v(0.054, h.y * 1.85, 0.449), mat);
                m.panel(p(0., z - 0.209), v(0.127, h.y * 1.87, 0.033), TIDEWAY);
            }
            for y in [-1.73, 1.19, 1.54, 2.21] {
                m.panel(p(y, 0.), v(0.185, 0.13, h.z * 1.995), TIDEWAY);
            }
            for j in -5..=5 {
                let y = 0.175 * j as f32;
                let center = p(y, 0.) + Vec3::X * (s * 0.038);
                let half = Vec3::Z * (if j % 5 == 0 { 1.51 } else { 0.613 });
                m.beam(center - half, center + half, 0.021, 0.033, SALT, 1.);
            }
            m.beam(
                p(1.33, -3.51) + Vec3::X * s * 0.057,
                p(1.33, 3.51) + Vec3::X * s * 0.057,
                0.021,
                0.04,
                LILAC,
                2.3,
            );
        }
        return m;
    }
    m.hull(
        Vec3::ZERO,
        h * 2.,
        0.058,
        1.,
        Vec3::ZERO,
        if t.kind == Kind::Pillar {
            TIDEWAY
        } else {
            0x989584
        },
    );
    for sign in [-1., 1.] {
        let p = |x, y| v(x, y, sign * h.z);
        m.panel(
            p(h.x * 0.73, h.y * 0.06),
            v(0.104, 1.75 * h.y, 0.046),
            OLIVE,
        );
        m.panel(
            p(-h.x * 0.73, h.y * 0.06),
            v(0.104, 1.75 * h.y, 0.046),
            OLIVE,
        );
        m.panel(p(0., h.y * 0.66), v(h.x * 1.96, 0.228, 0.092), CHALK);
        m.panel(p(0., h.y * 0.84), v(h.x * 1.98, 0.097, 0.065), accent(side));
        let outward = t.at.x.signum();
        for k in -1..=1 {
            let x = (k as f32 * 0.36 + 0.072) * h.x * outward;
            let inset = Vec3::Z * 0.033 * sign;
            let a = p(x - 0.175 * h.x * outward, -0.321) + inset;
            let b = p(x, 0.042) + inset;
            let c = p(x - 0.175 * h.x * outward, 0.405) + inset;
            m.beam(a, b, 0.071, 0.13, TIDEWAY, 1.);
            m.beam(b, c, 0.071, 0.13, TIDEWAY, 1.);
        }
        let x = h.x * sign;
        for n in -2..=2 {
            let z = n as f32 * h.z * 0.414;
            m.panel(
                v(x, 0., z),
                v(0.037, h.y * 1.95, h.z * 0.245),
                if n == 0 { ROSE } else { OLIVE },
            );
            m.panel(v(x, h.y * 0.71, z), v(0.081, 0.096, h.z * 0.374), SALT);
        }
    }
    m
}
/// Stacked wetworks towers. The rim channels run off to a lower basin rather
/// than cutting across gameplay space. All galleries stay outside the walls.
fn tower(m: &mut Model, at: Vec3, r: f32, height: f32) {
    let y = Vec3::Y;
    let crown = at + y * height;
    let disk = |m: &mut Model, lift, rad, w, h, c| {
        m.arc(crown + y * lift, y, rad, w, h, [0., TAU], 52, c, 1.)
    };
    m.loft(
        at,
        &[
            [-7., r * 0.74, r * 0.74, 0.],
            [height * 0.39, r * 0.45, r * 0.45, 0.],
            [height - 5., r * 0.44, r * 0.44, 0.],
            [height - 1.4, r * 0.76, r * 0.76, 0.],
            [height - 1., r * 0.82, r * 0.82, 0.],
        ],
        0.94,
        0x8c8b82,
    );
    for (d, a, b, c, ink) in [
        (-1.4, 0.776, 0.25, 1.25, TIDEWAY),
        (-0.63, 0.92, 0.29, 0.83, CHALK),
        (0., 0.92, 0.16, 0.62, 0xb1a88d),
        (0.45, 0.927, 0.136, 0.306, LILAC),
        (0.71, 0.923, 0.168, 0.222, OLIVE),
        (1.07, 0.785, 0.083, 0.78, SALT),
        (1.55, 0.793, 0.104, 0.13, TIDEWAY),
    ] {
        disk(m, d, a * r, b * r, c, ink);
    }
    m.arc(
        crown + y * 0.57,
        y,
        0.998 * r,
        0.044,
        0.148,
        [0., TAU],
        50,
        0xa58eff,
        3.8,
    );
    for n in 0..18 {
        let a = n as f32 * TAU / 18.;
        let radial = v(a.sin(), 0., a.cos());
        let p = crown + radial * r;
        m.beam(
            crown + radial * r * 0.45 - y * 5.28,
            p - y * 1.08,
            0.252,
            0.559,
            OLIVE,
            1.,
        );
        m.beam(p - y, p + y * 0.704, 0.159, 0.198, CHALK, 1.);
        if n % 3 == 1 {
            let a = p + y * 0.8;
            m.beam(a, a + y * 2.2, 0.162, 0.19, TIDEWAY, 1.);
            m.beam(a + y * 2.24, a + y * 2.68, 0.173, 0.151, SUN, 1.72);
        }
    }
    for n in 0..8 {
        let a = n as f32 * TAU / 8.;
        let radial = v(a.sin(), 0., a.cos());
        m.beam(
            at + radial * r * 0.463,
            crown + radial * r * 0.463 - y * 3.87,
            0.32,
            0.389,
            if n % 2 == 1 { 0x565e64 } else { ROSE },
            1.,
        );
    }
}

pub fn coast() -> Model {
    let mut m = Model::default();
    for s in [-1., 1.] {
        for n in -2..=2 {
            let x = 32.5 * s;
            let z = 17.2 * n as f32 + 3.1 * s;
            let top = if n == 0 {
                19.3
            } else if n % 2 == 0 {
                14.1
            } else {
                25.7
            };
            tower(&mut m, v(x, 0., z), if n == 0 { 7.41 } else { 5.84 }, top);
        }
        let x = s * 24.8;
        m.panel(v(x, 10.54, 0.), v(2.6, 1.09, 103.), 0x928a7e);
        for i in -4..=4 {
            let n = 12. * i as f32;
            m.panel(v(x, 1.1, n), v(1.13, 17.84, 1.22), 0x9b9383);
            m.panel(v(x, 9.6, n), v(1.74, 0.73, 2.35), OLIVE);
            for k in -3..=3 {
                m.panel(
                    v(x - s * 1.27, 11.52, n + 1.73 * k as f32),
                    v(0.078, 1.07, 0.071),
                    TIDEWAY,
                );
            }
        }
        for y in [11.44, 11.96] {
            m.panel(v(x - s * 1.27, y, 0.), v(0.061, 0.064, 103.), TIDEWAY);
        }
        for i in [-1., 1.] {
            let at = v(i * 17.75, 0., s * 48.3);
            tower(&mut m, at, 9., if i * s > 0. { 19. } else { 25. });
            // The pylons lean inward in pairs. The silhouette frames a
            // bright opening beyond the goal instead of hiding it.
            let bottom = v(i * 9., -7.5, s * 39.6);
            let top = v(i * 6.13, 20.81, s * 39.6);
            m.beam(bottom, top, 1.45, 1.02, CHALK, 1.);
            m.beam(top, top + Vec3::Y * 4.4, 0.121, 0.145, TIDEWAY, 1.);
            for j in 0..6 {
                let end = v(i * (9.2 + 1.93 * j as f32), 12.7, s * 39.6);
                m.bar(top - Vec3::Y * (j as f32 * 0.68), end, 0.049, TIDEWAY);
            }
        }
        m.panel(v(0., 12.18, s * 39.6), v(53., 1.09, 1.66), CHALK);
        m.panel(v(0., 11.58, s * 39.6), v(53., 0.2, 1.47), TIDEWAY);
    }
    m
}
