// The stock implementation runs against a recording framework. Only input
// slices and returned static bytes are dereferenced. Tokens stand for objects.
#![allow(non_snake_case, non_upper_case_globals)]
use super::sheet::lit;
use exact_apple_auth::{Item, SecOps};
use std::cell::RefCell;
use std::ptr::null;
type CFTypeRef = *const u8;
const SUCCESS: i32 = 0;
const UTF8: u32 = 0x0800_0100;
static kCFTypeDictionaryKeyCallBacks: u8 = 0;
static kCFTypeDictionaryValueCallBacks: u8 = 0;
const kSecClass: CFTypeRef = 1 as _;
const kSecAttrService: CFTypeRef = 2 as _;
const kSecAttrAccount: CFTypeRef = 3 as _;
const kSecUseDataProtectionKeychain: CFTypeRef = 4 as _;
const kSecValueData: CFTypeRef = 5 as _;
const kSecAttrAccessible: CFTypeRef = 6 as _;
const kSecReturnData: CFTypeRef = 7 as _;
const kSecMatchLimit: CFTypeRef = 8 as _;
const kSecClassGenericPassword: CFTypeRef = 41 as _;
const kCFBooleanTrue: CFTypeRef = 42 as _;
const kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly: CFTypeRef = 43 as _;
const kSecMatchLimitOne: CFTypeRef = 44 as _;
const PAYLOAD: &[u8] = b"\0\xffx";

include!("native.inc");

#[derive(Default)]
struct Trace {
    events: Vec<u8>,
    pairs: Vec<u8>,
    rc: i32,
    len: usize,
}
thread_local! { static TRACE: RefCell<Trace> = RefCell::default(); }

fn event(op: u8) -> i32 {
    TRACE.with(|t| {
        let mut t = t.borrow_mut();
        t.events.push(op);
        t.rc
    })
}

unsafe fn CFStringCreateWithBytes(
    _: CFTypeRef,
    p: *const u8,
    n: isize,
    enc: u32,
    ext: u8,
) -> CFTypeRef {
    assert_eq!((enc, ext), (UTF8, 0));
    let tag = match unsafe { std::slice::from_raw_parts(p, n as usize) } {
        b"svc" => 2,
        b"key" => 3,
        _ => panic!("unexpected string"),
    };
    event(tag);
    tag as _
}
unsafe fn CFDataCreate(_: CFTypeRef, p: *const u8, n: isize) -> CFTypeRef {
    assert_eq!(
        unsafe { std::slice::from_raw_parts(p, n as usize) },
        PAYLOAD
    );
    event(1);
    1 as _
}
unsafe fn CFDictionaryCreate(
    _: CFTypeRef,
    keys: *const CFTypeRef,
    vals: *const CFTypeRef,
    n: isize,
    _: CFTypeRef,
    _: CFTypeRef,
) -> CFTypeRef {
    let keys = unsafe { std::slice::from_raw_parts(keys, n as usize) };
    let vals = unsafe { std::slice::from_raw_parts(vals, n as usize) };
    for (&k, &v) in keys.iter().zip(vals) {
        let tag = k as usize;
        assert_eq!(v as usize, [0, 41, 2, 3, 42, 1, 43, 42, 44][tag]);
        TRACE.with(|t| t.borrow_mut().pairs.push(tag as u8));
    }
    let tag = if keys[0] == kSecValueData { 7 } else { 4 };
    event(tag);
    tag as _
}
unsafe fn CFRelease(v: CFTypeRef) {
    event(match v as usize {
        3 => 5,
        2 => 6,
        8 => 14,
        7 => 15,
        4 => 16,
        1 => 17,
        _ => panic!("invalid release"),
    });
}
unsafe fn SecItemCopyMatching(q: CFTypeRef, found: *mut CFTypeRef) -> i32 {
    assert_eq!(q as usize, 4);
    let rc = event(8);
    if rc == 0 {
        unsafe {
            *found = 8 as _;
        }
    }
    rc
}
unsafe fn CFDataGetLength(v: CFTypeRef) -> isize {
    assert_eq!(v as usize, 8);
    event(12);
    TRACE.with(|t| t.borrow().len as isize)
}
unsafe fn CFDataGetBytePtr(v: CFTypeRef) -> *const u8 {
    assert_eq!(v as usize, 8);
    event(13);
    PAYLOAD.as_ptr()
}
unsafe fn SecItemAdd(q: CFTypeRef, result: *mut CFTypeRef) -> i32 {
    assert_eq!(q as usize, 4);
    assert!(result.is_null());
    event(9)
}
unsafe fn SecItemUpdate(q: CFTypeRef, c: CFTypeRef) -> i32 {
    assert_eq!((q as usize, c as usize), (4, 7));
    event(10)
}
unsafe fn SecItemDelete(q: CFTypeRef) -> i32 {
    assert_eq!(q as usize, 4);
    event(11)
}

pub fn traces() {
    let item = Item {
        service: "svc",
        account: "key",
    };
    for kind in [1, 2, 3, 5] {
        for (i, (rc, len)) in [
            (0, 0),
            (0, 1),
            (0, 3),
            (-25300, 0),
            (-34018, 0),
            (1, 1),
            (i32::MIN, 0),
        ]
        .into_iter()
        .enumerate()
        {
            TRACE.with(|t| {
                *t.borrow_mut() = Trace {
                    rc,
                    len,
                    ..Default::default()
                }
            });
            let result = match kind {
                1 => Security.copy(item).map(|v| assert_eq!(v, &PAYLOAD[..len])),
                2 => Security.add(item, PAYLOAD),
                3 => Security.update(item, PAYLOAD),
                _ => Security.delete(item),
            };
            if let Err(code) = result {
                assert_eq!(code, rc)
            }
            TRACE.with(|t| {
                let t=t.borrow();
                println!("pub fn test_aa_query_{kind}_{i}() -> bool:\n\treturn aa_cf_trace(kind: {kind}, status: {rc}, length: {len}, events: {}, pairs: {}, success: {})",lit(&t.events),lit(&t.pairs),result.is_ok());
            });
        }
    }
}
