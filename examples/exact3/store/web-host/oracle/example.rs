include!("abi/named.rs");
fn main() {
    let mut out = vec![0; 40000];
    let n = ffi::wh_named(&mut out).unwrap();
    print!("{}", std::str::from_utf8(&out[..n as usize]).unwrap());
}
