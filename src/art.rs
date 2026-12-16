//! Original model kit. No downloaded resources: all silhouettes are built here.
use crate::geo::*;
use accelerated::arena::{Kind, Tile};
use accelerated::equipment::Suit;
use accelerated::sim::Rig;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub use crate::foundry::{runner as suit, stride as leg};

pub fn core() -> Model {
    let mut m = Model::default();
    m.orb(Vec3::ZERO, 0.272, 7, GOLD, 5.);
    for a in [0., TAU / 3., 2. * TAU / 3.] {
        let n = v(f32::cos(a), 0.23, f32::sin(a)).normalize();
        m.arc(
            Vec3::ZERO,
            n,
            0.333,
            0.109,
            0.104,
            [0.42, PI - 0.08],
            9,
            INK,
            1.,
        );
        m.arc(
            Vec3::ZERO,
            n,
            0.389,
            0.019,
            0.049,
            [0.55, PI - 0.23],
            9,
            BONE,
            3.,
        );
        m.arc(
            Vec3::ZERO,
            n,
            0.336,
            0.063,
            0.092,
            [PI + 0.28, TAU - 0.08],
            9,
            0xe87919,
            1.,
        );
    }
    for s in [-1., 1.] {
        m.ring(Vec3::Y * 0.31 * s, Vec3::Y, 0.125, 0.048, STEEL, 1.);
        m.ring(Vec3::Y * 0.329 * s, Vec3::Y, 0.091, 0.026, GOLD, 5.);
    }
    m
}

// Render assets are independent of the sport simulation.
pub fn gear(rig: Rig, side: usize) -> Model {
    if rig == Rig::Pulse {
        return crate::pulse::bell(side);
    }
    if rig.emitter() || rig == Rig::Nocturne {
        return crate::finish::instrument(side, rig);
    }
    let mut m = Model::default();
    let c = accent(side);
    m.beam(v(0., -0.27, 0.), v(0., 0.45, 0.), 0.074, 0.07, BLACK, 1.);
    for i in -3..=4 {
        let p = i as f32 * 0.059;
        m.panel(
            v(0., p, 0.),
            v(0.086, 0.045, 0.086),
            if i == 4 { shell(side) } else { SLATE },
        );
    }
    m.panel(v(0., -0.269, 0.), v(0.137, 0.08, 0.14), STEEL);
    match rig {
        Rig::Shear => {
            // One offset segmented crescent and its moving inner track.
            let p = v(0., 0.731, 0.128);
            m.hull(
                v(0., 0.3, -0.04),
                v(0.125, 0.19, 0.242),
                0.5,
                1.17,
                v(0., 0., -0.086),
                shell(side),
            );
            m.arc(
                p,
                Vec3::X,
                0.439,
                0.076,
                0.062,
                [-1.43, 1.238],
                18,
                SLATE,
                1.,
            );
            m.arc(p, Vec3::X, 0.398, 0.024, 0.046, [-1.14, 1.172], 18, c, 4.);
            for k in 0..7 {
                let a = k as f32 * 0.345 - 1.2;
                m.arc(
                    p,
                    Vec3::X,
                    0.514,
                    0.112,
                    0.076,
                    [a, a + 0.315],
                    3,
                    if k % 2 == 0 { STEEL } else { BONE },
                    1.,
                );
            }
            m.arc(p, Vec3::X, 0.579, 0.036, 0.035, [-1.22, 1.34], 26, c, 7.);
            m.beam(v(0., 0.31, 0.), v(0., 0.5, 0.114), 0.098, 0.1, BLACK, 1.);
            m.ring(v(0., 0.353, -0.081), Vec3::X, 0.094, 0.04, GOLD, 3.);
        }
        _ => unreachable!(),
    }
    crate::finish::shear_detail(&mut m);
    m
}

// Extra sleeve past the crook of the elbow covers the widest sprint view.
pub const SLEEVE_END: [f32; 4] = [1.82, 0.114, 0.121, 0.64];
pub const SLEEVE_ROT: f32 = FRAC_PI_2 + 0.193;

