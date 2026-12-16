use std::hint::black_box;
use std::time::Instant;

fn main() {
    if std::env::args().nth(1).is_none() {
        for count in COUNTS {
            for i in 0..count {
                for failed in [false, true] {
                    let cell = reference::mutation_cell(count, i, failed);
                    println!("cell {count} {i} {} {cell}", u32::from(failed));
                }
            }
        }
        return;
    }
    for sample in 0..9 {
        let mut ns = [0; 2];
        let mut sums = [0; 2];
        for arm in [sample%2, 1-sample%2] {
            let start = Instant::now();
            for k in 0..1000000u32 {
                let base = black_box(k >> 4);
                let index = black_box(k & 255);
                let failed = black_box(k & 1 == 0);
                sums[arm] += black_box(if arm == 0 {
                    reference::mutation_cell(base as usize, index as usize, failed) as u64
                } else {
                    ffi::cp_data_mutation_cell(base, index, failed).unwrap()
                });
            }
            ns[arm] = start.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        println!("{} {} {}", ns[0], ns[1], sums[0]);
    }
}
