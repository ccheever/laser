mod k {
    include!(concat!(env!("TMPDIR"), "/abi/shapes.rs"));
}
use exact_layout_shapes::*;
use exact_layout_unit::LayoutUnit as U;
fn main() {
    let raw = U::from_raw;
    for m in [-1, 0, 1, 192, 320, i32::MAX] {
        let mut s = PlacedShape::new(ShapeOutside::Circle {
            cx: raw(1280),
            cy: raw(1280),
            r: raw(320),
        });
        s.shape_margin = raw(m);
        let row = [1, 0, 0, m, 0, 1280, 1280, 320, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut buf = [0; 2];
        let n = k::sh_free_inline_segments(2560, 1280, 1344, &row, &[], &[], &mut buf).unwrap();
        let free = free_inline_segments(raw(2560), raw(1280), raw(1344), &[s]);
        assert_eq!(n, free.len() as u64);
        for (i, (a, b)) in free.into_iter().enumerate() {
            assert_eq!(buf[i], ((a.raw() as u64) << 32) | b.raw() as u64);
        }
    }
    println!("6 circle comparisons passed");
}
