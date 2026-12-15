use exact_game_asset::model_picture::Encoding;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("S"), "/abi/asset.rs"));
fn sample(k: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0;
    for i in 0..200000 {
        let enc = black_box(Encoding::PRIORITY[i % 4]);
        let side = black_box(256 << (i % 3));
        sum += if k {
            ga_chain_bytes(enc as u32, side).unwrap()
        } else {
            enc.chain_bytes(side) as u64
        };
    }
    (start.elapsed().as_nanos(), sum)
}
// The pinned optimized profile enables overflow checks. Verify the
// operation reported by K as well as all successful values.
fn size_edges() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut counts = [0usize; 3];
    for side in [
        1_859_775_393u32,
        1_859_775_394,
        1_900_000_000,
        (1 << 31) - 1,
        1 << 31,
        u32::MAX,
    ] {
        for enc in Encoding::PRIORITY {
            for chain in [false, true] {
                let value = std::panic::catch_unwind(|| {
                    if chain {
                        enc.chain_bytes(side)
                    } else {
                        enc.level_bytes(side)
                    }
                });
                let expected = match value {
                    Ok(v) => {
                        let size = if chain {
                            ga_chain_bytes(enc as _, side)
                        } else {
                            ga_level_bytes(enc as _, side)
                        };
                        assert_eq!(size.unwrap(), v as u64);
                        0
                    }
                    Err(e) => {
                        let text = e
                            .downcast_ref::<String>()
                            .map(String::as_str)
                            .or_else(|| e.downcast_ref::<&str>().copied())
                            .unwrap_or("");
                        match text {
                            "attempt to multiply with overflow" => 1,
                            "attempt to add with overflow" => 2,
                            _ => std::panic::resume_unwind(e),
                        }
                    }
                };
                assert_eq!(ga_mip_overflow(enc as _, side, chain).unwrap(), expected);
                counts[expected as usize] += 1;
            }
        }
    }
    std::panic::set_hook(hook);
    eprintln!("release size cases [value, multiply, add] {counts:?}");
}
fn main() {
    size_edges();
    println!("pair,rust_ns,k_ns,checksum");
    for pair in 0..12 {
        let mut a = sample(pair % 2 != 0);
        let mut b = sample(pair % 2 == 0);
        if pair % 2 != 0 {
            std::mem::swap(&mut a, &mut b);
        }
        assert_eq!(a.1, b.1);
        if pair != 0 {
            println!("{pair},{},{},{}", a.0, b.0, a.1);
        }
    }
    extern "C" {
        fn process_peak_kib() -> u64;
    }
    // The C helper has no parameters or borrowed data.
    let kib = unsafe { process_peak_kib() };
    assert_ne!(kib, 0);
    eprintln!("VmHWM: {kib} KiB");
}