pub fn fist(s: f32) -> Model {
    let mut m = Model::default();
    let p = |x: f32, y, z| v(x * s, y, z);
    m.contour(v(0., 0., 0.009), v(0.121, 0.14, 0.134), 0x1a2227);
    m.plate(
        &[
            p(0.059, 0.068, -0.02),
            p(0.066, 0.039, -0.063),
            p(0.071, -0.052, -0.041),
            p(0.05, -0.058, 0.064),
            p(0.053, 0.053, 0.075),
        ],
        p(-0.034, 0., 0.),
        0x454c47,
    );
    // Each digit has its own taper and a few rolled seams around articulated
    // knuckles. The full glove is only used by the local camera.
    let digit = |m: &mut Model, a: Vec3, b: Vec3, r: f32, color: u32| {
        let axis = b - a;
        let mut pad = Model::default();
        let h = axis.length();
        pad.loft(
            Vec3::ZERO,
            &[
                [-0.57 * r, 0.61 * r, 0.67 * r, 0.],
                [-0.20 * r, 0.90 * r, 0.89 * r, 0.],
                [0., r, r, 0.],
                [h * 0.43, r * 0.97, r, 0.],
                [h, r * 0.88, r * 0.91, 0.],
                [h + r * 0.3, r * 0.79, r * 0.82, 0.],
                [h + r * 0.61, r * 0.57, r * 0.62, 0.],
            ],
            0.75,
            color,
        );
        m.add(
            pad,
            a,
            Quat::from_rotation_arc(Vec3::Y, axis.normalize()),
            Vec3::ONE,
        );
    };
    for i in 0..4 {
        let t = i as f32;
        let y = 0.05 - 0.034 * t;
        let r = if i == 3 { 0.0155 } else { 0.0178 };
        let base = p(0.061, y, 0.032);
        let knuckle = p(0.057, y, -0.033 + t * 0.004);
        let mid = p(0.011, y + 0.002, -0.075 + t * 0.004);
        let tip = p(-0.047, y - 0.002, -0.06 + t * 0.004);
        let end = p(-0.056, y - 0.003, -0.017 + t * 0.002);
        digit(&mut m, base, knuckle, r, 0x313a38);
        digit(&mut m, knuckle, mid, r, 0x253034);
        digit(&mut m, mid, tip, r, 0x262d2e);
        digit(&mut m, tip, end, r, 0x172021);
        m.orb(knuckle, r * 1.1, 8, 0x3b484c, 1.);
        let a = knuckle + p(0.014, 0., -0.009);
        let b = mid + p(0.009, 0., -0.012);
        digit(&mut m, a, b, 0.0118, 0x57605c);
        let seam = p(0.004, 0., -0.012);
        let edge = p(0., 0., 0.016);
        m.bar(
            a.lerp(b, 0.23) + seam,
            a.lerp(b, 0.78) + seam,
            0.003,
            0x89938b,
        );
        digit(&mut m, tip + edge, end, 0.015, 0x2e3535);
        m.arc(
            tip + edge,
            (end - tip).normalize(),
            r * 0.939,
            0.004,
            0.004,
            [0., TAU],
            22,
            0x434d48,
            1.,
        );
        m.arc(
            tip,
            (tip - mid).normalize(),
            r * 0.96,
            0.004,
            0.004,
            [0., TAU],
            22,
            0x39413e,
            1.,
        );
    }
    let pad = p(-0.052, -0.012, 0.041);
    let joint = p(-0.067, 0.038, 0.002);
    let bend = p(-0.067, 0.058, -0.041);
    let end = p(-0.035, 0.058, -0.066);
    digit(&mut m, pad, joint, 0.035, 0x222c2e);
    digit(&mut m, joint, bend, 0.024, 0x293331);
    digit(&mut m, bend, end, 0.021, 0x48524d);
    let outside = p(-0.016, 0., 0.);
    digit(&mut m, joint + outside, bend + outside, 0.013, 0x53605a);
    for t in [0.35, 0.55, 0.75] {
        m.arc(
            pad.lerp(joint, t),
            (joint - pad).normalize(),
            0.034,
            0.004,
            0.004,
            [0., TAU],
            26,
            0x394642,
            1.,
        );
    }
    m.arc(
        bend,
        (end - bend).normalize(),
        0.021,
        0.003,
        0.007,
        [0., TAU],
        28,
        0x101c21,
        1.,
    );
    // An articulated back-of-hand shell split by three shallow folds.
    // The closing seam follows the thumb instead of cutting across the palm.
    let top = |x: f32, y: f32| p(x, y, 0.081 - (x * 0.39).abs());
    m.plate(
        &[
            top(-0.037, -0.044),
            top(-0.032, 0.041),
            top(0.011, 0.063),
            top(0.054, 0.042),
            top(0.055, -0.034),
            top(0.032, -0.058),
        ],
        v(0., 0., -0.038),
        0x222d30,
    );
    for j in 0..3 {
        let y = j as f32 * 0.029 - 0.032;
        let at = |x, offset| top(x, y + offset) + Vec3::Z * 0.008;
        m.plate(
            &[
                at(-0.027, -0.008),
                at(-0.015, 0.012),
                at(0.04, 0.009),
                at(0.046, -0.009),
                at(0.007, -0.014),
            ],
            -Vec3::Z * 0.016,
            0x606760,
        );
        m.bar(
            at(-0.011, -0.001),
            at(0.026, 0.001),
            0.0026,
            if j == 0 { 0xb48748 } else { 0x1a2425 },
        );
    }
    for i in 0..5 {
        let a = i as f32 * 0.015 - 0.033;
        m.bar(top(-0.031, a), top(-0.032, a + 0.009), 0.0024, 0xada28a);
    }

    m
}

