use super::*;
use std::{hint::black_box, time::Instant};

// Measure checked decisions on valid, version-zero and truncated frames.
// Include creation and destruction of the original error on refusal.
#[test]
fn asset_admission() {
    let bytes: &[&[u8]] = &[
        b"EXASBND1\x01abcd",
        b"EXASBND1\0abcd",
        b"EXASBND1",
        b"EXASBND1\xffabcd",
    ];
    fn sample(inputs: &[&[u8]], k: bool) -> (u128, usize) {
        let now = Instant::now();
        let mut count = 0;
        let mut dst = [0u8; 128];
        for i in 0..100000 {
            let s = black_box(inputs[i % inputs.len()]);
            if k {
                let v = ffi::at_world_bundle(true, false, s, b"pkg", b"out", &mut dst).unwrap();
                assert!(v >= 0);
                count += black_box(&dst[..v as u32 as usize]).len();
            } else if let Err(e) = audit::verify_asset_bundle_magic(s, "pkg", Path::new("out")) {
                count += black_box(e.to_string()).len();
            }
        }
        (now.elapsed().as_nanos(), count)
    }
    if let Ok(arm) = std::env::var("WORLD_RSS") {
        assert_eq!(sample(bytes, arm == "k").1, sample(bytes, arm == "k").1);
        return;
    }
    for i in 0..9 {
        let a = sample(bytes, i % 2 != 0);
        let b = sample(bytes, i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        assert_eq!(r.1, k.1);
        println!(
            "PAIR{}",
            json!({"rust_ns":r.0,"k_ns":k.0,"rust_first":i%2==0,"error_bytes":k.1})
        );
    }
}
