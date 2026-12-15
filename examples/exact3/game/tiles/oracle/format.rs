#[path = "../tests/common/mod.rs"]
mod common;
mod k {
    include!(env!("TILES_ABI"));
}
fn main() {
    let digest = common::digest();
    let mut output = [0; 19];
    assert_eq!(k::gt_fixture(digest, true, &mut output).unwrap(), 0);
    let len = k::gt_fixture(digest, false, &mut output).unwrap();
    print!("{}", std::str::from_utf8(&output[..len as usize]).unwrap());
}