pub fn gauntlet(s: f32) -> Model {
    glove(s, 0, Suit::default())
}
pub fn glove(s: f32, side: usize, kit: Suit) -> Model {
    let mut m = Model::default();
    let glow = signal(side, kit);
    let paint = if side == 0 { 0x285d64 } else { 0x78352d };
    let axes = |x: f32, y: f32, z: f32| v(x * s, y, z);
    let mut fore = Model::default();
    fore.loft(
        Vec3::ZERO,
        &[
            [0.036, 0.052, 0.061, 0.],
            [0.086, 0.064, 0.069, 0.],
            [0.121, 0.071, 0.076, 0.012],
            [0.23, 0.089, 0.091, 0.017],
            [0.345, 0.096, 0.103, 0.031],
            [0.48, 0.083, 0.094, 0.043],
            [0.59, 0.081, 0.093, 0.122],
            [0.68, 0.083, 0.094, 0.221],
            [0.77, 0.098, 0.106, 0.327],
            [0.924, 0.116, 0.122, 0.444],
            [1.224, 0.114, 0.121, 0.453],
            SLEEVE_END,
        ],
        0.76,
        0x223037,
    );
    m.add(
        fore,
        Vec3::ZERO,
        Quat::from_rotation_x(SLEEVE_ROT),
        Vec3::ONE,
    );
    for i in 0..5 {
        let z = 0.06 + i as f32 * 0.014;
        m.arc(
            v(0., -z * 0.246, z),
            v(0., -0.29, 1.),
            0.064 + z * 0.065,
            0.0073,
            0.011,
            [0., TAU],
            22,
            if i == 2 { paint } else { 0x363f42 },
            1.,
        );
    }
    let p = axes;
    m.plate(
        &[
            p(-0.06, 0.046, 0.119),
            p(0.033, 0.052, 0.102),
            p(0.073, 0.018, 0.156),
            p(0.094, -0.038, 0.336),
            p(0.055, -0.043, 0.381),
            p(-0.061, -0.022, 0.306),
        ],
        v(0., -0.064, 0.),
        paint,
    );
    m.filament(
        &[
            p(-0.041, 0.051, 0.127),
            p(-0.064, 0.031, 0.192),
            p(-0.062, -0.016, 0.305),
        ],
        0.007,
        trim(kit),
        1.,
    );
    m.filament(
        &[
            p(0.043, 0.05, 0.119),
            p(0.073, 0.013, 0.202),
            p(0.079, -0.029, 0.316),
        ],
        0.011,
        INK,
        1.,
    );
    for i in 0..5 {
        let offset = i as f32 * 0.024;
        let a = p(-0.038, 0.049 - offset * 0.33, 0.136 + offset);
        let b = p(0.029, 0.046 - offset * 0.33, 0.148 + offset);
        m.beam(
            a,
            b,
            0.012,
            0.005,
            if i < 3 { glow } else { BLACK },
            if i < 3 { 2.8 } else { 0.9 },
        );
    }
    // A soft cuff bridges the two rigid pieces as the knuckles turn.
    m.orb(v(0., -0.011, 0.049), 0.062, 14, 0x222d30, 1.);
    for j in 0..3 {
        let z = 0.244 + j as f32 * 0.03;
        m.arc(
            v(0., -0.29 * z, z),
            v(0., -0.29, 1.),
            0.096 + (z - 0.25) * 0.15,
            0.008,
            0.004,
            [0., TAU],
            38,
            0x1a2527,
            1.,
        );
    }
    // A wide, close-fitting cuff narrows toward the glove. The check tabs
    // use the same ochre and brushed alloy as the station's transit plates.
    for side in [-1., 1.] {
        let q = |x: f32, y, z| v(x * side, y, z);
        m.plate(
            &[
                q(0.054, 0.048, 0.099),
                q(0.079, 0.017, 0.117),
                q(0.112, -0.063, 0.26),
                q(0.097, -0.076, 0.374),
                q(0.048, -0.025, 0.319),
                q(0.054, 0.031, 0.168),
            ],
            q(-0.027, -0.026, 0.),
            0x47534f,
        );
        m.filament(
            &[
                q(0.068, 0.041, 0.129),
                q(0.09, 0.009, 0.204),
                q(0.103, -0.049, 0.298),
            ],
            0.006,
            0x7c887f,
            1.,
        );
        for k in 0..3 {
            let u = k as f32 * 0.019;
            m.bar(
                q(0.09, -0.001 - u * 0.27, 0.19 + u),
                q(0.095, -0.023 - u * 0.27, 0.199 + u),
                0.005,
                if k == 0 { 0xd49538 } else { INK },
            );
        }
    }
    let case = p(-0.026, 0.041, 0.168);
    m.plate(
        &[
            case + p(-0.034, 0., -0.041),
            case + p(0.028, 0., -0.043),
            case + p(0.034, -0.036, 0.052),
            case + p(-0.025, -0.033, 0.055),
        ],
        -Vec3::Y * 0.024,
        0x48565a,
    );
    for i in 0..4 {
        let d = i as f32 * 0.018;
        m.beam(
            p(-0.047, 0.061 - d * 0.28, 0.137 + d),
            p(-0.013, 0.056 - d * 0.28, 0.142 + d),
            0.009,
            0.005,
            if i == 0 { GOLD } else { glow },
            1.7,
        );
    }
    for i in 0..2 {
        let n = 0.18 + i as f32 * 0.126;
        m.arc(
            v(0., -0.31 * n, n),
            v(0., -0.29, 1.),
            0.089 + (n - 0.18) * 0.11,
            0.009,
            0.018,
            [0., TAU],
            28,
            0x131c25,
            1.,
        );
    }
    match kit.get(4) {
        1 => m.ring(
            v(0., -0.048, 0.173),
            v(0., -0.27, 1.),
            0.092,
            0.011,
            trim(kit),
            1.,
        ),
        2 => {
            for z in [0.152, 0.213, 0.274] {
                m.beam(
                    v(-0.067, 0.109 - z * 0.38, z),
                    v(0.039, 0.096 - z * 0.38, z + 0.023),
                    0.031,
                    0.009,
                    trim(kit),
                    1.,
                );
            }
        }
        _ => {}
    }
    m.soften();
    m
}

