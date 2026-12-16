use contract_lower::rows::Place;
use contract_syntax::Span;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    for round in 0..7 {
        let mut pair = [0u128; 2];
        let mut sums = [0u64; 2];
        for side in [round % 2, 1 - round % 2] {
            let start = Instant::now();
            let mut output = [0; 6];
            for i in 0..200000u32 {
                let v = black_box(i.wrapping_mul(1664525));
                if side == 0 {
                    let p = Place::plain(Span::at(v, 3, 9, 0));
                    output = [
                        p.row.line,
                        p.at.line,
                        p.literal.line,
                        p.element as _,
                        p.order as _,
                        p.index as _,
                    ];
                } else {
                    assert_eq!(cl_ffi::ffi::cl_rows_plain(v, &mut output).unwrap(), 6);
                }
                sums[side] += black_box(output).iter().map(|&x| x as u64).sum::<u64>();
            }
            pair[side] = start.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        println!("plain-place 200000 {} {} {}", pair[0], pair[1], sums[0]);
    }
}
