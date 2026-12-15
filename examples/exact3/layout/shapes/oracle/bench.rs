use super::*;
#[cfg(not(harvest))]
use std::hint::black_box;
#[cfg(not(harvest))]
use std::time::Instant;

pub fn mixed() -> Vec<PlacedShape> {
    let shapes = [
        ShapeOutside::Circle {
            cx: unit(220),
            cy: unit(480),
            r: unit(150),
        },
        ShapeOutside::Ellipse {
            cx: unit(600),
            cy: unit(512),
            rx: unit(200),
            ry: unit(350),
        },
        ShapeOutside::Inset {
            rect: LayoutRect {
                x: unit(875),
                y: unit(135),
                width: unit(200),
                height: unit(775),
            },
            radii: [LayoutSize {
                width: unit(95),
                height: unit(120),
            }; 4],
        },
        ShapeOutside::Polygon {
            points: [
                (1130, 100),
                (1640, 100),
                (1640, 870),
                (1460, 870),
                (1460, 400),
                (1320, 400),
                (1320, 870),
                (1130, 870),
            ]
            .map(|(x, y)| LayoutPoint {
                x: unit(x),
                y: unit(y),
            })
            .into(),
            even_odd: false,
        },
        ShapeOutside::AlphaMask {
            width: 12,
            height: 16,
            threshold: 127,
            data: (0..192).map(|i| ((i * 37 + 19) % 256) as u8).collect(),
        },
    ];
    shapes
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            let mut shape = PlacedShape::new(s);
            shape.shape_margin = unit(13);
            if i == 4 {
                shape.origin.x = unit(1700);
            }
            shape
        })
        .collect()
}

#[cfg(not(harvest))]
fn mix(h: u64, word: u64) -> u64 {
    h.rotate_left(7).wrapping_mul(0x100000001b3) ^ word
}

#[cfg(not(harvest))]
pub fn measure(mode: &str) {
    let shapes = mixed();
    let batch = Batch::encode(&shapes);
    let use_k = match mode {
        "k" => true,
        "rust" => false,
        _ => panic!("unknown benchmark"),
    };
    let mut work = [0u64; 64];
    let mut hash = 0u64;
    let start = Instant::now();
    for _ in 0..4096 {
        for j in 0..16 {
            let top = black_box(64 * j);
            let bottom = top + 64;
            if use_k {
                let n = batch.free(2560, top, bottom, &mut work);
                assert!(n <= work.len() as u64);
                hash = mix(hash, n);
                for &pair in &work[..n as usize] {
                    hash = mix(hash, pair);
                }
                hash = mix(hash, batch.next(top) as u64);
            } else {
                let gaps = exact_layout_shapes::free_inline_segments(
                    unit(2560),
                    unit(top),
                    unit(bottom),
                    &shapes,
                );
                hash = mix(hash, gaps.len() as u64);
                for (a, b) in gaps {
                    hash = mix(hash, ((a.raw() as u64) << 32) | b.raw() as u64);
                }
                let next = exact_layout_shapes::next_band_y(unit(top), &shapes);
                hash = mix(hash, next.map_or(i32::MIN, LayoutUnit::raw) as u64);
            }
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), black_box(hash));
}
