// The same ABI call as the adapter. Use process CPU time to exclude
// descheduling on a shared host. Both supported systems have POSIX clock().
use std::hint::black_box;
use std::os::raw::c_long;

unsafe extern "C" {
    fn clock() -> c_long;
}

fn now() -> c_long {
    let ticks = unsafe { clock() };
    assert!(ticks >= 0);
    ticks
}

fn measure(count: u32) -> f64 {
    let rows: Vec<_> = (0..count).flat_map(|i| [0, i, 100 + i, 0]).collect();
    let mut dst = vec![0; rows.len()];
    let run = |out: &mut [u32]| {
        let n =
            cl_ffi::cl_sites_record_bindings(7, true, false, black_box(&rows), &[], black_box(out))
                .unwrap();
        assert_eq!(n as usize, rows.len());
    };
    run(&mut dst);
    for (i, row) in (0..count).zip(dst.chunks_exact(4)) {
        assert_eq!(row, [0, 7, i, 100 + i]);
    }
    let mut samples = [0.0; 5];
    for sample in &mut samples {
        let start = now();
        let mut repeats = 0u32;
        loop {
            run(&mut dst);
            repeats += 1;
            let elapsed = now() - start;
            if elapsed >= 8000 {
                *sample = elapsed as f64 / f64::from(repeats);
                break;
            }
        }
    }
    samples.sort_by(f64::total_cmp);
    println!("BINDINGS {count} median_us {}", samples[2]);
    samples[2] / f64::from(count)
}

fn main() {
    let small = measure(2048);
    let large = measure(32768);
    // Compare per-row cost across 16x more distinct keys. Allow for caches
    // and timer variation. A full scan per insert grows by about 16x here.
    assert!(
        large <= 2.5 * small,
        "per-row cost grew by {}x",
        large / small
    );
}
