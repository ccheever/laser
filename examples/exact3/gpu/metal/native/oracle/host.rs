// Supply only ObjC exception, association, string and sysctl observations.
#![allow(non_snake_case, non_upper_case_globals, unused_unsafe, dead_code)]
use std::{cell::Cell, ffi::c_void, panic::AssertUnwindSafe, ptr::NonNull};
struct NSString(String);
impl NSString {
    fn isEqualToString(&self, domain: u64) -> bool {
        self.0 == domain.to_string()
    }
}
impl std::fmt::Display for NSString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
type Retained<T> = Box<T>;
struct NSError(u64, isize, Option<String>);
impl NSError {
    fn domain(&self) -> NSString {
        NSString(self.0.to_string())
    }
    fn code(&self) -> isize {
        CODE.set(true);
        self.1
    }
}
macro_rules! msg_send {
    ($e:ident, localizedDescription) => {
        $e.2.clone().map(|s| Box::new(NSString(s)))
    };
}
fn autoreleasepool<T>(call: impl FnOnce(()) -> T) -> T {
    call(())
}
struct MTLCommandBufferError(usize);
impl MTLCommandBufferError {
    const NotPermitted: Self = Self(7);
}
const MTLCommandBufferErrorDomain: u64 = 1;
struct CAMetalLayer;
struct Claim(Box<u8>);
static CLAIM_KEY: u8 = 0;
thread_local! {
    static CODE:Cell<bool>=const {Cell::new(false)};
    static LOCKED:Cell<bool>=const {Cell::new(false)};
    static VALUE:Cell<*mut c_void>=const {Cell::new(std::ptr::null_mut())};
}
mod objc2 {
    pub mod exception {
        pub use std::panic::catch_unwind as catch;
    }
    pub mod ffi {
        use super::super::*;
        pub const OBJC_ASSOCIATION_RETAIN_NONATOMIC: u8 = 1;
        pub fn objc_sync_enter(_: *mut c_void) {
            assert!(!LOCKED.replace(true));
        }
        pub fn objc_sync_exit(_: *mut c_void) {
            assert!(LOCKED.replace(false));
        }
        pub fn objc_getAssociatedObject(_: *mut c_void, _: *const c_void) -> *mut c_void {
            assert!(LOCKED.get());
            VALUE.get()
        }
        pub fn objc_setAssociatedObject(_: *mut c_void, _: *const c_void, v: *mut c_void, _: u8) {
            assert!(LOCKED.get());
            VALUE.set(v)
        }
    }
}
#[path = "reference_host.rs"]
mod reference;
fn message(kind: u8, text: &str, out: String) {
    print!("message {kind} {}", text.len());
    for b in text.bytes().chain(out.bytes()) {
        print!(" {b}")
    }
    println!();
}
fn main() {
    if std::env::args().nth(1).is_some() {
        return generated_builds();
    }
    std::panic::set_hook(Box::new(|_| {}));
    for s in ["", "complete pipeline", "open encoder", "🌏 / Ω\u{0} x"] {
        message(0, s, reference::native::<()>(s, || panic!()).unwrap_err());
        message(
            2,
            s,
            reference::error_text(Some(&NSError(0, 0, Some(s.into())))),
        );
    }
    message(1, "", reference::error_text(None));
    message(1, "", reference::error_text(Some(&NSError(0, 0, None))));
    for domain in [0, 1] {
        for code in [isize::MIN, -1, 0, 6, 7, 8, isize::MAX] {
            let result = reference::command_buffer_error(Some(&NSError(domain, code, None)));
            let background = matches!(
                result,
                reference::CommandBufferFailure::BackgroundNotPermitted(_)
            );
            println!(
                "background {domain} {} {} {} {}",
                CODE.replace(false) as u8,
                code as u64,
                MTLCommandBufferError::NotPermitted.0,
                background as u8
            );
        }
    }
    for fail in [false, true] {
        for n in [0, 1, 2, 3, 127, 128, 129, usize::MAX] {
            for nul in [false, true] {
                let mut bytes = [b'x'; 128];
                if nul && (1..=128).contains(&n) {
                    bytes[n - 1] = 0;
                }
                if n > 4 {
                    bytes[1] = 0;
                }
                let result = reference::build(if fail { -1 } else { 0 }, bytes, n);
                let code = match result {
                    Err(s) if s.starts_with("read OS build for Metal archive") => 129,
                    Err(s) => {
                        assert_eq!(s, "invalid OS build for Metal archive");
                        0
                    }
                    Ok(out) => {
                        assert_eq!(out, &bytes[..out.len()]);
                        out.len()
                    }
                };
                print!("build {} {n} {code}", fail as u8);
                for v in bytes {
                    print!(" {v}");
                }
                println!();
            }
        }
    }
    let claims = [None, Some(Claim(Box::new(1))), Some(Claim(Box::new(2)))];
    let ptr = |i: usize| {
        claims[i].as_ref().map_or(std::ptr::null_mut(), |x| {
            NonNull::from(&*x.0).cast().as_ptr()
        })
    };
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                VALUE.set(ptr(a));
                let matched =
                    reference::swap(&CAMetalLayer, claims[b].as_ref(), claims[c].as_ref());
                assert!(!LOCKED.get());
                assert_eq!(VALUE.get(), ptr(if matched { c } else { a }));
                println!("claim {a} {b} {c} {}", matched as u8);
            }
        }
    }
}

#[allow(dead_code, unused_imports)]
mod candidate {
    include!("abi/native_host.rs");
}

fn generated_builds() {
    let mut seed = 0xcc77363c19e84751u64;
    let mut rng = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut valid = 0;
    let mut refused = 0;
    let mut failed = 0;
    for i in 0..1_000_000 {
        let mut bytes = [0u8; 128];
        for part in bytes.chunks_exact_mut(8) {
            part.copy_from_slice(&rng().to_le_bytes());
        }
        let n = match i % 11 {
            0 => 0,
            1 => 1,
            2 => 2,
            3 => 127,
            4 => 128,
            5 => 129,
            6 => usize::MAX,
            _ => rng() as usize % 130,
        };
        if i % 2 == 0 && (1..=128).contains(&n) {
            bytes[n - 1] = 0;
        }
        let fail = rng() % 8 == 0;
        let reference = reference::build(if fail { -1 } else { 0 }, bytes, n);
        let code = candidate::gm_native_os_build(fail, n as u64, &bytes).unwrap() as usize;
        let ok = match &reference {
            Ok(data) => {
                valid += 1;
                code > 0 && code < 129 && data == &bytes[..code]
            }
            Err(e) if e.starts_with("read OS build for Metal archive: ") => {
                failed += 1;
                code == 129
            }
            Err(e) => {
                refused += 1;
                code == 0 && e == "invalid OS build for Metal archive"
            }
        };
        assert!(
            ok,
            "OS build {i}, failure {fail}, length {n}, bytes {bytes:?}, Rust {reference:?}, K {code}"
        );
    }
    println!(
        "{{\"os_build\":{},\"valid\":{valid},\"invalid\":{refused},\"failed\":{failed}}}",
        valid + refused + failed
    );
}
