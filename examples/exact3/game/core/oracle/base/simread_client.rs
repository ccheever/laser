#[allow(dead_code)]
mod k {
    include!(env!("SIMREAD_ABI"));
}
fn main() {
    let fault = std::env::var("GC_SIMREAD_CONTROL").unwrap_or_default();
    let mut words = [u64::MAX; 64];
    if fault != "skip" {
        assert!(k::gc_simread_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[25] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
