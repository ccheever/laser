#[allow(dead_code)]
mod k {
    include!(env!("CALLS_ABI"));
}

fn main() {
    let fault = std::env::var("GC_CALLS_CONTROL").unwrap_or_default();
    for (game, arg) in [
        (0, 0), (1, 0), (2, 0), (1, 1), (2, 1), (1, 7), (2, 7),
        (1, 64), (2, 64), (3, 0), (3, 1),
    ] {
        let mut words = [u64::MAX; 48];
        if fault != "skip" {
            assert!(k::gc_calls_trace(game, arg, &mut words).unwrap());
        }
        if fault == "replace" {
            words[46] ^= 1;
        }
        for word in words {
            println!("{word}");
        }
    }
}
