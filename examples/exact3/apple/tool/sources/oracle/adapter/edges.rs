#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("AT_SOURCES_ABI"));
}
fn main() {
    let n = k::at_sources_image_edges(&mut []).unwrap();
    let mut dst = vec![0; (-n) as usize];
    assert_eq!(-n, k::at_sources_image_edges(&mut dst).unwrap());
    print!("{}", String::from_utf8(dst).unwrap());
}
