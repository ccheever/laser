use super::*;
use exact_engine_api::WindowIntent;
use std::cell::{Cell, RefCell};
use std::ffi::CStr;

thread_local! {
    static UNITS:RefCell<Vec<u16>>=RefCell::new(Vec::new());
    static THROW:RefCell<Vec<u8>>=RefCell::new(Vec::new());
    static EXCEPTION:Cell<bool>=Cell::new(false);
    static SDK:Cell<i32>=Cell::new(0);
    static LOOKUP:Cell<bool>=Cell::new(true);
}
extern "C" fn new_string(_: JNIEnv, data: *const u16, n: i32) -> JString {
    let u = if n == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(data, n as usize) }
    };
    UNITS.with(|buf| *buf.borrow_mut() = u.to_vec());
    ptr::dangling_mut()
}
extern "C" fn pending(_: JNIEnv) -> u8 {
    EXCEPTION.with(Cell::get) as u8
}
extern "C" fn clear(_: JNIEnv) {
    EXCEPTION.with(|flag| flag.set(false));
}
extern "C" fn delete(_: JNIEnv, _: JObject) {}
extern "C" fn find(_: JNIEnv, _: *const c_char) -> JClass {
    if LOOKUP.with(Cell::get) {
        ptr::dangling_mut()
    } else {
        ptr::null_mut()
    }
}
extern "C" fn field(_: JNIEnv, _: JClass, _: *const c_char, _: *const c_char) -> JObject {
    ptr::dangling_mut()
}
extern "C" fn integer(_: JNIEnv, _: JClass, _: JObject) -> i32 {
    let n = SDK.with(Cell::get);
    if n == 14 {
        EXCEPTION.with(|flag| flag.set(true));
    }
    n
}
extern "C" fn throw(_: JNIEnv, _: JClass, message: *const c_char) -> i32 {
    THROW.with(|buf| *buf.borrow_mut() = unsafe { CStr::from_ptr(message) }.to_bytes().to_vec());
    0
}

fn table() -> [*const c_void; 229] {
    let mut t = [ptr::null(); 229];
    t[6] = find as *const c_void;
    t[14] = throw as *const c_void;
    t[17] = clear as *const c_void;
    t[23] = delete as *const c_void;
    t[144] = field as *const c_void;
    t[150] = integer as *const c_void;
    t[163] = new_string as *const c_void;
    t[228] = pending as *const c_void;
    t
}

#[test]
fn ah_vm_strings() {
    let t = table();
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    for s in [
        "",
        "a\0b",
        "\u{7f}\u{80}\u{7ff}\u{800}",
        "\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}",
        "A𝄞🧭",
        "שָׁלוֹם x 中文\n",
        "jni.array-overflow: 2147483648 bytes",
    ] {
        unsafe {
            assert!(!new_jstring(env, s).is_null());
            raw::throw_refusal(env, s);
        }
        UNITS.with(|u| assert_eq!(*u.borrow(), s.encode_utf16().collect::<Vec<_>>()));
        let want = s
            .chars()
            .map(|c| match c {
                '\0' => 32,
                '\u{1}'..='\u{7f}' => c as u8,
                _ => 63,
            })
            .collect::<Vec<_>>();
        THROW.with(|m| assert_eq!(*m.borrow(), want));
    }
    THROW.with(|m| m.borrow_mut().clear());
    EXCEPTION.with(|f| f.set(true));
    unsafe {
        raw::throw_refusal(env, "pending");
    }
    clear(env);
    LOOKUP.with(|f| f.set(false));
    unsafe {
        raw::throw_refusal(env, "missing class");
    }
    LOOKUP.with(|f| f.set(true));
    THROW.with(|m| assert!(m.borrow().is_empty()));
}

#[test]
fn ah_vm_policy() {
    for x in [i64::MIN, -1, 0, 1, 7, i64::MAX] {
        assert_eq!(vm::select(1, x as u64, 0), x.max(0) as u64);
    }
    for x in [i32::MIN, -1, 0, 1, 4, 36, i32::MAX] {
        assert_eq!(vm::select(2, x as u32 as u64, 0), x.max(0) as u64);
        assert_eq!(vm::select(5, x as u32 as u64, 0), (x >= 0) as u64);
    }
    for a in 0..2 {
        for b in 0..2 {
            assert_eq!(vm::select(3, a, b), a + 2 * b);
        }
        for n in [0, 3, 4, 5, u32::MAX as u64] {
            assert_eq!(vm::select(7, a, n), (a == 1 && n == 4) as u64);
        }
    }
    for (x, y) in [
        (0f64, -0f64),
        (-0., 0.),
        (1., 2.),
        (7., 4.),
        (f64::NAN, 1.),
        (4., f64::NAN),
    ] {
        assert_eq!(vm::select(4, x.to_bits(), y.to_bits()), x.max(y).to_bits());
    }
    let t = table();
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    for (sdk, want) in [
        (i32::MIN, 29),
        (-1, 29),
        (0, 29),
        (1, 1),
        (14, 29),
        (29, 29),
        (36, 36),
        (i32::MAX, i32::MAX),
    ] {
        SDK.with(|s| s.set(sdk));
        assert_eq!(unsafe { tier2::query_sdk_int(env) }, want);
        assert_eq!(pending(env), 0);
    }
    LOOKUP.with(|f| f.set(false));
    assert_eq!(unsafe { tier2::query_sdk_int(env) }, 29);
    LOOKUP.with(|f| f.set(true));
}

