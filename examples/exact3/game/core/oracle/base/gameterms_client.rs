#[allow(dead_code)]
mod k { include!(env!("GAMETERMS_ABI")); }
fn main() {
    let input = std::fs::read_to_string("gameterms-input.txt").unwrap();
    let src: Vec<u64> = input.split_whitespace().map(|x| x.parse().unwrap()).collect();
    assert_eq!(src.len(),128);
    let fault = std::env::var("GC_GAMETERMS_CONTROL").unwrap_or_default();
    let mut dst = [u64::MAX; 215];
    if fault != "skip" {
        assert!(k::gc_gameterms_trace(&src, &mut dst).unwrap());
    }
    if fault == "replace" { dst[6] ^= 1; }
    for word in dst { println!("{word}"); }
}
