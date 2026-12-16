// Exercise each library through its exported C interface. The only
// shared objects between the sides are the borrowed request bytes.
use exact_data_seam::{Store, Value};
use exact_logic_abi::{activate_request, call_request, metadata_request};
use std::ffi::{c_char, c_void, CStr};
#[link(name = "dl")]
extern "C" {
    fn dlopen(name: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}
type Get = unsafe extern "C" fn(usize) -> usize;
struct Library {
    session: usize,
    alloc: unsafe extern "C" fn(u32) -> usize,
    dealloc: unsafe extern "C" fn(usize, u32),
    call: unsafe extern "C" fn(usize, usize, u32) -> u32,
    output: Get,
    size: unsafe extern "C" fn(usize) -> u32,
    destroy: unsafe extern "C" fn(usize),
}
impl Library {
    unsafe fn load(name: &[u8]) -> Self {
        let h = dlopen(name.as_ptr().cast(), 2);
        assert!(!h.is_null(), "{:?}", CStr::from_ptr(dlerror()));
        macro_rules! symbol {
            ($name:literal,$ty:ty) => {{
                let p = dlsym(h, concat!("exact_logic_", $name, "\0").as_ptr().cast());
                assert!(!p.is_null(), $name);
                std::mem::transmute::<*mut c_void, $ty>(p)
            }};
        }
        assert_eq!(
            symbol!("abi", unsafe extern "C" fn() -> u32)(),
            exact_logic_abi::ABI
        );
        assert_eq!(symbol!("stateless", unsafe extern "C" fn() -> u32)(), 0);
        let session = symbol!("create", unsafe extern "C" fn() -> usize)();
        assert_ne!(session, 0);
        Self {
            session,
            alloc: symbol!("alloc", unsafe extern "C" fn(u32) -> usize),
            dealloc: symbol!("dealloc", unsafe extern "C" fn(usize, u32)),
            call: symbol!("call", unsafe extern "C" fn(usize, usize, u32) -> u32),
            output: symbol!("output", Get),
            size: symbol!("output_len", unsafe extern "C" fn(usize) -> u32),
            destroy: symbol!("destroy", unsafe extern "C" fn(usize)),
        }
    }
    unsafe fn send(&mut self, request: &[u8]) -> (u32, &[u8]) {
        let n = request.len() as u32;
        let p = (self.alloc)(n);
        assert_ne!(p, 0);
        std::ptr::copy_nonoverlapping(request.as_ptr(), p as *mut u8, n as usize);
        let code = (self.call)(self.session, p, n);
        (self.dealloc)(p, n);
        let len = (self.size)(self.session);
        let data = (self.output)(self.session);
        (
            code,
            std::slice::from_raw_parts(data as *const u8, len as usize),
        )
    }
}
impl Drop for Library {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.session) }
    }
}
fn main() {
    let mut a = unsafe { Library::load(b"./reference.so\0") };
    let mut b = unsafe { Library::load(b"./letters.so\0") };
    for x in [&a, &b] {
        unsafe {
            assert_eq!((x.alloc)(16777217), 0);
            assert_eq!((x.call)(0, 0, 0), 1);
            assert_eq!((x.call)(x.session, 0, 1), 1);
            (x.destroy)(0);
            (x.dealloc)(0, 0);
        }
    }
    let mut total = 0;
    let mut errors = 0;
    let mut check = |req: &[u8]| unsafe {
        let expected = a.send(req);
        let got = b.send(req);
        assert_eq!(expected, got, "input {total}: {req:?}");
        total += 1;
        errors += expected.0;
    };
    check(&metadata_request());
    check(&activate_request());
    check(&[]);
    let store = Store::default();
    let limit = if std::env::var_os("ITERATE").is_some() {
        1024
    } else {
        1_000_000
    };
    for i in 0..limit as u32 {
        let x = i.wrapping_mul(2654435761);
        let name = [
            "countLetters",
            "countOtherLetters",
            "x\0",
            "🚆",
            "countLetters",
            "countOtherLetters",
            "a",
            "",
        ][x as usize & 7];
        let text = format!(
            "b\na🚆{x:x}a\0{}",
            char::from_u32(x % 0x110000).unwrap_or('�')
        );
        let args = [Value::str(&text), Value::Unit];
        let mut req = call_request(
            None,
            &store,
            name,
            match (x >> 11) & 7 {
                0 => &[],
                1 => &args[1..],
                2 => &args,
                _ => &args[..1],
            },
            None,
        )
        .unwrap();
        if i < 256 {
            req[4] = i as u8;
        } else if x & 31 == 0 {
            req.truncate(x as usize % req.len());
        } else if x & 31 == 1 {
            req.push(0);
        } else if x & 31 == 2 {
            req[9] = 255;
        }
        check(&req);
    }
    println!("matched {total} dispatches, {errors} refusals");
}
