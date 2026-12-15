include!("abi/gr.rs");
fn bench(data: &[u8]) {
    use std::{hint::black_box, time::Instant};
    println!("pair,rust_ns,k_ns,bytes_per_call,calls");
    for pair in 0..11 {
        let mut ns = [0; 2];
        let mut sums = [0u64; 2];
        for j in 0..2 {
            let i = j ^ (pair & 1);
            let start = Instant::now();
            for _ in 0..10000 {
                let b = black_box(data);
                let h = if i == 0 {
                    digest(b)
                } else {
                    ffi::gr_digest(b).unwrap()
                };
                sums[i] = sums[i].wrapping_add(black_box(h));
            }
            ns[i] = start.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        println!("{pair},{},{},{},10000", ns[0], ns[1], data.len());
    }
}
