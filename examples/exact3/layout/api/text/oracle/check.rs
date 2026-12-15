mod shape;
use exact_layout::*;

mod stock {
    include!(env!("LINE_FIXTURE"));
}

fn capture(record: &LineRecord) {
    let b = record.bounds();
    println!("{:?}", [record.origin.x.raw(), record.origin.y.raw(), record.height.raw(),
        record.used.raw(), b.x.raw(), b.y.raw(), b.width.raw(), b.height.raw()]);
}

fn main() {
    shape::cases();
    stock::typed_lines_preserve_the_canonical_payload_and_refuse_changed_fields();
    let mut x = 132749u32;
    let mut unit = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        LayoutUnit::from_raw(x as i32)
    };
    for _ in 0..12 {
        capture(&LineRecord { origin: LayoutPoint{x:unit(), y:unit()}, used:unit(),
            height:unit(), ..Default::default() });
    }
}