// Lattice panels include their linework, so removing a panel removes its trim as well.
pub fn tile(t: Tile) -> Model {
    let mut m = Model::default();
    let h = t.half;
    let side = usize::from(t.at.z < 0.);
    let c = accent(side);
    match t.kind {
        Kind::Deck => {
            m.hull(
                Vec3::ZERO,
                h * 2. - v(0.046, 0., 0.046),
                0.035,
                1.,
                Vec3::ZERO,
                if t.at.x.abs() < 5. {
                    0x344b61
                } else {
                    0x253649
                },
            );
            m.hull(
                v(0., h.y - 0.014, 0.),
                v(5.86, 0.052, 5.86),
                0.148,
                1.,
                Vec3::ZERO,
                if t.at.x.abs() < 5. {
                    0x626868
                } else {
                    0x515a61
                },
            );
            let y = h.y + 0.015;
            crate::viaduct::grating(&mut m, y);
            for s in [-1., 1.] {
                let x = s * 2.66;
                m.beam(v(x, y, -2.25), v(x, y, 2.25), 0.032, 0.011, INK, 1.);
                m.beam(v(-2.25, y, x), v(2.25, y, x), 0.032, 0.011, INK, 1.);
                for a in [-1., 1.] {
                    m.beam(
                        v(x, y, a * 2.25),
                        v(s * 2.25, y, a * 2.66),
                        0.035,
                        0.011,
                        INK,
                        1.,
                    );
                    m.beam(
                        v(s * 2.45, y, a * 2.16),
                        v(s * 2.16, y, a * 2.45),
                        0.045,
                        0.015,
                        STEEL,
                        1.,
                    );
                }
            }
            let x = t.at.x.signum();
            let z = t.at.z.signum();
            if t.at.x.abs() < 5. {
                m.beam(
                    v(x * 2.24, y + 0.006, -2.94),
                    v(x * 2.24, y + 0.006, 2.94),
                    0.144,
                    0.017,
                    c,
                    1.6,
                );
                m.beam(
                    v(-x * 2.711, y, -1.28),
                    v(-x * 2.711, y, 1.28),
                    0.072,
                    0.018,
                    BONE,
                    1.15,
                );
                m.beam(
                    v(-x * 2.17, y, -1.36 * z),
                    v(-x * 0.52, y, -0.3 * z),
                    0.11,
                    0.016,
                    SILVER,
                    1.15,
                );
                if t.at.z.abs() < 4. {
                    m.arc(
                        v(-t.at.x, y + 0.008, -t.at.z),
                        Vec3::Y,
                        3.22,
                        0.098,
                        0.018,
                        [-z.atan2(x) - 0.764, -z.atan2(x) + 0.764],
                        14,
                        GOLD,
                        1.7,
                    );
                }
                if t.at.z.abs() > 24. {
                    for p in 0..7 {
                        let xx = p as f32 * 0.73 - 2.38;
                        m.beam(
                            v(xx, y, -0.58),
                            v(xx + 0.52, y, 0.58),
                            0.282,
                            0.023,
                            c,
                            1.55,
                        );
                    }
                }
            } else {
                m.beam(
                    v(-x * 2.53, y, -1.7),
                    v(-x * 2.53, y, 1.7),
                    0.055,
                    0.016,
                    c,
                    1.9,
                );
                m.beam(v(-0.49, y, 0.), v(0.49, y, 0.), 0.012, 0.015, SILVER, 1.);
                m.beam(v(0., y, -0.49), v(0., y, 0.49), 0.012, 0.015, SILVER, 1.);
                if t.at.z.abs() < 4. {
                    m.beam(
                        v(-2.89, y, -z * 2.8),
                        v(2.89, y, -z * 2.8),
                        0.119,
                        0.018,
                        BONE,
                        1.,
                    );
                }
            }
        }
        Kind::Rail => {
            // Draw side and end panels in a common frame that faces +Z.
            let lateral = h.x < h.z;
            let w = h.x.max(h.z);
            let d = h.x.min(h.z);
            let mut wall = Model::default();
            wall.panel(
                Vec3::ZERO,
                v(2. * w - 0.035, 2. * h.y - 0.03, 2. * d - 0.088),
                SLATE,
            );
            wall.hull(
                v(0., 0., d - 0.019),
                v(2. * w - 0.44, h.y * 1.72, 0.099),
                0.51,
                0.958,
                v(0.04, 0., 0.),
                0x8c8c82,
            );
            for sign in [-1., 1.] {
                wall.beam(
                    v(w * 0.9 * sign, -h.y * 0.91, d + 0.03),
                    v(w * 0.9 * sign, h.y * 0.91, d + 0.03),
                    0.072,
                    0.11,
                    INK,
                    1.,
                );
                wall.beam(
                    v(-w * 0.81, h.y * 0.803 * sign, d + 0.056),
                    v(w * 0.81, h.y * 0.803 * sign, d + 0.056),
                    0.064,
                    0.057,
                    c,
                    2.4,
                );
                wall.beam(
                    v(-w * 0.87, h.y * 0.655 * sign, d + 0.034),
                    v(w * 0.87, h.y * 0.655 * sign, d + 0.034),
                    0.018,
                    0.032,
                    INK,
                    1.,
                );
            }
            crate::viaduct::station(&mut wall, w, h.y, d, side, t.at.y);
            m.add(
                wall,
                Vec3::ZERO,
                Quat::from_rotation_y(if lateral {
                    -t.at.x.signum() * FRAC_PI_2
                } else if side == 1 {
                    0.
                } else {
                    PI
                }),
                Vec3::ONE,
            );
        }
        Kind::Pillar | Kind::Cover | Kind::Canopy => {
            crate::viaduct::support(&mut m, t);
            m.hull(Vec3::ZERO, h * 2., 0.32, 0.98, Vec3::ZERO, INK);
            m.hull(
                Vec3::ZERO,
                v(h.x * 1.93, h.y * 1.53, h.z * 2. + 0.04),
                0.36,
                0.973,
                Vec3::ZERO,
                if t.kind == Kind::Cover {
                    shell(side)
                } else {
                    STEEL
                },
            );
            for s in [-1., 1.] {
                m.hull(
                    Vec3::Y * h.y * 0.86 * s,
                    v(h.x * 2.055, h.y * 0.174, h.z * 2.055),
                    0.46,
                    1.,
                    Vec3::ZERO,
                    SLATE,
                );
                let offset = h.z * 0.62;
                m.glow(
                    v(h.x * s, -h.y * 0.63, offset),
                    v(h.x * s, h.y * 0.63, offset),
                    0.041,
                    c,
                );
                for y in [-0.58, 0.58] {
                    m.beam(
                        v(-h.x * 0.68, y * h.y, (h.z + 0.033) * s),
                        v(h.x * 0.68, y * h.y, (h.z + 0.033) * s),
                        0.041,
                        0.078,
                        c,
                        2.,
                    );
                }
                if t.kind != Kind::Canopy {
                    m.beam(
                        v(-h.x * 0.48, -h.y * 0.36, (h.z + 0.034) * s),
                        v(h.x * 0.48, h.y * 0.36, (h.z + 0.034) * s),
                        0.078,
                        0.125,
                        INK,
                        1.,
                    );
                }
            }
        }
    }
    m
}

