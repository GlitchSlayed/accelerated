//! Faceted hard-surface geometry. Every model in Orbitbreak starts here.
//! Author in metres; +Y is up. A sheet's outside point determines its winding.
pub use bevy::math::vec3 as v;
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology};
use std::f32::consts::TAU;

pub const INK: u32 = 0x101c2b;
pub const BLACK: u32 = 0x081423;
pub const SLATE: u32 = 0x263951;
pub const STEEL: u32 = 0x576d81;
pub const SILVER: u32 = 0x97afbf;
pub const BONE: u32 = 0xd8e5df;
pub const GOLD: u32 = 0xffbd3b;
pub const TIDE: u32 = 0x16e9de;
pub const EMBER: u32 = 0xff6843;
pub fn accent(side: usize) -> u32 {
    [TIDE, EMBER][side]
}
pub fn shell(side: usize) -> u32 {
    [0x0b9eae, 0xd84828][side]
}
pub fn rgb(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn linear(c: u32, gain: f32) -> [f32; 4] {
    let a = rgb(c).to_linear();
    [a.red * gain, a.green * gain, a.blue * gain, 1.]
}

#[derive(Default)]
pub struct Model {
    pos: Vec<[f32; 3]>,
    nor: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
}
impl Model {
    /// Smooth only highlights that continue around a rolled edge. Coincident
    /// vertices on a sharp seam still have separate normals. Position keys
    /// are quantized to include the closing point on circles and rounded lofts.
    pub fn soften(&mut self) {
        use std::collections::HashMap;
        let mut linked = HashMap::<[i32; 3], Vec<usize>>::new();
        for (i, p) in self.pos.iter().enumerate() {
            linked
                .entry(p.map(|x| (x * 100000.).round() as i32))
                .or_default()
                .push(i);
        }
        let old = self.nor.clone();
        for ids in linked.values() {
            for &i in ids {
                let axis = Vec3::from(old[i]);
                let sum = ids
                    .iter()
                    .map(|&j| Vec3::from(old[j]))
                    .filter(|n| n.dot(axis) > 0.79)
                    .sum::<Vec3>();
                self.nor[i] = sum.normalize_or_zero().to_array();
            }
        }
    }
    pub fn points(&self) -> &[[f32; 3]] {
        &self.pos
    }
    pub fn finish(self) -> Mesh {
        self.surface(None)
    }
    pub fn formwork(self) -> Mesh {
        self.cast_at(Vec3::ZERO)
    }
    pub fn cast_at(self, at: Vec3) -> Mesh {
        self.surface(Some(at))
    }
    fn surface(self, origin: Option<Vec3>) -> Mesh {
        // Project the major axis and derive its exact tangent and handedness.
        // A flat triangle never shares a normal with the adjacent bevel.
        let tangent = origin.is_some().then(|| {
            self.nor
                .iter()
                .map(|&n| {
                    let n = Vec3::from(n);
                    let a = n.abs();
                    let (axis, u, w) = if a.y > a.x.max(a.z) {
                        (Vec3::Y, Vec3::X, Vec3::Z)
                    } else if a.x > a.z {
                        (Vec3::X, Vec3::Z, Vec3::Y)
                    } else {
                        (Vec3::Z, Vec3::X, Vec3::Y)
                    };
                    let t = (u - axis * (n.dot(u) / n.dot(axis))).normalize();
                    t.extend(n.cross(t).dot(w).signum()).to_array()
                })
                .collect::<Vec<_>>()
        });
        let uv: Vec<[f32; 2]> = self
            .pos
            .iter()
            .zip(&self.nor)
            .map(|(&[x, y, z], n)| {
                let [x, y, z] = (v(x, y, z) + origin.unwrap_or_default()).to_array();
                let n = Vec3::from(*n).abs();
                if n.y > n.x.max(n.z) {
                    [x, z]
                } else if n.x > n.z {
                    [z, y]
                } else {
                    [x, y]
                }
            })
            .map(|[u, w]| {
                if origin.is_some() {
                    [u / 2.75, w / 2.75]
                } else {
                    [u, w]
                }
            })
            .collect();
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        if let Some(t) = tangent {
            mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, t);
        }
        mesh
    }
    pub fn add(&mut self, other: Model, at: Vec3, rot: Quat, scale: Vec3) {
        self.pos.extend(
            other
                .pos
                .iter()
                .map(|&p| (rot * (Vec3::from(p) * scale) + at).to_array()),
        );
        self.nor.extend(other.nor.iter().map(|&n| {
            (rot * (Vec3::from(n) / scale))
                .normalize_or_zero()
                .to_array()
        }));
        self.col.extend(other.col);
    }
    fn face(&mut self, vertices: &[Vec3], inside: Vec3, color: u32, light: f32) {
        let n = (vertices[1] - vertices[0])
            .cross(vertices[2] - vertices[0])
            .normalize_or_zero();
        if n == Vec3::ZERO {
            return;
        }
        let flip = (vertices[0] - inside).dot(n) < 0.;
        let normal = if flip { -n } else { n };
        for j in 2..vertices.len() {
            let idx = if flip { [0, j, j - 1] } else { [0, j - 1, j] };
            for i in idx {
                self.pos.push(vertices[i].to_array());
                self.nor.push(normal.to_array());
                self.col.push(linear(color, light));
            }
        }
    }
    pub fn panel(&mut self, at: Vec3, size: Vec3, color: u32) {
        self.hull(at, size, 0.16, 1., Vec3::ZERO, color);
    }
    pub fn hull(&mut self, at: Vec3, size: Vec3, bevel: f32, taper: f32, shear: Vec3, col: u32) {
        let h = size * 0.5;
        let b = h.x.min(h.z) * bevel.clamp(0.01, 0.99);
        let f = [
            v(h.x - b, 0., h.z),
            v(h.x, 0., h.z - b),
            v(h.x, 0., -h.z + b),
            v(h.x - b, 0., -h.z),
            v(-h.x + b, 0., -h.z),
            v(-h.x, 0., -h.z + b),
            v(-h.x, 0., h.z - b),
            v(-h.x + b, 0., h.z),
        ];
        let bottom = f.map(|p| at + p - Vec3::Y * h.y - shear * 0.5);
        let top = f.map(|p| at + p * taper + Vec3::Y * h.y + shear * 0.5);
        self.face(&top, at, col, 1.);
        self.face(&bottom, at, col, 0.7);
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.face(
                &[bottom[i], bottom[j], top[j], top[i]],
                at,
                col,
                if i % 2 == 0 { 1.18 } else { 0.92 },
            );
        }
    }
    /// A squared-off extrusion between two endpoints with a specified width.
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, col: u32, gain: f32) {
        let dir = (b - a).normalize_or_zero();
        if dir == Vec3::ZERO {
            return;
        }
        let cross = if dir.dot(Vec3::Y).abs() > 0.96 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let x = dir.cross(cross).normalize() * w / 2.;
        let y = x.cross(dir).normalize() * h / 2.;
        let ring = [x + y, x - y, -x - y, -x + y];
        let c = (a + b) * 0.5;
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face(
                &[a + ring[i], a + ring[j], b + ring[j], b + ring[i]],
                c,
                col,
                gain,
            );
        }
        self.face(&ring.map(|p| a + p), c, col, gain);
        self.face(&ring.map(|p| b + p), c, col, gain);
    }
    pub fn bar(&mut self, a: Vec3, b: Vec3, w: f32, col: u32) {
        self.beam(a, b, w, w, col, 1.);
    }
    pub fn glow(&mut self, a: Vec3, b: Vec3, w: f32, col: u32) {
        self.beam(a, b, w, w, col, 4.3);
    }
    // Bands are not torus primitives: discontinuous arcs, gaps and tapers form the machines.
    #[allow(clippy::too_many_arguments)]
    pub fn arc(
        &mut self,
        c: Vec3,
        normal: Vec3,
        r: f32,
        width: f32,
        depth: f32,
        span: [f32; 2],
        steps: usize,
        col: u32,
        gain: f32,
    ) {
        let q = Quat::from_rotation_arc(Vec3::Z, normal.normalize());
        let pt = |i: usize| {
            let a = span[0] + (span[1] - span[0]) * i as f32 / steps as f32;
            let radial = q * v(a.cos(), a.sin(), 0.);
            let center = c + radial * r;
            let z = q * Vec3::Z * depth / 2.;
            let d = radial * width / 2.;
            [
                center + d + z,
                center + d - z,
                center - d - z,
                center - d + z,
            ]
        };
        for i in 0..steps {
            let a = pt(i);
            let b = pt(i + 1);
            let mid = (a[0] + a[2] + b[0] + b[2]) * 0.25;
            for j in 0..4 {
                let k = (j + 1) % 4;
                self.face(&[a[j], a[k], b[k], b[j]], mid, col, gain);
            }
            if i == 0 {
                self.face(&a, mid, col, gain);
            }
            if i == steps - 1 {
                self.face(&b, mid, col, gain);
            }
        }
    }
    pub fn ring(&mut self, p: Vec3, n: Vec3, r: f32, w: f32, col: u32, gain: f32) {
        self.arc(p, n, r, w, w, [0., TAU], 24, col, gain);
    }
    pub fn orb(&mut self, c: Vec3, r: f32, slices: usize, col: u32, gain: f32) {
        let pt = |i: usize, j: usize| {
            let lat = TAU * (i as f32 / slices as f32 - 0.5) * 0.5;
            let lon = TAU * j as f32 / (slices * 2) as f32;
            c + v(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin()) * r
        };
        for i in 0..slices {
            for j in 0..slices * 2 {
                let quad = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
                let shade = 0.88 + 0.12 * i as f32 / slices as f32;
                if i == 0 {
                    self.face(&quad[0..3], c, col, gain * shade);
                } else if i + 1 == slices {
                    self.face(&[quad[0], quad[1], quad[3]], c, col, gain * shade);
                } else {
                    self.face(&quad, c, col, gain * shade);
                }
            }
        }
    }
}

