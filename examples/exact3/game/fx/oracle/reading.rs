include!(concat!(env!("TMPDIR"), "/native/fx.rs"));
mod common {
    include!(concat!(env!("TMPDIR"), "/common.rs"));
}
fn main() {
    let digest = common::digest();
    println!("{digest:016x}");
    assert_eq!(digest, ffi::fx_digest().unwrap());
    for n in [1, 24, 2880, 16384] {
        let hash = common::frame(n);
        println!("{hash:016x}");
        assert_eq!(hash, ffi::fx_frame_report(n).unwrap());
    }
}
