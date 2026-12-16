#[allow(dead_code)]
mod k {
    include!(env!("TYPED_ABI"));
}
fn main() {
    let fault = std::env::var("GC_TYPED_CONTROL").unwrap_or_default();
    let mut words = [u64::MAX; 144];
    if fault != "skip" {
        assert!(k::gc_typed_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[25] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
