// Placed beside private present::queued. Both arms consume the same
// Result, flag and observable (class, pending fence, retained image).
#[test]
fn walk_benchmark() {
    use std::hint::black_box;
    let stream = [
        Ok(false),
        Ok(true),
        Err(R::ERROR_OUT_OF_DATE_KHR),
        Err(R::ERROR_SURFACE_LOST_KHR),
        Err(R::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT),
        Err(TIMING_QUEUE_FULL),
        Err(R::ERROR_OUT_OF_HOST_MEMORY),
        Err(R::ERROR_OUT_OF_DEVICE_MEMORY),
        Err(R::ERROR_DEVICE_LOST),
        Err(R::ERROR_UNKNOWN),
    ];
    let k = std::env::var("GV_ARM").unwrap() == "K";
    let start = Instant::now();
    let mut checksum = 0u64;
    for i in 0..100_000 {
        for result in stream {
            let value = black_box(result);
            let fence = black_box(i & 1);
            let (class, pending, retained) = if k {
                let mut q = [
                    value.is_err() as u64,
                    value.err().unwrap_or_default().as_raw() as u32 as u64,
                    fence,
                    0,
                    0,
                ];
                let code = bridge::gv_present_queued(&mut q).unwrap();
                (code, q[3], q[4])
            } else {
                let code = queued(value);
                (
                    code as u32,
                    if code == Queued::No { 0 } else { fence },
                    (code == Queued::No) as u64,
                )
            };
            checksum = checksum
                .wrapping_mul(31)
                .wrapping_add(class as u64 + pending * 4 + retained * 8);
        }
    }
    println!(
        "walk-bench {} {} {}",
        stream.len() * 100_000,
        checksum,
        start.elapsed().as_nanos()
    );
}
