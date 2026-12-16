//! Hand-drawn, chamfered wordmark. The strokes below are not a third-party font.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
type Segment = [i32; 4];
fn glyph(c: char) -> &'static [Segment] {
    match c {
        'A' => &[
            [0, 38, 14, 0],
            [14, 0, 18, 0],
            [18, 0, 32, 38],
            [7, 23, 24, 23],
        ],
        'C' => &[
            [30, 0, 7, 0],
            [7, 0, 0, 7],
            [0, 7, 0, 31],
            [0, 31, 7, 38],
            [7, 38, 30, 38],
        ],
        'E' => &[
            [30, 0, 0, 0],
            [0, 0, 0, 38],
            [0, 19, 23, 19],
            [0, 38, 30, 38],
        ],
        'L' => &[[0, 0, 0, 38], [0, 38, 29, 38]],
        'R' => &[
            [0, 38, 0, 0],
            [0, 0, 24, 0],
            [24, 0, 30, 6],
            [30, 6, 30, 15],
            [30, 15, 24, 21],
            [24, 21, 1, 21],
            [15, 21, 30, 38],
        ],
        'T' => &[[0, 0, 32, 0], [16, 0, 16, 38]],
        'D' => &[
            [0, 0, 0, 38],
            [0, 0, 22, 0],
            [22, 0, 30, 8],
            [30, 8, 30, 30],
            [30, 30, 22, 38],
            [22, 38, 0, 38],
        ],
        _ => &[],
    }
}
pub fn wordmark() -> Image {
    const W: usize = 928;
    const H: usize = 100;
    let mut data = vec![0u8; W * H * 4];
    for (i, c) in "ACCELERATED".chars().enumerate() {
        for &[x1, y1, x2, y2] in glyph(c) {
            let p = |x: i32, y: i32| {
                Vec2::new(
                    10. + i as f32 * 83. + x as f32 * 2. + (38 - y) as f32 * 0.19,
                    12. + y as f32 * 2.,
                )
            };
            let a = p(x1, y1);
            let b = p(x2, y2);
            let d = b - a;
            for y in 0..H {
                for x in (i * 83)..((i + 1) * 83 + 8).min(W) {
                    let offset = Vec2::new(x as f32, y as f32) - a;
                    let t = (offset.dot(d) / d.length_squared()).clamp(0., 1.);
                    let distance = (offset - d * t).length();
                    let alpha = (5.7 - distance).clamp(0., 1.);
                    let idx = 4 * (y * W + x);
                    if (255. * alpha) as u8 > data[idx + 3] {
                        data[idx..idx + 4].copy_from_slice(&[238, 248, 255, (255. * alpha) as u8]);
                    }
                }
            }
        }
    }
    Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