// Non-colliding holograms persist above fractured terrain.
pub fn goal(side: usize) -> Model {
    let c = accent(side);
    let mut m = Model::default();
    for s in [-1., 1.] {
        let x = 5.36 * s;
        m.glow(v(x, 0.04, 0.), v(x, 4.1, 0.), 0.081, c);
        m.glow(v(x, 4.1, 0.), v(4.25 * s, 5.19, 0.), 0.081, c);
        m.glow(v(4.25 * s, 5.19, 0.), v(0.23 * s, 5.19, 0.), 0.081, c);
        for i in 0..4 {
            let y = 0.68 * i as f32 + 0.46;
            m.glow(v(x, y, 0.), v(x - s * 0.58, y, 0.), 0.047, c);
        }
        m.glow(v(0., 3.73, 0.), v(0.84 * s, 4.46, 0.), 0.095, c);
    }
    m.ring(v(0., 0.079, 0.), Vec3::Y, 2.2, 0.072, c, 3.);
    m
}
pub fn relay() -> Model {
    let mut m = Model::default();
    for i in 0..3 {
        let a = i as f32 * TAU / 3.;
        m.arc(
            Vec3::ZERO,
            Vec3::Y,
            2.75,
            0.125,
            0.078,
            [a, a + 1.85],
            12,
            GOLD,
            3.,
        );
        m.arc(
            Vec3::Y * 2.8,
            Vec3::Y,
            2.75,
            0.071,
            0.049,
            [a, a + 1.76],
            12,
            GOLD,
            3.,
        );
        m.glow(
            v(a.cos() * 2.75, 0., -a.sin() * 2.75),
            v(a.cos() * 2.75, 2.8, -a.sin() * 2.75),
            0.045,
            GOLD,
        );
    }
    m
}

