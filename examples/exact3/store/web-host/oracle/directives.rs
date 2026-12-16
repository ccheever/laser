include!("abi/directives.rs");
fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    let mut flags = [0; 128];
    let n = ffi::wh_build(target.as_bytes(), &mut flags).unwrap();
    print!("{}", std::str::from_utf8(&flags[..n as usize]).unwrap());
}