/// Cross-sections in (height, horizontal radius, depth radius, fore/aft offset).
/// The exponent blends a sewn round sleeve into a hard, square shoulder casting.
impl Model {
    pub fn loft(&mut self, at: Vec3, cuts: &[[f32; 4]], exponent: f32, color: u32) {
        const SECTIONS: usize = 28;
        let point = |[y, x, z, dz]: [f32; 4], i: usize| {
            let a = TAU * (i % SECTIONS) as f32 / SECTIONS as f32;
            let round = |x: f32| x.signum() * x.abs().powf(exponent);
            at + v(x * round(a.cos()), y, z * round(a.sin()) + dz)
        };
        let inside = |[y, _, _, z]: [f32; 4]| at + v(0., y, z);
        let bottom = cuts[0];
        let top = cuts[cuts.len() - 1];
        let mid = inside(bottom).lerp(inside(top), 0.5);
        let mut previous: [Vec3; SECTIONS] = std::array::from_fn(|i| point(bottom, i));
        self.face(&previous, mid, color, 0.59);
        for w in cuts.windows(2) {
            let next: [Vec3; SECTIONS] = std::array::from_fn(|i| point(w[1], i));
            let center = inside(w[0]).lerp(inside(w[1]), 0.5);
            let y = (w[1][0] - bottom[0]) / (top[0] - bottom[0]);
            let light = 0.68 + 0.38 * y;
            for i in 0..SECTIONS {
                let j = (i + 1) % SECTIONS;
                self.face(
                    &[previous[i], previous[j], next[j], next[i]],
                    center,
                    color,
                    light,
                );
            }
            previous = next;
        }
        self.face(&previous, mid, color, 1.14);
    }
    pub fn contour(&mut self, at: Vec3, size: Vec3, color: u32) {
        let [x, y, z] = (size * 0.5).to_array();
        let sections = [
            (-1., 0.65),
            (-0.93, 0.85),
            (-0.74, 0.96),
            (-0.38, 1.),
            (0.53, 1.),
            (0.79, 0.95),
            (0.95, 0.83),
            (1., 0.70),
        ];
        self.loft(
            at,
            &sections.map(|(h, k)| [h * y, k * x, k * z, 0.]),
            0.58,
            color,
        );
    }
    pub fn warp_stride(&mut self, sign: f32) {
        for (p, n) in self.pos.iter_mut().zip(&mut self.nor) {
            p[0] -= p[1] * sign * 0.072;
            p[2] += p[1] * sign * 0.137;
            n[1] += sign * (n[0] * 0.072 - n[2] * 0.137);
            *n = Vec3::from(*n).normalize_or_zero().to_array();
        }
    }
}

