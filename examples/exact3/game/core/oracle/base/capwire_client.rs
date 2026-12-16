#[allow(dead_code)]
mod k {
    include!(env!("CAPWIRE_ABI"));
}
fn main() {
    let fault = std::env::var("GC_CAPWIRE_CONTROL").unwrap_or_default();
    let mut words = [u64::MAX; 300];
    if fault != "skip" {
        assert!(k::gc_capwire_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[25] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
