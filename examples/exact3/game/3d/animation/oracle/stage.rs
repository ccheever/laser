// Exact stage body with the record borrow and palette storage it consumes.
use crate::{bytes, Matrix};
struct Record(u32);
impl Record {
    fn view(&self) -> &Self {
        self
    }
    fn node_count(&self) -> u32 {
        self.0
    }
}
struct Model {
    record: Option<Record>,
    rest: Vec<Matrix>,
    nodes: Vec<u32>,
}
struct Instance {
    rows: Vec<Matrix>,
}
struct Palettes {
    models: Vec<Model>,
    instances: Vec<Option<Instance>>,
    draw_stride: u32,
    staged: Vec<u8>,
    runs: Vec<(u64, u64)>,
}
include!("stage_body.rs");
pub fn harvest() {
    let rows = |base: u32| {
        (0..7)
            .map(|n| {
                Matrix(std::array::from_fn(|i| {
                    std::array::from_fn(|j| f32::from_bits(base + n * 12 + (i * 4 + j) as u32))
                }))
            })
            .collect()
    };
    let mut p = Palettes {
        models: vec![Model {
            record: Some(Record(5)),
            rest: rows(0xc1000000),
            nodes: vec![3, 1],
        }],
        instances: vec![Some(Instance {
            rows: rows(0x3f000000),
        })],
        draw_stride: 4,
        staged: vec![0xa5; 6 * 4 * 48],
        runs: vec![],
    };
    for slot in [0, 1, 3, 5] {
        stage(&mut p, slot, 0, (slot < 3).then_some(0));
    }
    assert_eq!(p.runs.len(), 3);
    let mut out = p.staged;
    for (a, b) in p.runs {
        out.extend(a.to_le_bytes());
        out.extend(b.to_le_bytes());
    }
    std::fs::write("stage.bin", out).unwrap();
}
