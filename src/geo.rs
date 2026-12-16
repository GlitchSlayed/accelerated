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
    pub fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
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
