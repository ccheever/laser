#[allow(dead_code)]
mod k {
    include!(env!("ARGS_ABI"));
}

fn main() {
    let fault = std::env::var("GC_ARGS_CONTROL").unwrap_or_default();
    for seed in [0, 1, 0x8000000000000000, u64::MAX] {
        let mut words = [u64::MAX; 48];
        if fault != "skip" {
            assert!(k::gc_args_trace(seed, &mut words).unwrap());
        }
        if fault == "replace" {
            words[14] ^= 1;
        }
        for word in words {
            println!("{word}");
        }
    }
}
