extern crate alloc;
use exact_core::{layout_seam, style_ir::range, CoreFault};
#[path = "private_face.rs"]
mod face;
#[path = "private_range.rs"]
mod private_range;
use std::io::Write;

fn save(name: &str, data: &[u8]) {
    std::fs::File::create(format!("{name}.bin"))
        .unwrap()
        .write_all(data)
        .unwrap();
}
mod literal;
mod marks;
mod extensions;
mod named;
fn main() {
    marks::collect();
    extensions::collect();
    named::collect();
    named::start::collect();
    literal::collect();
    literal::values();
    let mut data = vec![];
    let end = f64::from(range::FONT_SIZE_END);
    let mut sizes = vec![
        0.,
        -0.,
        f64::from_bits(1),
        -f64::from_bits(1),
        -1.,
        -0.5,
        0.5 / 64.,
        (0.5f64 / 64.).next_down(),
        1. / 64.,
        16.,
        17.6f32.into(),
        17.6,
        1. / 256.,
        -1. / 64.,
        i32::MAX as f64 / 64.,
        end - 0.25,
        end - 1. / 64.,
        end + 1. / 64.,
        end,
        end.next_up(),
        end + 0.25,
        f32::MAX.into(),
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let mut seed = 0x51e9u32;
    for _ in 0..256 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        sizes.push((seed % 220_000_000) as f64 / 64. + ((seed >> 24) as f64) / 16384.);
    }
    for p in sizes {
        data.extend(p.to_le_bytes());
        let (packed, points) = match range::font_size(p) {
            Err(CoreFault::LayoutRefused(layout_seam::LayoutRefusalKey::FontRange)) => (1 << 63, 0),
            Err(f) => panic!("{f:?}"),
            Ok(v) => (
                ((v.units as u64) << 32) | v.precise as u64,
                private_range::points(v.units, v.precise).to_bits(),
            ),
        };
        data.extend(packed.to_le_bytes());
        data.extend(points.to_le_bytes());
    }
    save("range", &data);
    data.clear();
    for a in [
        0.,
        -0.,
        1.,
        16.,
        3355443.,
        3355443.25,
        f32::MAX,
        f32::INFINITY,
        f32::NAN,
    ] {
        for b in [
            0.,
            -1.,
            1.,
            10.,
            10. + 8. * f32::EPSILON,
            33554430.,
            33554432.,
            -33554432.,
            f32::MAX,
            f32::NAN,
        ] {
            data.extend(a.to_le_bytes());
            data.extend(b.to_le_bytes());
            data.extend(
                private_range::em_length(a, b)
                    .map(|v| u64::from(v.to_bits()))
                    .unwrap_or(1 << 63)
                    .to_le_bytes(),
            );
        }
    }
    save("em", &data);
    data.clear();
    for family in [0, 1, 0x102, 65535] {
        for slant in [0, 255] {
            for numeric in [0, 123] {
                for ink in [0, 1, 2, 4, 8, 16, 24, 255] {
                    let f = face::TextFace {
                        family,
                        slant,
                        numeric,
                    };
                    let mut row = vec![];
                    f.encode(ink, 0x0123cdfe, &mut row);
                    assert_eq!(f.wire_size(ink), row.len());
                    data.extend(family.to_le_bytes());
                    data.extend([slant, numeric, ink, row.len() as u8]);
                    row.resize(10, 0xa5);
                    data.extend(row);
                }
            }
        }
    }
    save("face", &data);
}
