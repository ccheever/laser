#[allow(dead_code)]
mod k {
    include!(env!("PENDING_ABI"));
}
fn main() {
    let fault = std::env::var("GC_PENDING_CONTROL").unwrap_or_default();
    for phase in 0..3 {
        let mut words = [u64::MAX; 24];
        if fault != "skip" {
            assert!(k::gc_pending_trace(phase, &mut words).unwrap());
        }
        if fault == "replace" {
            words[10] ^= 1;
        }
        for word in words {
            println!("{word}");
        }
    }
}
