#[allow(dead_code)]
mod k {
    include!(env!("PRESENTATION_ABI"));
}
fn main() {
    let fault = std::env::var("GC_PRESENTATION_CONTROL").unwrap_or_default();
    for n in [1, 2, 7, 64, 1_000, 64_000] {
        let mut words = [u64::MAX; 36];
        if fault != "skip" {
            assert!(k::gc_present_field_trace(n, &mut words).unwrap());
        }
        if fault == "replace" {
            words[5] ^= 1;
        }
        for word in words {
            println!("{word}");
        }
    }
    let mut words = [u64::MAX; 12];
    if fault != "skip" {
        assert!(k::gc_present_resize_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[5] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
