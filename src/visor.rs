//! Original, two-sample-per-axis visor graphics. Rasterized at load only.
//! Distances are logical UI pixels, independent from gameplay coordinates.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
const INK: u32 = 0x031528;
const ICE: u32 = 0xb7ebff;
const SKY: u32 = 0x66cdff;
const WHITE: u32 = 0xecfcff;
const RED: u32 = 0xff633f;

struct Glass {
    w: usize,
    h: usize,
    data: Vec<u8>,
}
impl Glass {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w: w * 2,
            h: h * 2,
            data: vec![0; w * h * 16],
        }
    }
    fn save(self) -> Image {
        Image::new(
            Extent3d {
                width: self.w as u32,
                height: self.h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
    fn point(&mut self, x: usize, y: usize, c: u32, a: u8) {
        let i = 4 * (y * self.w + x);
        self.data[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, a]);
    }
    fn line(&mut self, pts: &[[f32; 2]], d: f32, col: u32, alpha: u8) {
        for edge in pts.windows(2) {
            let a = Vec2::from(edge[0]) * 2.;
            let b = Vec2::from(edge[1]) * 2.;
            let v = b - a;
            let start = (a.min(b) - Vec2::splat(d)).max(Vec2::ZERO).as_uvec2();
            let end = (a.max(b) + Vec2::splat(d + 1.)).ceil().as_uvec2();
            for y in start.y as usize..(end.y as usize).min(self.h) {
                for x in start.x as usize..(end.x as usize).min(self.w) {
                    let r = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a;
                    let t = (r.dot(v) / v.length_squared().max(0.001)).clamp(0., 1.);
                    if (r - t * v).length_squared() <= d * d {
                        self.point(x, y, col, alpha)
                    }
                }
            }
        }
    }
    fn pane(&mut self, points: &[[f32; 2]], c: u32, alpha: u8) {
        let mut intersections = Vec::new();
        for row in 0..self.h {
            intersections.clear();
            let y = (row as f32 + 0.5) * 0.5;
            for i in 0..points.len() {
                let [x0, y0] = points[i];
                let [x1, y1] = points[(i + 1) % points.len()];
                if (y0 > y) != (y1 > y) {
                    intersections
                        .push((2. * (x0 + (x1 - x0) * (y - y0) / (y1 - y0))).round() as usize);
                }
            }
            intersections.sort_unstable();
            for edge in intersections.as_chunks::<2>().0 {
                for x in edge[0]..edge[1].min(self.w) {
                    self.point(x, row, c, alpha)
                }
            }
        }
    }
    fn arc(&mut self, center: [f32; 2], r: f32, range: [f32; 2], d: f32, col: u32, alpha: u8) {
        let pts: Vec<_> = (0..=32)
            .map(|i| {
                let a = (range[0] + (range[1] - range[0]) * i as f32 / 32.).to_radians();
                [center[0] + r * a.cos(), center[1] + r * a.sin()]
            })
            .collect();
        self.line(&pts, d, col, alpha)
    }
}

pub fn crown(health: bool, broken: bool) -> Image {
    let mut g = Glass::new(434, 64);
    let col = if broken { RED } else { SKY };
    let lower = if health { 49. } else { 33. };
    let shape = [
        [14., 8.],
        [46., 8.],
        [54., 4.],
        [380., 4.],
        [388., 8.],
        [420., 8.],
        [407., 31.],
        [362., 31.],
        [345., lower],
        [89., lower],
        [72., 31.],
        [27., 31.],
        [14., 8.],
    ];
    g.pane(&shape, INK, 179);
    g.line(&shape, 1.25, col, 202);
    g.line(&[[55., 4.], [379., 4.]], 1.5, ICE, 236);
    g.line(&[[62., 27.], [372., 27.]], 1., col, 188);
    for f in [-1., 1.] {
        let x = |n: f32| 217. + n * f;
        g.line(
            &[[x(140.), 4.], [x(163.), 4.], [x(170.), 8.], [x(187.), 8.]],
            2.,
            col,
            255,
        );
        for k in 0..3 {
            let n = 213. - k as f32 * 5.;
            g.line(&[[x(n), 10.], [x(n - 10.), 28.]], 2., col, 234 - k * 48);
        }
        if health {
            g.line(
                &[[x(124.), 49.], [x(133.), 49.], [x(146.), 36.]],
                1.4,
                col,
                214,
            );
        }
        g.line(&[[x(5.), 1.], [x(13.), 1.]], 1.5, ICE, 220);
    }
    g.line(
        &[
            [36., 12.],
            [42., 10.],
            [49., 12.],
            [48., 20.],
            [42., 25.],
            [37., 20.],
            [36., 12.],
        ],
        1.7,
        col,
        255,
    );
    if broken {
        g.line(
            &[[44., 10.], [40., 16.], [44., 18.], [40., 24.]],
            1.9,
            WHITE,
            255,
        );
    } else {
        g.line(&[[39., 14.], [42., 16.], [46., 14.]], 1.3, WHITE, 255);
    }
    if health {
        g.line(&[[90., 39.], [98., 39.]], 2.7, WHITE, 255);
        g.line(&[[94., 35.], [94., 43.]], 2.7, WHITE, 255);
    }
    g.save()
}

pub fn standings() -> Image {
    let mut g = Glass::new(280, 56);
    let glass = [
        [2., 3.],
        [278., 3.],
        [257., 41.],
        [189., 41.],
        [179., 49.],
        [101., 49.],
        [91., 41.],
        [23., 41.],
        [2., 3.],
    ];
    g.pane(&glass, INK, 184);
    g.line(&glass, 1., ICE, 121);
    g.line(&[[99., 48.], [181., 48.]], 1., ICE, 183);
    for f in [-1., 1.] {
        let x = |n: f32| 140. + f * n;
        let team = if f < 0. { 0x34f3e2 } else { 0xff7444 };
        g.pane(
            &[[x(135.), 4.], [x(48.), 4.], [x(60.), 39.], [x(116.), 39.]],
            team,
            52,
        );
        g.line(&[[x(136.), 4.], [x(49.), 4.]], 2.5, team, 255);
        g.line(&[[x(44.), 6.], [x(55.), 37.]], 1., team, 203);
        if f < 0. {
            g.line(
                &[
                    [x(114.), 27.],
                    [x(107.), 14.],
                    [x(105.), 21.],
                    [x(98.), 14.],
                    [x(100.), 27.],
                ],
                2.4,
                team,
                255,
            );
        } else {
            g.line(
                &[
                    [x(98.), 29.],
                    [x(107.), 13.],
                    [x(115.), 29.],
                    [x(108.), 24.],
                    [x(98.), 29.],
                ],
                2.3,
                team,
                255,
            );
        }
    }
    g.save()
}

pub fn aim(hit: bool) -> Image {
    let mut g = Glass::new(64, 64);
    let center = [32., 32.];
    for n in 0..4 {
        let a = 90. * n as f32;
        let r = if hit { 9. } else { 13. };
        let angle = if hit { a + 45. } else { a };
        let p = |r: f32| {
            [
                32. + r * angle.to_radians().cos(),
                32. + r * angle.to_radians().sin(),
            ]
        };
        g.arc(center, r, [a + 20., a + 70.], 3., INK, 164);
        g.arc(center, r, [a + 20., a + 70.], 1.3, WHITE, 251);
        g.line(&[p(r - 3.), p(r + 4.)], 3.3, INK, 197);
        g.line(
            &[p(r - 3.), p(r + 4.)],
            1.7,
            if hit { 0xffb736 } else { WHITE },
            255,
        );
    }
    g.line(&[center, center], 4.4, INK, 212);
    g.line(&[center, center], 2.6, WHITE, 255);
    g.save()
}

pub fn kinetic() -> Image {
    let mut g = Glass::new(224, 92);
    let shape = [
        [21., 13.],
        [215., 13.],
        [198., 55.],
        [104., 55.],
        [87., 75.],
        [21., 75.],
        [4., 46.],
        [21., 13.],
    ];
    g.pane(&shape, INK, 122);
    g.line(&[[38., 12.], [216., 12.], [211., 24.]], 1., ICE, 183);
    g.line(&[[195., 55.], [105., 55.], [90., 71.]], 1., SKY, 159);
    let center = [45., 44.];
    g.arc(center, 38., [23., 314.], 4., INK, 194);
    g.arc(center, 37., [23., 314.], 1.4, ICE, 215);
    for i in 0..24 {
        let a = 28. + i as f32 * 12.;
        g.arc(center, 33., [a, a + 8.], 3., 0x233949, 202);
    }
    for n in [0., 7.] {
        g.line(
            &[[85. + n, 24.], [90. + n, 32.], [85. + n, 40.]],
            2.,
            SKY,
            235,
        );
    }
    g.save()
}

pub fn kit() -> Image {
    let mut g = Glass::new(256, 90);
    let shape = [
        [2., 9.],
        [241., 9.],
        [253., 21.],
        [253., 70.],
        [238., 81.],
        [62., 81.],
        [42., 49.],
        [21., 49.],
        [2., 9.],
    ];
    g.pane(&shape, INK, 159);
    g.line(&[[4., 10.], [242., 10.], [252., 20.]], 1.3, ICE, 218);
    g.line(&[[59., 80.], [240., 80.], [251., 70.]], 1., SKY, 173);
    g.line(&[[29., 49.], [236., 49.]], 1., ICE, 132);
    g.line(
        &[[22., 29.], [32., 18.], [43., 29.], [32., 40.], [22., 29.]],
        1.8,
        SKY,
        255,
    );
    g.line(
        &[[29., 29.], [32., 26.], [35., 29.], [32., 32.], [29., 29.]],
        2.,
        WHITE,
        255,
    );
    for f in [0., 5., 10.] {
        g.line(&[[226. + f, 39.], [235. + f, 22.]], 2., SKY, 231);
    }
    g.save()
}

pub fn arc_tick(i: u8) -> Image {
    let mut g = Glass::new(90, 90);
    let a = 28. + i as f32 * 12.;
    g.arc(
        [45., 44.],
        33.,
        [a, a + 8.],
        3.,
        if i > 19 { 0xffbd46 } else { SKY },
        255,
    );
    g.save()
}
pub fn badge() -> Image {
    let mut g = Glass::new(202, 28);
    g.pane(&[[0., 0.], [202., 0.], [190., 24.], [12., 24.]], INK, 197);
    g.line(&[[2., 1.], [12., 23.], [43., 23.]], 1.2, ICE, 199);
    g.line(&[[200., 1.], [190., 23.], [159., 23.]], 1.2, ICE, 199);
    g.save()
}
pub fn distress() -> Image {
    let mut g = Glass::new(128, 72);
    for y in 0..g.h {
        for x in 0..g.w {
            let edge = 1.
                - ((g.w - 1 - x).min(x) as f32 / 45.)
                    .min((g.h - 1 - y).min(y) as f32 / 22.)
                    .min(1.);
            g.point(x, y, 0xcc2b19, (edge * edge * 113.) as u8);
        }
    }
    g.save()
}
