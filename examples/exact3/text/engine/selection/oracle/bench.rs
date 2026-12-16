use std::hint::black_box;
use std::time::Instant;

struct SpacedHyphen { cell: usize, width: f64 }

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let mut sum = 0.0;
    let start = Instant::now();
    for i in 0..2_000_000 {
        let a = black_box([i as f64 / 128., 3., 2., 6., 10., 4., 7., 1., 2., 15.]);
        let soft = i & 1 != 0;
        let extend = i & 2 != 0;
        sum += if k {
            engine_k::te_offer(&a, soft, extend,cfg!(target_arch="aarch64")).unwrap()
        } else {
            let h = SpacedHyphen {cell: 1, width: a[9]};
            te_width(a[0],a[1],&a[2..5],&[0.,0.,a[5],a[6]],
                     &[0.,0.,a[7],a[8]],soft,extend.then_some(&h)).unwrap()
        };
    }
    println!("{} {}", start.elapsed().as_nanos(), black_box(sum));
}
