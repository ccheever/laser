use exact_layout::{DeterministicShaper, LayoutUnit, TextStyle};
use exact_text::{
    items::Items,
    lines::{LineOffer, Prepared, Settings},
};
use std::hint::black_box;
use std::time::Instant;

fn workload(p: &Prepared) -> i64 {
    let mut sum = 0;
    for width in [120, 160, 220, 400] {
        let w = LayoutUnit::from_raw(width * 64);
        let m = p.measure_block(LineOffer::width(black_box(w)), None);
        assert!(m.is_exact());
        let m = m.into_inner();
        let tight = p
            .tight_width_exact(w, LayoutUnit::from_raw(1), None)
            .unwrap();
        sum += m.line_count as i64
            + i64::from(m.max_line_width.raw())
            + i64::from(m.height.raw())
            + i64::from(tight.raw());
    }
    sum
}

fn main() {
    let mut sh = DeterministicShaper { em: 10. };
    let p = Prepared::new(
        &Items::plain("Hello world foo bar baz qux quux"),
        &[TextStyle::default()],
        Settings::default(),
        &mut sh,
    )
    .unwrap();
    let check = workload(&p);
    let mut batch = || {
        for _ in 0..100 {
            assert_eq!(black_box(workload(black_box(&p))), check);
        }
    };
    batch();
    // MEMORY
    let start = Instant::now();
    batch();
    println!("{} {}", start.elapsed().as_nanos(), check);
}
