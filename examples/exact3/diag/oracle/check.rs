mod k {
    include!(env!("BINDINGS"));
}
use exact_diag as reference;
fn main() {
    let mut x = 4921u32;
    let mut bytes = vec![];
    for _ in 0..1000 {
        let mut dst = [0; 71];
        assert_eq!(k::dg_revision(&bytes, &mut dst).unwrap(), 71);
        assert_eq!(reference::revision(&bytes).as_bytes(), dst);
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        bytes.push((x >> 16) as u8);
    }
    println!("1000 revisions matched");
}