impl Model {
    /// A convex outline in world space, extruded toward its liner. A very
    /// narrow bevel gives a light-catching perimeter rather than an ink edge.
    pub fn plate(&mut self, points: &[Vec3], back: Vec3, col: u32) {
        let n = points.len();
        let center = points.iter().copied().sum::<Vec3>() / n as f32;
        let inside = center + back * 0.55;
        let outer = |i: usize| points[i] + back * 0.16;
        let lower = |i: usize| points[i] + back;
        let face: Vec<_> = points.iter().map(|p| p.lerp(center, 0.078)).collect();
        for i in 0..n {
            let j = (i + 1) % n;
            self.face(&[center, face[i], face[j]], inside, col, 1.);
            self.face(&[face[i], outer(i), outer(j), face[j]], inside, col, 1.62);
            self.face(&[outer(i), lower(i), lower(j), outer(j)], inside, col, 0.57);
        }
        self.face(
            &points.iter().map(|p| *p + back).collect::<Vec<_>>(),
            inside,
            col,
            0.38,
        );
    }
    pub fn skin(&mut self, points: &[Vec3], inside: Vec3, col: u32, gain: f32) {
        self.face(points, inside, col, gain);
    }
    pub fn filament(&mut self, pts: &[Vec3], width: f32, col: u32, gain: f32) {
        for pair in pts.windows(2) {
            self.beam(pair[0], pair[1], width, width, col, gain);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accelerated::equipment::Suit;

    fn inspect(mesh: &Model) -> usize {
        assert!(!mesh.pos.is_empty());
        assert_eq!(mesh.pos.len() % 3, 0);
        assert_eq!(mesh.pos.len(), mesh.col.len());
        assert_eq!(mesh.pos.len(), mesh.nor.len());
        for n in &mesh.nor {
            let n = Vec3::from(*n);
            assert!(n.is_finite() && (n.length() - 1.).abs() < 0.001);
        }
        for p in &mesh.pos {
            assert!(Vec3::from(*p).is_finite());
        }
        for c in &mesh.col {
            assert!(Vec4::from(*c).is_finite());
        }
        mesh.pos.len() / 3
    }

    #[test]
    fn all_fleet_modules_have_a_finite_lightweight_counterpart() {
        for side in 0..2 {
            for i in 0..accelerated::convoy::FLEET.len() {
                let mut near = 0;
                let mut far = 0;
                for part in 0..crate::fleet::PARTS {
                    near += inspect(&crate::fleet::build(side, i, part));
                    far += inspect(&crate::fleet::distant(side, i, part));
                }
                assert!(near > 5 * far);
                if side == 0 {
                    println!(
                        "{}: {near} near, {far} distant",
                        accelerated::convoy::FLEET[i].name
                    );
                }
            }
        }
    }
    #[test]
    fn articulated_road_frames_keep_valid_normals_and_a_bounded_near_budget() {
        for side in 0..2 {
            for frame in crate::gear::GROUND {
                let layout = crate::gear::Layout::new(frame);
                let mut count = inspect(&layout.wheel(side)) * layout.axles * 2;
                for part in 0..crate::fleet::PARTS {
                    let component = if part == 3 {
                        crate::fleet::build(side, frame, part)
                    } else {
                        crate::road::build(side, frame, part, true)
                    };
                    count += inspect(&component);
                }
                println!("rolling {frame}/{side}: {count} triangles");
                assert!((16000..42000).contains(&count));
            }
        }
    }
    #[test]
    fn all_light_rigs_are_finite_and_have_a_readable_distance_budget() {
        let open = inspect(&crate::art::free_hand());
        assert_eq!(open, inspect(&crate::art::fist(-1.)));
        for i in 0..crate::dial::PIXELS {
            assert!(inspect(&crate::dial::segment(i)) < 60);
        }
        for side in 0..2 {
            for (index, rig) in accelerated::circuit::RIGS.into_iter().enumerate() {
                assert_eq!(
                    index, rig as usize,
                    "profile table and kit order must match"
                );
                let near = inspect(&crate::art::gear(rig, side));
                let far = inspect(&crate::prism::distant(side, rig));
                println!("Side {side} {rig:?}: near={near}, far={far}");
                assert!(far * 9 < near && far <= 440 && near < 42000);
            }
        }
    }
    #[test]
    fn both_teams_have_well_formed_pulse_and_first_person_meshes() {
        for side in 0..2 {
            let head = inspect(&crate::art::gear(accelerated::sim::Rig::Pulse, side));
            let hands = [-1., 1.].map(|sign| {
                inspect(&crate::art::glove(sign, side, Suit::default()))
                    + inspect(&crate::art::fist(sign))
            });
            assert_eq!(hands[0], hands[1]);
            let far = inspect(&crate::pulse::distant(side));
            assert!(far * 20 < head);
            println!("Distant Pulse: {far} triangles");
            println!("Side {side}: {head} Pulse triangles, {hands:?} local glove triangles");
        }
    }
    #[test]
    fn runner_profiles_keep_their_motion_pivots_and_have_a_lighter_lod() {
        for preset in 0..3 {
            let kit = Suit::preset(preset);
            let upper = crate::foundry::runner(0, kit);
            let mut high = inspect(&upper);
            let mut low = inspect(&crate::finish::distant_body(0, kit));
            let crown = upper.pos.iter().map(|p| p[1]).fold(0., f32::max);
            assert!((1.94..2.03).contains(&crown));
            // Sample the actual under-suit cross sections, not the silhouette
            // of its outer gear. The chest must flare without padding the waist.
            let span = |y: f32| {
                upper
                    .pos
                    .iter()
                    .filter(|[_, h, _]| (*h - y).abs() < 0.0001)
                    .map(|p| p[0].abs() * 2.)
                    .fold(0., f32::max)
            };
            let waist = span(1.217);
            let chest = span(1.559);
            assert!((0.238..0.26).contains(&waist), "waist: {waist}");
            assert!((1.9..2.17).contains(&(chest / waist)), "chest: {chest}");

            for f in [-1., 1.] {
                let leg = crate::foundry::stride(0, f, kit);
                let boot = leg.pos.iter().map(|p| p[1]).fold(0., f32::min);
                assert!((boot + 1.064).abs() < 0.01, "foot left the deck");
                high += inspect(&leg);
                low += inspect(&crate::finish::distant_leg(0, f, kit));
            }
            assert!(low * 10 < high);
            println!(
                "{}: {high} near triangles, {low} far triangles; crown at {crown:.3} m",
                kit.selected(0).name
            );
        }
    }
}

#[cfg(test)]
mod material_tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn station_tangents_stay_orthonormal_on_bevels_and_sloped_steel() {
        let mesh = crate::art::sky().formwork();
        let Some(VertexAttributeValues::Float32x3(ns)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("missing normals")
        };
        let Some(VertexAttributeValues::Float32x4(ts)) = mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
        else {
            panic!("missing tangents")
        };
        assert!(!ts.is_empty());
        for (n, t) in ns.iter().zip(ts) {
            let tangent = Vec4::from(*t);
            assert!((tangent.truncate().length() - 1.).abs() < 0.001);
            assert_eq!(tangent.w.abs(), 1.);
            assert!(tangent.truncate().dot(Vec3::from(*n)).abs() < 0.001);
        }
    }
}
