include!(env!("BINDINGS"));
use exact_canvas::list::*;
fn main() {
    let mut seed = 0x12345u32;
    let mut count = 0;
    for i in 0..4096 {
        let mut w = Writer::new();
        w.op(Op::MoveTo, &[1., 2.]);
        w.op(Op::Font, &[10., 400., 0., 100., 0., 0., 0., 0., 0., 115.]);
        if i % 3 != 0 {
            w.op(
                if i % 3 == 1 {
                    Op::StrokeText
                } else {
                    Op::FillText
                },
                &[0., 10., 1., 0., 65.],
            );
        }
        let mut bytes = w.finish();
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = seed as usize % bytes.len();
        if i % 2 == 1 {
            bytes[j] ^= (seed >> 16) as u8;
        }
        if i % 5 == 0 {
            bytes.truncate(j);
        }
        assert_eq!(ffi::canvas_draws_text(&bytes).unwrap(), draws_text(&bytes));
        count += 1;
    }
    println!("{count} text scans");
}