#[test]
fn ah_vm_numbers() {
    for n in [0, 1, 2, 3, 9, 10, 99, 100, 255, 1 << 32, 1 << 63, u64::MAX] {
        assert_eq!(vm::decimal(n), n.to_string());
    }
    for ids in [vec![0], vec![1, 2], vec![u64::MAX, 0, 0xdeadbeef76543210]] {
        let result = vm::frame(ids.clone());
        assert_eq!(result.len(), 4 + ids.len() * 8);
        assert_eq!(
            u32::from_le_bytes(result[..4].try_into().unwrap()) as usize,
            ids.len()
        );
        for (p, n) in result[4..].chunks_exact(8).zip(ids) {
            assert_eq!(u64::from_le_bytes(p.try_into().unwrap()), n);
        }
    }
    for flag in [false, true] {
        for target in [None, Some("".into()), Some("外".into())] {
            let result = vm::intents(vec![
                WindowIntent::Open {
                    url: "/a?x=3".to_owned(),
                    target_id: target.clone(),
                    reuse: flag,
                    issued_epoch: 2,
                },
                WindowIntent::Close {
                    force: !flag,
                    issued_epoch: 3,
                },
            ]);
            assert_eq!(
                result,
                [
                    "open",
                    "/a?x=3",
                    target.as_deref().unwrap_or_default(),
                    if flag { "1" } else { "0" },
                    "close",
                    "",
                    "",
                    if flag { "0" } else { "1" }
                ]
            );
        }
    }
}

#[test]
fn ah_vm_schedule() {
    let (token, pair) = vm::schedule(u64::MAX, -0., 5.);
    assert_eq!(token, -1);
    assert_eq!(
        pair.map(f64::to_bits),
        [5.0f64.to_bits(), (-0.0f64).to_bits()]
    );
}
#[test]
fn ah_vm_delivery() {
    let mut session = owner();
    let mut t = table();
    t[176] = mk_bytes as _;
    t[208] = put_bytes as _;
    let e = t.as_ptr();
    let env = &e as JNIEnv;
    let h = &mut session as *mut _ as i64;
    reset(0, 0);
    let delta = unsafe { Java_exact_android_Native_takeDelta(env, ptr::null_mut(), h) };
    assert!(!delta.is_null());
    EVENTS.with(|events| assert!(events.borrow().len() > 5));
}

#[test]
fn ah_vm_gesture_delivery() {
    thread_local! {
        static CUES: RefCell<Vec<i32>>=RefCell::new(Vec::new());
        static FIELDS: RefCell<Vec<String>>=RefCell::new(Vec::new());
    }
    extern "C" fn ints(_: JNIEnv, _: i32) -> JIntArray {
        ptr::dangling_mut()
    }
    extern "C" fn strings(_: JNIEnv, _: i32, _: JClass, _: JObject) -> JObjectArray {
        ptr::dangling_mut()
    }
    extern "C" fn cues(_: JNIEnv, _: JIntArray, _: i32, n: i32, data: *const i32) {
        CUES.with(|v| {
            v.borrow_mut()
                .extend_from_slice(unsafe { std::slice::from_raw_parts(data, n as usize) })
        });
    }
    extern "C" fn field(_: JNIEnv, _: JObjectArray, _: i32, _: JObject) {
        FIELDS.with(|v| {
            v.borrow_mut()
                .push(UNITS.with(|u| String::from_utf16_lossy(&u.borrow())))
        });
    }
    let mut t = table();
    t[FN_NEW_INT_ARRAY] = ints as *const c_void;
    t[FN_SET_INT_ARRAY_REGION] = cues as *const c_void;
    t[FN_NEW_OBJECT_ARRAY] = strings as *const c_void;
    t[FN_SET_OBJECT_ARRAY_ELEMENT] = field as *const c_void;
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    let cls = ptr::null_mut();
    unsafe {
        let h = Java_exact_android_Native_gestureCreate(env, cls, 1.);
        assert_ne!(
            Java_exact_android_Native_gestureRegisterDsl(env, cls, h, -1, ptr::null_mut(), 1),
            0
        );
        Java_exact_android_Native_gestureAdvance(env, cls, h, 0.5);
        let want =
            crate::gestures::ah_enqueue(&mut *(h as *mut crate::gestures::HybridGestureSession));
        assert!(!Java_exact_android_Native_gestureTakeHaptics(env, cls, h).is_null());
        assert!(Java_exact_android_Native_gestureTakeHaptics(env, cls, h).is_null());
        assert!(!Java_exact_android_Native_gestureTakeCommits(env, cls, h).is_null());
        assert!(Java_exact_android_Native_gestureTakeCommits(env, cls, h).is_null());
        Java_exact_android_Native_gestureDestroy(env, cls, h);
        CUES.with(|v| assert_eq!(&*v.borrow(), &[2, 0]));
        FIELDS.with(|v| assert_eq!(&*v.borrow(), &want));
    }
}

#[test]
fn ah_vm_registration() {
    let bytes = contract::compile(STATIC_APP).unwrap().encode();
    assert!(crate::window::AndroidApp::from_bytes(b"bad").is_err());
    let app = crate::window::AndroidApp::from_bytes(&bytes).unwrap();
    crate::window::ah_refuse_before_open(&app);
    let session = Session::new_in_app_with_kept_and_ibc(
        &app,
        1,
        true,
        false,
        "/",
        None,
        None,
        None,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        crate::FixedMeasure,
        || {},
    );
    assert!(session.is_ok(), "{:?}", session.err());
}
