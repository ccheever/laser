#[allow(dead_code)]
mod k {
    include!(env!("CAMERA_ABI"));
}
fn main() {
    let fault = std::env::var("GC_CAMERA_CONTROL").unwrap_or_default();
    let mut words = [u32::MAX; 96];
    if fault != "skip" {
        assert!(k::gc_camera_trace(&mut words).unwrap());
    }
    if fault == "replace" {
        words[25] ^= 1;
    }
    for word in words {
        println!("{word}");
    }
}
