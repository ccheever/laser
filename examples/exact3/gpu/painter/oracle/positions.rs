use super::vector;
use crate::private_glyph::*;
use exact_gpu_painter::Color;
use std::collections::HashMap;
use std::sync::Arc;
struct Raster(u32);
impl GlyphRasterizer for Raster {
    fn rasterize(&mut self, _: u32, _: u16, _: u32) -> Option<GlyphBitmap> {
        self.0 += 1;
        Some(GlyphBitmap {
            width: 3,
            height: 4,
            bearing_x: -1,
            bearing_y: 3,
            format: GlyphFormat::Alpha8,
            pixels: vec![255; 12],
        })
    }
}
pub fn cases() {
    for size in [0.5f32, 14., 48., 96.] {
        for decorations in [0, 1, 2, 3] {
            let mut run = ExglRun {
                face_index: 2,
                size_bits: size.to_bits(),
                decorations,
                ..Default::default()
            };
            let mut src = vec![
                0.5f32.to_bits(),
                (-5.75f32).to_bits(),
                0.25f32.to_bits(),
                1f32.to_bits(),
                2f32.to_bits(),
                size.to_bits(),
                decorations as u32,
            ];
            for (gid, x, y, advance) in [(1, -2.5, 0., 0.), (2, 1.25, 1.5, 3.), (1, 2., -0.25, -2.)]
            {
                run.glyphs.push(ExglGlyph {
                    gid,
                    x,
                    y,
                    advance,
                    source_start: 0,
                    source_end: 0,
                });
                src.extend([x.to_bits(), y.to_bits(), advance.to_bits()]);
            }
            let doc = ExglDoc {
                lines: vec![ExglLine {
                    origin_x: 0.25,
                    origin_y: 1.,
                    baseline: 2.,
                    runs: vec![run],
                    ..Default::default()
                }],
                ..Default::default()
            };
            let mut rast = Raster(0);
            let (glyphs, decos) = prepare_doc(
                [0.5, -5.75],
                &doc,
                Color {
                    r: 80,
                    g: 90,
                    b: 100,
                    a: 255,
                },
                &mut rast,
                &mut HashMap::new(),
            );
            let mut answer = vec![rast.0];
            for g in glyphs {
                answer.extend([g.screen_x.to_bits(), g.screen_y.to_bits()]);
            }
            for d in decos {
                answer.extend([d.x, d.y, d.w, d.h].map(f32::to_bits));
            }
            vector(16, &src, 0, 0, Some(answer));
        }
    }
    let mut clip = crate::private_raster::SparseStripMask::default();
    for y in 0..6 {
        clip.run(0, y, 2, 127);
        clip.run(2, y, 4, 255);
    }
    let words = |m: &crate::private_raster::SparseStripMask| {
        let mut v = vec![0; 10];
        for s in &m.spans {
            v.extend([s.x, s.y, s.width, s.bytes.len() as u32]);
            v.extend(s.bytes.iter().copied().map(u32::from));
        }
        v
    };
    for rgba in [false, true] {
        for (x, y) in [(-1., 1.), (0., -2.), (7., 0.), (1.75, 2.)] {
            for n in [0, 6, 12, 48] {
                let b = GlyphBitmap {
                    width: 3,
                    height: 4,
                    bearing_x: 0,
                    bearing_y: 0,
                    format: if rgba {
                        GlyphFormat::Rgba8
                    } else {
                        GlyphFormat::Alpha8
                    },
                    pixels: (0..n).map(|i| (i * 73 % 256) as u8).collect(),
                };
                let g = PreparedGlyph {
                    key: GlyphKey {
                        face_index: 1,
                        gid: 7,
                        size_bits: 0,
                    },
                    screen_x: x,
                    screen_y: y,
                    color: [0.5; 4],
                    bitmap: Arc::new(b),
                };
                let mut src = vec![n, rgba as u32, x.to_bits(), y.to_bits(), 3, 4, 5, 5];
                src.extend(words(&clip));
                let answer = match clip_glyph_to_mask(&g, &clip, 5, 5) {
                    None => vec![],
                    Some(ClippedGlyph::Alpha { mask, .. } | ClippedGlyph::Color { mask, .. }) => {
                        words(&mask)
                    }
                };
                vector(17, &src, 0, 0, Some(answer));
            }
        }
    }
}
