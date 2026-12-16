#[allow(dead_code)]
mod k { include!(env!("TICKETS_ABI")); }
fn main() {
    let input = std::fs::read_to_string("tickets-input.txt").unwrap();
    let src: Vec<u64> = input.split_whitespace().map(|x| x.parse().unwrap()).collect();
    assert_eq!(src.len(),948);
    let fault = std::env::var("GC_TICKETS_CONTROL").unwrap_or_default();
    let mut dst = [u64::MAX; 1422];
    if fault != "skip" {
        assert!(k::gc_tickets_trace(&src, &mut dst).unwrap());
    }
    if fault == "replace" { dst[6] ^= 1; }
    for word in dst { println!("{word}"); }
}
