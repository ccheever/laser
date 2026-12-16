// Exercise real host loans and copy requests with the unmodified crate
// in the same process. The adapter C function has a local symbol here.
#![allow(dead_code, non_snake_case)]
use exact_apple_auth as stock;
use exact_secrets::TypedBackend;
use std::path::Path;
#[path = "../tests/support/mod.rs"]
mod support;
include!(env!("AA_BINDING"));
include!("adapter/sheet.rs");
#[path = "adapter/keychain.rs"]
mod k;

struct NoCall;
impl k::SecOps for NoCall {
    fn copy(&self, _: k::Item) -> Result<Vec<u8>, i32> { unreachable!() }
    fn add(&self, _: k::Item, _: &[u8]) -> Result<(), i32> { unreachable!() }
    fn update(&self, _: k::Item, _: &[u8]) -> Result<(), i32> { unreachable!() }
    fn delete(&self, _: k::Item) -> Result<(), i32> { unreachable!() }
}

fn main() {
    let mut runs = 0;
    for n in [63, 64, 65, 65532, 65533, 65534, 65535, 65536, 65537, 131071] {
        for tail in ["", "€", "💡", ".x", "/x", "\0", "\x01\x02\x03", "é💡a"] {
            let a = "x".repeat(n) + tail;
            let b = "\x03$%\x02\x01é";
            assert_eq!(format!("{:?}", answer(SheetEnd::Callback, &a)),
                       format!("{:?}", stock::answer(stock::SheetEnd::Callback, &a)));
            assert_eq!(format!("{:?}", answer(SheetEnd::Cancelled, &a)),
                       format!("{:?}", stock::answer(stock::SheetEnd::Cancelled, &a)));
            for suffix in [&[][..], &[0xff], &[0xe0, 0xa0], &[0x80; 8]] {
                let data = [a.as_bytes(), suffix].concat();
                assert_eq!(format!("{:?}", k::read_answer(Ok(data.clone()), &a)),
                           format!("{:?}", stock::read_answer(Ok(data), &a)));
            }
            assert_eq!(k::lease_directory(&a,b), stock::lease_directory(&a,b));
            assert_eq!(format!("{:?}", k::refusal(i32::MIN,b,&a)),
                       format!("{:?}", stock::refusal(i32::MIN,b,&a)));
            let root = Path::new(".");
            for (app, service) in [(&a[..],"svc"), ("app",&a[..])] {
                let x = k::KeychainBackend::in_directory(NoCall, app, service, root);
                let y = stock::KeychainBackend::in_directory(support::Double::default(), app, service, root);
                assert_eq!(format!("{x:?}"), format!("{y:?}"));
                if let (Ok(x),Ok(y)) = (x,y) {
                    assert_eq!(x.lease_path(), y.lease_path());
                    assert_eq!(x.flight_path(&a), y.flight_path(&a));
                }
            }
            if a.len()>64 {
                let x = k::KeychainBackend::in_directory(NoCall, "app", "svc", root).unwrap();
                let y = stock::KeychainBackend::in_directory(support::Double::default(), "app", "svc", root).unwrap();
                assert_eq!(format!("{:?}", x.read_typed(&a)), format!("{:?}", y.read_typed(&a)));
            }
            runs += 1;
        }
    }
    let cb = "com.exact.notebook:/oauth";
    for edge in [65536, 131072, 1048576] {
        for off in [0, 1, 2, 3, 10, 14, 17] {
            let mut prefix = String::from("https://x/?a=");
            prefix.push_str(&"x".repeat(edge - prefix.len() - off));
            for suffix in [
                "&%72edirect_uri=com.exact.notebook:/oauth",
                "&%7\t2edirect_uri=com.exact.notebook:/oauth #tail",
                "&redirect_uri=com.exact.notebook:/oauth &a",
                "&redirect_uri=com.exact.notebook:/oauth&x&redirect_uri",
                "&redirect_uri=com.exact.notebook:/oauth\r \0",
                "💡&redirect_uri=com.exact.notebook:/oauth#ignored",
            ] {
                let url = format!(" \t{prefix}{suffix}");
                assert_eq!(format!("{:?}", sheet_scheme(cb, &url)),
                           format!("{:?}", stock::sheet_scheme(cb, &url)), "{edge} {off} {suffix}");
                let mut bytes = url.into_bytes();
                for invalid in [false, true] {
                    if invalid { bytes.extend_from_slice(b"#\xff"); }
                    let mut a = [165; 32];
                    let mut b = a;
                    unsafe {
                        let want = stock::exact_apple_auth_sheet_scheme(cb.as_ptr(), cb.len(),
                            bytes.as_ptr(), bytes.len(), a.as_mut_ptr(), a.len());
                        let got = exact_apple_auth_sheet_scheme(cb.as_ptr(), cb.len(),
                            bytes.as_ptr(), bytes.len(), b.as_mut_ptr(), b.len());
                        assert_eq!((want, a), (got, b), "{edge} {off} {suffix} {invalid}");
                    }
                }
                runs += 1;
            }
        }
    }
    println!("{runs}");
}
