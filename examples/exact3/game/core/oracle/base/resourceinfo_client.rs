#[allow(dead_code)]
mod k { include!(env!("RESOURCEINFO_ABI")); }
fn main() {
    let input = std::fs::read_to_string("resourceinfo-input.txt").unwrap();
    let src: Vec<u64> = input.split_whitespace().map(|x| x.parse().unwrap()).collect();
    assert_eq!(src.len(),6);
    let fault = std::env::var("GC_RESOURCEINFO_CONTROL").unwrap_or_default();
    let mut dst = [u64::MAX; 111];
    if fault != "skip" {
        assert!(k::gc_resourceinfo_trace(&src, &mut dst).unwrap());
    }
    if fault == "replace" { dst[6] ^= 1; }
    for word in dst { println!("{word}"); }
}
