#[allow(dead_code)]
mod k {
    include!(env!("OWNER_ABI"));
}
fn main() {
    let fault = std::env::var("GC_OWNER_CONTROL").unwrap_or_default();
    let mut words = [u32::MAX; 256];
    if fault != "skip" {
        assert!(k::gc_owner_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[25] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
