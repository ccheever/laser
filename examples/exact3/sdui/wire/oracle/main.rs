mod k {
    include!(concat!(env!("TMPDIR"), "/abi/wire.rs"));
    #[link(name="wire", kind="static")]
    unsafe extern "C" {}
}
use exact_sdui_wire::*;
fn random(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}
fn main() {
    let mut x = 0x1210;
    let mut buf = vec![];
    for _ in 0..=1024 {
        assert_eq!(compute_skeleton_id(&buf), k::sw_skeleton_id(&buf).unwrap());
        buf.push(random(&mut x) as u8);
    }
    println!("1025 skeleton ids");
}
