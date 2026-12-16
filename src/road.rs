//! Four original Freight road silhouettes. A long, low solo car; an observation
//! cab with a split roof; a high shuttle with an open step; and a low casting
//! sled. Every chassis divides on the same replicated module seams.
use crate::{gear::Layout, geo::*};
use bevy::prelude::*;
use std::f32::consts::TAU;

const UNDER: u32 = 0x171f24;
const GASKET: u32 = 0x0b131a;
const EDGE: u32 = 0x8b9997;
const DARK: u32 = 0x34424a;
const LAMP: u32 = 0xe2f9ff;
struct Coach {
    id: usize,
    wheel: Layout,
    side: usize,
    paint: u32,
    mark: u32,
    clay: u32,
    tint: u32,
    // Half track, nose reach, cabin half width, top of glass, rear pillar.
    shoulder: f32,
    nose: f32,
    cab: f32,
    top: f32,
    back: f32,
}
pub fn build(side: usize, id: usize, module: usize, rolling: bool) -> Model {
    let (shoulder, nose, cab, top, back, clay, tint) = match id {
        0 => (0.46, 1.49, 0.358, 1.123, 0.506, 0x738186, 0x90a8b1),
        1 => (0.661, 1.407, 0.522, 1.281, 0.382, 0x5f6b6b, 0xd8b867),
        2 => (0.709, 1.458, 0.591, 1.397, 0.541, 0x80816e, 0xede1b3),
        4 => (0.802, 1.491, 0.703, 1.157, 0.663, 0x81796a, 0xcd9950),
        _ => unreachable!(),
    };
    let craft = Coach {
        id,
        wheel: Layout::new(id),
        side,
        paint: [0x22535f, 0x82382f][side],
        mark: accent(side),
        clay,
        tint,
        shoulder,
        nose,
        cab,
        top,
        back,
    };
    let mut m = Model::default();
    match module {
        0 => craft.tub(&mut m),
        1 | 2 => craft.arch(&mut m, if module == 1 { -1. } else { 1. }, rolling),
        4 => craft.cabin(&mut m),
        _ => unreachable!("tail pod shares the league connector"),
    }
    m.soften();
    m
}
fn stud(m: &mut Model, p: Vec3, n: Vec3) {
    m.arc(p, n, 0.013, 0.014, 0.009, [0., TAU], 6, 0x9daba7, 1.);
}
// The route number is cut with the same stencil as the gate it serves.
fn serial(m: &mut Model, p: Vec3, f: f32, n: usize) {
    let mut tag = Model::default();
    let color = 0xd8d6c3;
    for (x, digit) in [(-0.053, 0), (0.033, n)] {
        crate::viaduct::digit(&mut tag, v(x, 0., 0.), digit, 0.059, color);
    }
    for i in 0..3 {
        let a = v(0.115, -0.041 + 0.028 * i as f32, 0.);
        tag.beam(a, a + Vec3::X * 0.065, 0.011, 0.009, color, 1.);
    }
    m.add(
        tag,
        p,
        Quat::from_rotation_y(f * std::f32::consts::FRAC_PI_2),
        Vec3::ONE,
    );
}
impl Coach {
    fn tub(&self, m: &mut Model) {
        let s = self.shoulder;
        let n = self.nose;
        // Dark underbody and layered folded ceramic prow with a central keel.
        m.loft(
            Vec3::ZERO,
            &[
                [0.172, s * 0.651, n * 0.68, 0.071],
                [0.222, s * 0.904, n * 0.813, 0.024],
                [0.395, s * 0.998, n * 0.93, 0.],
                [0.527, s * 1.03, n * 0.927, 0.],
                [0.603, s * 0.968, n * 0.847, 0.01],
            ],
            0.416,
            UNDER,
        );
        m.loft(
            Vec3::ZERO,
            &[
                [0.449, s * 0.942, n * 0.874, -0.065],
                [0.538, s * 1.013, n * 0.922, -0.094],
                [0.647, s * 0.983, n * 0.894, -0.101],
                [0.731, s * 0.897, n * 0.788, -0.018],
                [0.759, s * 0.671, n * 0.643, 0.013],
            ],
            0.57,
            self.paint,
        );
        m.hull(
            v(0., 0.441, -n + 0.085),
            v(s * 1.581, 0.106, 0.27),
            0.81,
            1.12,
            Vec3::Z * 0.049,
            DARK,
        );
        m.hull(
            v(0., 0.346, -n + 0.132),
            v(s * 1.37, 0.084, 0.278),
            0.47,
            1.04,
            Vec3::Z * 0.087,
            0x545e5b,
        );
        m.hull(
            v(0., 0.536, -n + 0.022),
            v(s * 1.16, 0.123, 0.151),
            0.49,
            1.04,
            Vec3::ZERO,
            GASKET,
        );
        for k in -4..=4 {
            let p = v(k as f32 * s * 0.109, 0.535, -n - 0.056);
            m.beam(
                p + v(-0.014, -0.048, 0.),
                p + v(0.014, 0.043, 0.004),
                0.027,
                0.021,
                0x637271,
                0.76,
            );
        }
        m.hull(
            v(0., 0.729, -0.927),
            v(s * 0.38, 0.136, n * 0.501),
            0.69,
            0.83,
            Vec3::Z * 0.199,
            DARK,
        );
        for k in 0..5 {
            let p = v(0., 0.787, -1.139 + k as f32 * 0.057);
            m.beam(
                p - Vec3::X * s * 0.129,
                p + Vec3::X * s * 0.129,
                0.035,
                0.031,
                if k == 0 { self.tint } else { UNDER },
                1.,
            );
        }
        for f in [-1., 1.] {
            let x = s * f;
            let edge = |k: f32, y: f32, z: f32| v(x * k, y, z);
            m.plate(
                &[
                    edge(0.081, 0.684, -n + 0.028),
                    edge(0.647, 0.67, -n + 0.058),
                    edge(0.859, 0.841, -0.682),
                    edge(0.171, 0.845, -0.52),
                ],
                v(0., -0.084, 0.042),
                self.clay,
            );
            let a = edge(0.205, 0.712, -n + 0.106);
            let b = edge(0.305, 0.829, -0.682);
            m.beam(a, b, 0.046, 0.018, self.tint, 1.14);
            for k in 0..5 {
                let p = edge(
                    0.437,
                    0.718 + 0.017 * k as f32,
                    -n + 0.152 + 0.071 * k as f32,
                );
                m.beam(p, p + v(x * 0.188, -0.004, 0.028), 0.035, 0.029, UNDER, 1.);
            }
            let p = edge(0.72, 0.584, -n + 0.035);
            m.hull(
                p,
                v(s * 0.489, 0.143, 0.17),
                0.41,
                0.88,
                Vec3::Z * 0.046,
                UNDER,
            );
            for k in -1..=1 {
                let q = p + v(k as f32 * s * 0.128, 0.014, -0.087);
                m.beam(
                    q - Vec3::X * 0.027,
                    q + Vec3::X * 0.027,
                    0.018,
                    0.04,
                    LAMP,
                    3.8,
                );
            }
            m.beam(
                p + v(-x * 0.167, -0.037, -0.102),
                p + v(x * 0.176, -0.037, -0.102),
                0.016,
                0.013,
                self.mark,
                2.47,
            );
            // Open service step, visible between front and rear wheel wells.
            if self.id < 2 {
                let door = |y: f32, z: f32| edge(1.024, y, z);
                let side = Vec3::X * f;
                m.plate(
                    &[
                        door(0.233, -0.36),
                        door(0.587, -0.49),
                        door(0.621, 0.483),
                        door(0.219, 0.343),
                    ],
                    -side * 0.062,
                    GASKET,
                );
                m.plate(
                    &[
                        door(0.282, -0.309),
                        door(0.619, -0.41),
                        door(0.695, 0.19),
                        door(0.312, 0.124),
                    ]
                    .map(|p| p + side * 0.034),
                    -side * 0.041,
                    self.clay,
                );
                m.beam(
                    door(0.209, -0.423) + side * 0.064,
                    door(0.209, 0.373) + side * 0.064,
                    0.164,
                    0.044,
                    DARK,
                    1.,
                );
                m.beam(
                    door(0.23, -0.354) + side * 0.148,
                    door(0.23, 0.172) + side * 0.148,
                    0.013,
                    0.021,
                    EDGE,
                    1.,
                );
                for i in 0..6 {
                    let a = door(0.377, 0.145 + i as f32 * 0.041) + side * 0.041;
                    m.beam(a, a + v(0., 0.194, 0.081), 0.047, 0.024, 0x5b6969, 0.89);
                }
                let a = door(0.523, -0.369) + side * 0.049;
                m.beam(a, a + v(0., 0.02, 0.417), 0.033, 0.042, UNDER, 1.);
                m.beam(
                    a + v(0.014 * f, 0., 0.052),
                    a + v(0.014 * f, 0.01, 0.29),
                    0.018,
                    0.016,
                    self.mark,
                    1.96,
                );
                serial(m, door(0.423, -0.101) + side * 0.046, f, self.id + 1);
                for z in [-0.274, 0.066] {
                    stud(m, door(0.344, z) + side * 0.05, side);
                }
            }
            if self.id == 1 || self.id == 2 {
                let p = edge(0.723, 0.708, 0.473);
                let q = edge(0.793, 1.013, 0.951);
                m.beam(p, q, 0.094, 0.098, DARK, 1.);
                m.beam(q, edge(0.646, 1.156, 0.338), 0.068, 0.056, EDGE, 1.);
                m.beam(p + v(0., 0., 0.453), q, 0.093, 0.105, self.clay, 1.);
                m.hull(
                    edge(0.718, 0.771, 0.921),
                    v(0.229, 0.197, 0.351),
                    0.39,
                    0.81,
                    Vec3::Z * 0.037,
                    self.paint,
                );
                for k in 0..4 {
                    let a = edge(0.693, 0.719, 0.583 + 0.077 * k as f32);
                    m.bar(a, a + v(0., 0.153, 0.032), 0.036, 0x626d72);
                }
            }
        }
    }

