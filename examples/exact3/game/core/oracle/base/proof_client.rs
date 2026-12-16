#[allow(dead_code)]
mod k {
    include!(env!("PROOF_ABI"));
}
fn main() {
    let fault = std::env::var("GC_PROOF_CONTROL").unwrap_or_default();
    let mut words = [u64::MAX; 120];
    if fault != "skip" {
        assert!(k::gc_proof_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[25] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
