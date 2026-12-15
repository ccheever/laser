// The two actual Rust constants are the only build-time K results.
include!("abi/cl.rs");
fn main() {
    for (item, account) in [
        ("pub(super) const DATA", false),
        ("static ACCOUNT_SOURCES", true),
    ] {
        let mut buf = [0; 256];
        let n = ffi::cl_dev_catalogue(account, &mut buf).unwrap();
        let expr = std::str::from_utf8(&buf[..n as usize]).unwrap();
        println!("{item}: SourceLinks = {expr};");
    }
}
