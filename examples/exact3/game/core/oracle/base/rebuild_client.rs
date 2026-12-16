#[allow(dead_code)]
mod k {
    include!(env!("REBUILD_ABI"));
}
fn main() {
    let fault = std::env::var("GC_REBUILD_CONTROL").unwrap_or_default();
    for children in [0, 1, 2, 5, 9, 17] {
        let mut words = [u64::MAX; 12];
        if fault != "skip" {
            assert!(k::gc_rebuild_trace(children, &mut words).unwrap());
        }
        if fault == "replace" {
            words[6] ^= 1;
        }
        for word in words {
            println!("{word}");
        }
    }
}
