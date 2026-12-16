#[allow(dead_code)]
mod k { include!(env!("PUBSHAPE_ABI")); }
fn main() {
    let input = std::fs::read_to_string("pubshape-input.txt").unwrap();
    let src: Vec<u64> = input.split_whitespace().map(|x| x.parse().unwrap()).collect();
    assert_eq!(src.len(),28);
    let fault = std::env::var("GC_PUBSHAPE_CONTROL").unwrap_or_default();
    let mut dst = [u64::MAX; 65];
    if fault != "skip" {
        assert!(k::gc_pubshape_trace(&src, &mut dst).unwrap());
    }
    if fault == "replace" { dst[6] ^= 1; }
    for word in dst { println!("{word}"); }
}