    fn arch(&self, m: &mut Model, f: f32, rolling: bool) {
        let kit = self.wheel;
        if !rolling {
            kit.parked(m, f, self.side);
        }
        let normal = Vec3::X * f;
        let radius = kit.radius;
        let width = if self.id == 0 { 0.159 } else { 0.196 };
        let x = kit.center(f, 0).x;
        if self.id == 4 {
            // Five distinct ceramic saddle panels, each aligned to a road wheel.
            // Reading the dark space below them matters more than a full skirt.
            m.loft(
                v(x, 0., 0.),
                &[
                    [0.362, 0.163, 1.04, 0.],
                    [0.447, 0.196, 1.246, 0.016],
                    [0.724, 0.209, 1.291, 0.],
                    [0.817, 0.17, 1.187, 0.07],
                ],
                0.36,
                self.paint,
            );
            for k in 0..kit.axles {
                let base = kit.center(f, k) + normal * 0.229;
                let pt = |y: f32, z: f32| v(base.x, y, base.z + z);
                m.plate(
                    &[
                        pt(0.316, -0.16),
                        pt(0.37, -0.209),
                        pt(0.739, -0.153),
                        pt(0.807, 0.158),
                        pt(0.712, 0.203),
                        pt(0.355, 0.165),
                    ],
                    -normal * 0.105,
                    if k == 0 || k == 4 {
                        self.clay
                    } else {
                        0x494f4c
                    },
                );
                m.beam(
                    pt(0.427, -0.161) + normal * 0.021,
                    pt(0.453, 0.13) + normal * 0.021,
                    0.032,
                    0.052,
                    DARK,
                    1.,
                );
                for i in 0..4 {
                    let point = pt(0.554, -0.121 + 0.065 * i as f32) + normal * 0.021;
                    m.bar(point, point + v(0., 0.129, 0.063), 0.037, UNDER);
                }
                stud(m, pt(0.368, -0.119) + normal * 0.014, normal);
                stud(m, pt(0.745, 0.121) + normal * 0.014, normal);
                let high = pt(0.825, -0.022) - normal * 0.234;
                m.hull(
                    high,
                    v(0.319, 0.082, 0.365),
                    0.46,
                    0.949,
                    Vec3::Z * 0.026,
                    0x4c5353,
                );
                if k == 1 || k == 3 {
                    m.glow(
                        pt(0.483, -0.13) + normal * 0.027,
                        pt(0.496, 0.086) + normal * 0.027,
                        0.017,
                        self.mark,
                    );
                }
            }
            return;
        }
        for k in 0..kit.axles {
            let p = kit.center(f, k);
            let hood = |a: f32, h: f32, side: f32| {
                p + v(side * f, radius * h * a.cos(), radius * h * a.sin())
            };
            let limit = if self.id == 2 { 0.864 } else { 0.982 };
            for j in 0..7 {
                let a = limit * (2. * j as f32 / 7. - 1.);
                let b = limit * (2. * (j + 1) as f32 / 7. - 1.) - 0.007;
                let base = 1.137;
                let outside = 1.243 + 0.024 * ((j as f32 - 3.) * 0.612).cos();
                m.plate(
                    &[
                        hood(a, outside, -width * 1.12),
                        hood(a, outside, width * 0.929),
                        hood(b, outside, width * 0.929),
                        hood(b, outside, -width * 1.12),
                    ],
                    v(0., -0.043, 0.),
                    if (j == 3 || j == 4) && self.id == 0 {
                        self.paint
                    } else {
                        self.clay
                    },
                );
                m.plate(
                    &[
                        hood(a, base, width),
                        hood(a, outside, width * 0.944),
                        hood(b, outside, width * 0.944),
                        hood(b, base, width),
                    ],
                    -normal * 0.044,
                    if j == 0 || j == 6 { UNDER } else { self.paint },
                );
                if j == 2 || j == 4 {
                    stud(m, hood((a + b) * 0.5, 1.177, width + 0.005), normal);
                }
            }
            let center = hood(0., 1.25, 0.);
            m.hull(
                center,
                v(0.209, 0.091, 0.42),
                0.35,
                0.83,
                v(0., 0., 0.052),
                DARK,
            );
            for i in 0..4 {
                let p = center + v(0., 0.049, -0.106 + i as f32 * 0.063);
                m.beam(
                    p - Vec3::X * 0.073,
                    p + Vec3::X * 0.073,
                    0.031,
                    0.018,
                    EDGE,
                    1.,
                );
            }
            let edge = if k == 0 { -1. } else { 1. };
            let tip = hood(edge * limit, 1.193, width * 0.375);
            m.hull(
                tip,
                v(0.24, 0.081, 0.141),
                0.56,
                0.923,
                Vec3::Z * edge * 0.037,
                UNDER,
            );
            let glass = tip + Vec3::Z * edge * 0.074;
            m.beam(
                glass - Vec3::X * 0.076,
                glass + Vec3::X * 0.076,
                0.021,
                0.026,
                if k == 0 { LAMP } else { 0xfc5731 },
                3.2,
            );
            m.bar(p + normal * 0.092, p - normal * 0.26, radius * 0.294, DARK);
            // Inside corner bracing stays behind the sidewall even at full steer.
            for sign in [-1., 1.] {
                let a = kit.center(f, k) - normal * 0.186 + Vec3::Z * sign * 0.16;
                m.beam(
                    a,
                    a + v(-0.166 * f, radius * 0.987, sign * 0.174),
                    0.069,
                    0.053,
                    0x575f61,
                    1.,
                );
            }
        }
        if self.id == 2 {
            m.hull(
                v(x, 0.826, 0.),
                v(0.234, 0.135, 2.077),
                0.36,
                0.921,
                Vec3::Z * 0.039,
                DARK,
            );
            for z in [-0.46, 0.46] {
                let p = v(x, 0.637, z);
                m.hull(p, v(0.305, 0.435, 0.211), 0.55, 1.1, Vec3::ZERO, self.clay);
                m.bar(
                    p + v(0.173 * f, -0.114, 0.),
                    p + v(0.173 * f, 0.142, 0.),
                    0.022,
                    self.tint,
                );
            }
        }
    }

