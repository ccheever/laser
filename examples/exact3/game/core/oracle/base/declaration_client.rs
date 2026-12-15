#[allow(dead_code)]
mod k {
    include!(env!("DECL_ABI"));
}

fn main() {
    let fault = std::env::var("GC_DECL_CONTROL").unwrap_or_default();
    for n in [1, 2, 7, 64] {
        let mut words = [u64::MAX; 36];
        if fault != "skip" {
            assert!(k::gc_decl_trace(n, &mut words).unwrap());
        }
        if fault == "replace" {
            words[14] ^= 1;
        }
        for word in words {
            println!("{word}");
        }
    }
}
