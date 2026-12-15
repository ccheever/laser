// Run this identical driver over the stock crate and the installed adapter.
use exact_pkg_clipboard::ClipboardTempTracker;
use std::{path::PathBuf, time::Instant};

fn main() {
    let mut timings = vec![];
    for n in [1000, 2000, 3000, 6000] {
        let input: Vec<_> = (0..n)
            .rev()
            .map(|i| PathBuf::from(format!("file-{i:06}")))
            .collect();
        let mut samples = vec![];
        for _ in 0..5 {
            let mut t = ClipboardTempTracker::default();
            let keys = input.clone();
            let start = Instant::now();
            for k in keys {
                t.track(k, u64::MAX);
            }
            samples.push(start.elapsed().as_nanos() as u64);
            assert!(t.paths().iter().eq(input.iter().rev()));
        }
        samples.sort_unstable();
        timings.push((n, samples[2]));
    }
    // No actual files for the stress run. Every spelling contains NUL.
    let mut t = ClipboardTempTracker::default();
    let key = |i: usize| PathBuf::from(format!("x\0/{:04}/y", i % 4093));
    let mut trace = vec![];
    for i in 0..8192 {
        let mut k = key(i * 71);
        if i % 3 == 0 {
            k.push(".");
        }
        t.track(k, ((i % 11) as u64) << 32 | i as u64);
        if i % 4 == 0 {
            trace.push(t.discard(&key(i * 137)) as usize);
        }
        if i % 512 == 511 {
            trace.push(t.sweep_expired(((i % 7) as u64) << 32 | i as u64));
            println!("{:?}", t.paths());
        }
    }
    trace.push(t.destroy());
    trace.push(t.paths().len());
    trace.push(t.destroy());
    println!("{trace:?}");
    // discard must use the supplied spelling even when an equivalent key
    // ending in a slash was retained. Only touch this driver's own file.
    let p = std::env::temp_dir().join(format!("discard-{}", std::process::id()));
    std::fs::File::create_new(&p).unwrap();
    let mut alias = p.clone();
    alias.push("");
    t.track(alias, 10);
    assert!(t.discard(&p));
    assert!(!p.exists());
    println!("{}", serde_json::to_string(&timings).unwrap());
}