// An orbital transit yard outside the playable court. This is background scenery, not collision.
pub fn sky() -> Model {
    let mut sky = Model::default();
    crate::viaduct::skyline(&mut sky);
    crate::viaduct::floodwall(&mut sky);
    sky
}

pub fn trail() -> Model {
    let mut m = Model::default();
    m.glow(Vec3::ZERO, Vec3::NEG_Z, 0.023, TIDE);
    m
}
pub fn shock(side: usize) -> Model {
    let mut m = Model::default();
    let c = accent(side);
    m.ring(Vec3::ZERO, Vec3::Y, 1., 0.028, c, 4.);
    for n in [Vec3::Z, Vec3::X] {
        m.arc(Vec3::ZERO, n, 0.86, 0.021, 0.017, [0., PI], 18, c, 3.1);
    }
    m
}
pub fn shard(side: usize) -> Model {
    let mut m = Model::default();
    m.hull(
        Vec3::ZERO,
        v(1., 0.72, 0.91),
        0.55,
        0.31,
        v(0.28, 0., 0.12),
        SLATE,
    );
    m.glow(
        v(-0.32, -0.22, 0.4),
        v(0.33, -0.22, 0.38),
        0.061,
        accent(side),
    );
    m
}

pub fn trim(kit: Suit) -> u32 {
    [0x919e97, 0x334054, 0xb27432][kit.get(9)]
}
pub fn signal(side: usize, kit: Suit) -> u32 {
    [accent(side), 0xd68dff, 0xf9f35d][kit.get(10)]
}
