// WRAPPER is a Rust source constant. Evaluate K once for the scratch
// adapter and compare the emitted declaration with the original.
mod k {
    include!(concat!(env!("TMPDIR"), "/webdraw.rs"));
}
fn main() {
    let mut dst = [0; 128];
    let length = usize::try_from(k::web_draw_wrapper(&mut dst).unwrap()).unwrap();
    let value = std::str::from_utf8(&dst[..length]).unwrap();
    println!("pub(crate) const WRAPPER: &str = {value:?};");
}
