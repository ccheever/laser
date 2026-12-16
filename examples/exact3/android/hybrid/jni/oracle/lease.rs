thread_local! {
    static ENV:Cell<JNIEnv>=Cell::new(ptr::null());
    static VM:Cell<JavaVM>=Cell::new(ptr::null());
}
extern "C" fn get_env(_: JavaVM, p: *mut *mut c_void, _: i32) -> i32 {
    event(1);
    let f = FAIL.with(Cell::get);
    if f != 1 {
        unsafe {
            *p = ENV.with(Cell::get) as _;
        }
    }
    if f >= 2 {
        -2
    } else {
        0
    }
}
extern "C" fn attach(_: JavaVM, p: *mut *mut c_void, _: *mut c_void) -> i32 {
    event(2);
    let f = FAIL.with(Cell::get);
    unsafe {
        *p = if f == 3 {
            ptr::null_mut()
        } else {
            ENV.with(Cell::get) as _
        };
    }
    if f == 4 {
        -1
    } else {
        0
    }
}
extern "C" fn detach(_: JavaVM) -> i32 {
    event(5);
    0
}
extern "C" fn get_vm(_: JNIEnv, p: *mut JavaVM) -> i32 {
    event(10);
    let f = FAIL.with(Cell::get);
    if f != 10 {
        unsafe {
            *p = VM.with(Cell::get);
        }
    }
    if f == 11 {
        -1
    } else {
        0
    }
}
extern "C" fn get_method(_: JNIEnv, _: JClass, _: *const c_char, _: *const c_char) -> JMethodId {
    reply(13)
}
extern "C" fn get_global(_: JNIEnv, _: JObject) -> JObject {
    reply(15)
}
extern "C" fn drop_global(_: JNIEnv, _: JObject) {
    event(16)
}
extern "C" fn mk_float(_: JNIEnv, _: JSize) -> JObject {
    reply(17)
}
extern "C" fn invoke(_: JNIEnv, _: JObject, _: JMethodId, _: *const JValue) {
    event(18)
}
#[test]
fn ah_vm_lease() {
    let mut t = table();
    t[17] = clear_lookup as _;
    t[21] = get_global as _;
    t[22] = drop_global as _;
    t[23] = release as _;
    t[31] = class as _;
    t[33] = get_method as _;
    t[63] = invoke as _;
    t[181] = mk_float as _;
    t[219] = get_vm as _;
    t[228] = check_lookup as _;
    let e = t.as_ptr();
    let env = &e as JNIEnv;
    let mut v = [ptr::null::<c_void>(); 7];
    v[4] = attach as _;
    v[5] = detach as _;
    v[6] = get_env as _;
    let p = v.as_ptr();
    let vm = &p as JavaVM;
    ENV.with(|s| s.set(env));
    VM.with(|s| s.set(vm));
    for fail in 0..6 {
        reset(fail, 0);
        let guard = unsafe { ScopedEnv::attach(if fail == 5 { ptr::null() } else { vm }) };
        event(if guard.is_some() { 3 } else { 0 });
        drop(guard);
        EVENTS.with(|e| observe(23, &[fail], &e.borrow()));
    }
    for fail in [0, 3, 4, 10, 11, 12, 13, 14, 15, 16, 17] {
        let obj = if fail == 12 {
            ptr::null_mut()
        } else {
            ptr::dangling_mut()
        };
        reset(fail, 0);
        let m = unsafe { JniMeasure::new(env, obj) };
        event(if m.is_some() { 1 } else { 0 });
        drop(m);
        EVENTS.with(|e| observe(24, &[fail], &e.borrow()));
        reset(fail, 0);
        unsafe { window::probe_wake(env, obj) };
        EVENTS.with(|e| observe(25, &[fail], &e.borrow()));
    }
}

extern "C" fn metrics_out(_: JNIEnv, _: JFloatArray, _: JSize, _: JSize, p: *mut f32) {
    unsafe {
        ptr::copy_nonoverlapping([22.0, 15.0, 13.0].as_ptr(), p, 3);
    }
}
#[test]
fn ah_vm_paragraph() {
    let mut t = table();
    t[63] = invoke as _;
    t[176] = mk_bytes as _;
    t[208] = put_bytes as _;
    t[22] = drop_global as _;
    t[205] = metrics_out as _;
    let e = t.as_ptr();
    let env = &e as JNIEnv;
    let mut v = [ptr::null::<c_void>(); 7];
    v[6] = get_env as _;
    let p = v.as_ptr();
    ENV.with(|s| s.set(env));
    let m = JniMeasure {
        vm: &p,
        measurer: ptr::dangling_mut(),
        method: ptr::dangling_mut(),
        out_arr: ptr::dangling_mut(),
    };

    for runs in [&[][..], &[8, 7][..]] {
        for failed in [false, true] {
            reset(0, 0);
            EXCEPTION.with(|f| f.set(failed));
            let style = exact_scene::text::ResolvedStyle {
                font_size: 12.,
                ..exact_scene::text::ResolvedStyle::initial()
            };
            let r = m.measure_paragraph("", style, runs, 100.);
            assert_eq!(
                [r.width, r.height, r.baseline],
                if failed {
                    [0., 15., 12.]
                } else {
                    [22., 15., 13.]
                }
            );
            assert!(!EXCEPTION.with(Cell::get));
            EVENTS.with(|e| {
                assert_eq!(e.borrow().contains(&18), !failed);
                assert_eq!(
                    e.borrow().contains(&15),
                    !runs.is_empty() && cfg!(feature = "inline-text")
                );
            });
        }
    }
}
