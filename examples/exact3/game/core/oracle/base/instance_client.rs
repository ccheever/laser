#[allow(dead_code)]
mod k {
    include!(env!("INSTANCE_ABI"));
}
fn main() {
    let fault = std::env::var("GC_INSTANCE_CONTROL").unwrap_or_default();
    let mut words = [u32::MAX; 576];
    if fault != "skip" {
        assert!(k::gc_instance_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[25] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
