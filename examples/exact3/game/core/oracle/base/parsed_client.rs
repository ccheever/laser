#[allow(dead_code)]
mod k { include!(env!("PARSED_ABI")); }
fn main() {
    let input = std::fs::read_to_string("parsed-input.txt").unwrap();
    let mut xs = input.split_whitespace();
    let fault = std::env::var("GC_PARSED_CONTROL").unwrap_or_default();
    for _ in 0..6 {
        let n: usize = xs.next().unwrap().parse().unwrap();
        let bytes: Vec<u8> = (0..n).map(|_| xs.next().unwrap().parse().unwrap()).collect();
        let mut dst = [u64::MAX; 52];
        if fault != "skip" {
            assert!(k::gc_parsed_trace(&bytes, &mut dst).unwrap());
        }
        if fault == "replace" { dst[21] ^= 1; }
        for word in dst { println!("{word}"); }
    }
    assert!(xs.next().is_none());
}