    fn cabin(&self, m: &mut Model) {
        let w = self.cab;
        let h = self.top;
        let back = self.back;
        let front = if self.id == 2 { -0.957 } else { -0.837 };
        let forehead = match self.id {
            0 => -0.112,
            1 => -0.307,
            2 => -0.622,
            4 => -0.369,
            _ => unreachable!(),
        };
        let roof_reach = back - forehead;
        let roof_center = (back + forehead) * 0.5;
        let landing = if self.id == 4 { 0.882 } else { 0.785 };
        let tint = match self.id {
            0 => 0x1f424d,
            2 => 0x293f45,
            4 => 0x37414a,
            _ => 0x213947,
        };
        let mid = back - 0.134;
        m.hull(
            v(0., 0.776, (back + front) * 0.5),
            v(w * 2.16, 0.162, back - front + 0.071),
            0.52,
            0.904,
            Vec3::Z * 0.049,
            self.clay,
        );
        m.loft(
            Vec3::ZERO,
            &[
                [0.717, w, 0.5 * (back - front), 0.5 * (back + front)],
                [
                    landing,
                    w * 1.014,
                    0.5 * (back - front),
                    0.5 * (back + front),
                ],
                [h - 0.064, w * 0.83, 0.56 * roof_reach, roof_center - 0.053],
                [h, w * 0.766, 0.5 * roof_reach, roof_center],
            ],
            0.411,
            0x101e29,
        );
        for f in [-1., 1.] {
            let p = |x: f32, y: f32, z: f32| v(w * f * x, y, z);
            let face = [
                p(0.019, landing, front - 0.009),
                p(0.77, landing, front + 0.073),
                p(0.651, h, forehead + 0.046),
                p(0.019, h, forehead - 0.035),
            ];
            let window = [
                p(1.033, landing, front + 0.191),
                p(1.033, landing, mid),
                p(0.825, h - 0.014, mid - 0.034),
                p(0.825, h - 0.014, forehead + 0.116),
            ];
            let normal = Vec3::X * f;
            m.plate(&face, v(0., -0.021, 0.016), tint);
            m.plate(&window, -normal * 0.049, 0x162936);
            // A smoked, blue-grey laminated visor. Fixed glare bands sit
            // just off the window instead of clipping the rounded roof.
            let a = window[0];
            let b = window[1];
            let c = window[2];
            let d = window[3];
            let pane = |t: f32, u: f32| a.lerp(d, t).lerp(b.lerp(c, t), u) + normal * 0.012;
            m.skin(
                &[
                    pane(0.697, 0.026),
                    pane(0.697, 0.97),
                    pane(0.938, 0.97),
                    pane(0.938, 0.026),
                ],
                a - normal,
                0x2e4b5c,
                1.,
            );
            for i in 0..4 {
                let t = 0.58 + i as f32 * 0.024;
                m.beam(
                    pane(t, 0.024),
                    pane(t, 0.971),
                    0.004,
                    0.004,
                    0x65868e,
                    0.712,
                );
            }
            m.beam(
                pane(0.027, 0.755),
                pane(0.971, 0.747),
                0.042,
                0.039,
                DARK,
                1.,
            );
            let release = pane(0.139, 0.554);
            m.beam(release, release + Vec3::Z * 0.113, 0.029, 0.041, GASKET, 1.);
            m.bar(
                release + normal * 0.019,
                release + normal * 0.019 + Vec3::Z * 0.074,
                0.013,
                EDGE,
            );
            let seal = face[0].lerp(face[3], 0.18);
            let outside = v(0., 0.018, -0.023);
            m.beam(
                seal + outside,
                face[1].lerp(face[2], 0.257) + outside,
                0.021,
                0.016,
                DARK,
                1.,
            );

            m.filament(
                &[window[0], window[3], window[2], window[1], window[0]],
                0.037,
                0x687573,
                0.93,
            );
            m.filament(&[face[1], face[2], face[3]], 0.041, DARK, 1.);
            m.plate(
                &[face[1], window[0], window[3], face[2]],
                v(-f * 0.048, -0.03, 0.),
                self.paint,
            );
            m.beam(
                window[3].lerp(window[0], 0.211) + normal * 0.012,
                window[2].lerp(window[1], 0.211) + normal * 0.012,
                0.017,
                0.019,
                0x607c82,
                0.75,
            );
            // Grey ceramic pillar echoed by the service tags below.
            let pillar = [
                p(1.064, 0.711, mid - 0.089),
                p(1.075, 0.753, back + 0.142),
                p(0.89, h + 0.019, back + 0.028),
                p(0.853, h + 0.01, mid - 0.061),
            ];
            m.plate(&pillar, -normal * 0.115, self.clay);
            let a = pillar[0].lerp(pillar[3], 0.13) + normal * 0.029;
            let b = pillar[0].lerp(pillar[3], 0.859) + normal * 0.029;
            m.beam(a, b, 0.049, 0.054, GASKET, 1.);
            m.bar(
                a.lerp(b, 0.18) + normal * 0.022,
                a.lerp(b, 0.671) + normal * 0.022,
                0.026,
                self.mark,
            );
            m.beam(
                p(1.038, 0.794, front + 0.216),
                p(1.083, 0.758, mid - 0.019),
                0.097,
                0.108,
                DARK,
                1.,
            );
            let mirror = p(1.184, 0.912, front + 0.316);
            m.bar(mirror, p(0.97, 0.778, front + 0.313), 0.034, UNDER);
            m.hull(
                mirror,
                v(0.124, 0.081, 0.138),
                0.743,
                0.812,
                Vec3::Z * 0.044,
                self.paint,
            );
            m.bar(
                mirror + v(-0.044, 0., -0.069),
                mirror + v(0.044, 0., -0.069),
                0.017,
                self.tint,
            );
            if self.id == 2 {
                m.beam(
                    window[0].lerp(window[1], 0.53),
                    window[3].lerp(window[2], 0.42),
                    0.096,
                    0.084,
                    DARK,
                    1.,
                );
                m.hull(
                    p(0.889, 1.138, 0.384),
                    v(0.233, 0.543, 0.278),
                    0.478,
                    0.913,
                    Vec3::Z * 0.044,
                    self.paint,
                );
                let high = p(0.915, h + 0.134, 0.);
                m.beam(
                    high - Vec3::Z * 0.543,
                    high + Vec3::Z * 0.529,
                    0.084,
                    0.049,
                    EDGE,
                    1.,
                );
                for z in [-0.395, 0.326] {
                    m.bar(high + Vec3::Z * z, high + v(0., -0.148, z), 0.066, DARK);
                }
            }
            if self.id == 0 || self.id == 4 {
                let slab = if self.id == 0 { 0.46 } else { 0.22 };
                let a = p(0.854, 0.71, mid);
                let z = if self.id == 0 { 0.811 } else { 0.477 };
                m.plate(
                    &[
                        a,
                        a + v(0., slab, 0.241),
                        a + v(0., slab + 0.057, z),
                        a + v(0., 0., z + 0.043),
                    ],
                    normal * 0.073,
                    self.paint,
                );
                let q = a + normal * 0.093 + v(0., slab * 0.911, 0.269);
                m.beam(q, q + v(0., 0.021, z - 0.235), 0.027, 0.036, self.tint, 1.);
            }
        }
        m.hull(
            v(0., h + 0.025, roof_center),
            v(w * 1.81, 0.103, roof_reach + 0.087),
            0.37,
            0.932,
            Vec3::Z * 0.073,
            self.paint,
        );
        m.hull(
            v(0., h + 0.087, roof_center),
            v(w * 1.491, 0.074, roof_reach),
            0.45,
            0.913,
            Vec3::Z * 0.028,
            self.clay,
        );
        let seam = v(0., h + 0.012, forehead - 0.069);
        m.beam(
            seam - Vec3::X * w * 0.701,
            seam + Vec3::X * w * 0.701,
            0.061,
            0.059,
            UNDER,
            1.,
        );
        for k in -2..=2 {
            let p = seam + v(k as f32 * w * 0.229, 0., -0.032);
            m.beam(
                p - Vec3::X * 0.032,
                p + Vec3::X * 0.032,
                0.016,
                0.018,
                if k == 0 { self.mark } else { LAMP },
                2.4,
            );
        }
        for i in 0..5 {
            let z = forehead + (0.16 + 0.119 * i as f32) * roof_reach;
            m.beam(
                v(-0.442 * w, h + 0.121, z),
                v(0.442 * w, h + 0.121, z),
                0.036,
                0.019,
                DARK,
                1.,
            );
        }
        if self.id == 1 {
            // Harbor Nine's route reader. One recessed front window, a serial
            // patch on the flank and a pair of flat antennas, no glowing hoop.
            let p = v(0., h + 0.163, back - 0.06);
            m.arc(p, Vec3::Y, 0.169, 0.138, 0.114, [0., TAU], 24, 0x343f44, 1.);
            m.hull(
                p + Vec3::Y * 0.093,
                v(0.711, 0.168, 0.423),
                0.49,
                0.816,
                Vec3::Z * 0.066,
                self.clay,
            );
            m.hull(
                p + v(0., 0.086, -0.176),
                v(0.526, 0.106, 0.184),
                0.409,
                0.921,
                Vec3::Z * 0.024,
                GASKET,
            );
            m.bar(
                p + v(-0.192, 0.093, -0.264),
                p + v(0.054, 0.093, -0.264),
                0.027,
                self.mark,
            );
            for f in [-1., 1.] {
                let cheek = p + v(0.322 * f, 0.08, 0.047);
                m.hull(
                    cheek,
                    v(0.127, 0.128, 0.241),
                    0.588,
                    0.891,
                    Vec3::Z * 0.036,
                    DARK,
                );
                m.beam(
                    cheek + v(0.061 * f, 0., -0.069),
                    cheek + v(0.061 * f, 0., 0.085),
                    0.017,
                    0.04,
                    self.tint,
                    1.,
                );
                let tab = p + v(f * 0.213, 0.153, 0.143);
                m.bar(tab, tab + v(f * 0.017, 0.152, 0.061), 0.026, UNDER);
            }
        }
        if self.id == 4 {
            for f in [-1., 1.] {
                let a = v(0.513 * f, h - 0.21, 0.262);
                m.hull(
                    a,
                    v(0.421, 0.264, 0.855),
                    0.411,
                    0.896,
                    Vec3::Z * 0.164,
                    self.paint,
                );
                for i in 0..5 {
                    let p = a + v(0.208 * f, 0., -0.224 + i as f32 * 0.09);
                    m.bar(
                        p - Vec3::Y * 0.067,
                        p + v(0., 0.078, 0.035),
                        0.044,
                        0x495655,
                    );
                }
            }
        }
    }
}
