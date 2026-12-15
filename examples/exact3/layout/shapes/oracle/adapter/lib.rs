// The scratch workspace supplies only the public data declarations from Rust.
use exact_layout_unit::{LayoutPoint, LayoutRect, LayoutSize, LayoutUnit};
include!("types.rs");
include!("batch.rs");
#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("SHAPE_ABI"), "/library.rs"));
}

impl PlacedShape {
    pub fn new(shape: ShapeOutside) -> Self {
        let kind = match &shape {
            ShapeOutside::Inset { .. } => 0,
            ShapeOutside::Circle { .. } => 1,
            ShapeOutside::Ellipse { .. } => 2,
            ShapeOutside::Polygon { .. } => 3,
            ShapeOutside::AlphaMask { .. } => 4,
        };
        let row = k::sh_new(kind).unwrap();
        eprintln!("shapes-k new");
        Self {
            shape,
            origin: LayoutPoint {
                x: LayoutUnit::from_raw(row.ox),
                y: LayoutUnit::from_raw(row.oy),
            },
            shape_margin: LayoutUnit::from_raw(row.margin),
            wrap_flow: match row.flow {
                0 => WrapFlow::Both,
                1 => WrapFlow::Start,
                2 => WrapFlow::End,
                3 => WrapFlow::Clear,
                _ => panic!("invalid K flow"),
            },
        }
    }
}

pub fn free_inline_segments(
    container_inline: LayoutUnit,
    band_top: LayoutUnit,
    band_bottom: LayoutUnit,
    shapes: &[PlacedShape],
) -> Vec<(LayoutUnit, LayoutUnit)> {
    let batch = Batch::encode(shapes);
    let mut work = vec![0u64; 1];
    loop {
        let n = k::sh_free_inline_segments(
            container_inline.raw(),
            band_top.raw(),
            band_bottom.raw(),
            &batch.rows,
            &batch.points,
            &batch.data,
            &mut work,
        )
        .unwrap();
        match n >> 32 {
            0 => {
                eprintln!("shapes-k band");
                return work[..n as usize]
                    .iter()
                    .map(|word| {
                        (
                            LayoutUnit::from_raw((word >> 32) as i32),
                            LayoutUnit::from_raw(*word as i32),
                        )
                    })
                    .collect();
            }
            1 => {
                let need = n as u32 as usize;
                assert!(need > work.len());
                work.resize(
                    need.max(work.len().saturating_mul(2).min(u32::MAX as usize)),
                    0,
                );
            }
            status => panic!("K refused shape input, status {status}"),
        }
    }
}

pub fn next_band_y(y: LayoutUnit, shapes: &[PlacedShape]) -> Option<LayoutUnit> {
    let batch = Batch::encode(shapes);
    let edge = k::sh_next_band_y(y.raw(), &batch.rows, &batch.points, &batch.data).unwrap();
    let v = i32::try_from(edge).expect("K refused shape input");
    eprintln!("shapes-k edge");
    (v != i32::MIN).then(|| LayoutUnit::from_raw(v))
}
