// Included in the cache oracle only by check.sh bench. Run each sample
// in a fresh process. Both paths allocate, seal, open and check all bytes.
#[test]
fn envelope_bench() {
    use std::hint::black_box;
    let p = properties();
    let mut bytes = native(&p);
    bytes.resize(4096, 0x37);
    let k = std::env::var("GV_BENCH").unwrap() == "k";
    let seal = if k { adapter::seal } else { reference::seal };
    let open = if k { adapter::open } else { reference::open };
    let start = std::time::Instant::now();
    for i in 0..2048u32 {
        bytes[32..36].copy_from_slice(&i.to_le_bytes());
        let sealed = seal(black_box(&bytes), &p);
        assert_eq!(open(black_box(&sealed), &p).unwrap(), bytes);
    }
    let elapsed = start.elapsed().as_nanos();
    let kib = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines().find_map(|line| {
                line.strip_prefix("VmHWM:")?
                    .split_whitespace()
                    .next()?
                    .parse::<u64>()
                    .ok()
            })
        })
        .unwrap_or_default();
    println!("envelope {elapsed} {kib}");
}
