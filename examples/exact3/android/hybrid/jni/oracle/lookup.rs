thread_local! {
    static EVENTS:RefCell<Vec<u8>>=RefCell::new(Vec::new());
    static FAIL:Cell<u8>=Cell::new(0);
    static STAGE:Cell<u8>=Cell::new(0);
}
fn event(code: u8) {
    EVENTS.with(|e| e.borrow_mut().push(code));
}
fn reply(stage: u8) -> JObject {
    event(stage);
    STAGE.with(|s| s.set(stage));
    if FAIL.with(Cell::get) == stage {
        ptr::null_mut()
    } else {
        std::ptr::without_provenance_mut(stage as usize)
    }
}
extern "C" fn class(_: JNIEnv, _: JObject) -> JObject {
    reply(3)
}
extern "C" fn sdk_class(_: JNIEnv, _: *const c_char) -> JObject {
    reply(3)
}
extern "C" fn lookup_id(_: JNIEnv, _: JClass, _: *const c_char, _: *const c_char) -> JObject {
    reply(7)
}
extern "C" fn lookup_object(_: JNIEnv, _: JObject, _: JObject) -> JObject {
    reply(11)
}
extern "C" fn sdk_int(_: JNIEnv, _: JClass, _: JObject) -> i32 {
    reply(11);
    36
}
extern "C" fn check_lookup(_: JNIEnv) -> u8 {
    let stage = STAGE.with(Cell::get);
    event(20);
    (FAIL.with(Cell::get) == stage + 1) as u8
}
extern "C" fn clear_lookup(_: JNIEnv) {
    event(21);
}
extern "C" fn release(_: JNIEnv, obj: JObject) {
    event(30 + obj as usize as u8);
}
fn observe(tag: u32, x: &[u8], y: &[u8]) {
    // TRACE
}
#[test]
fn ah_vm_lookup() {
    let mut t = table();
    t[6] = sdk_class as _;
    t[17] = clear_lookup as _;
    t[23] = release as _;
    t[31] = class as _;
    t[94] = lookup_id as _;
    t[95] = lookup_object as _;
    t[144] = lookup_id as _;
    t[150] = sdk_int as _;
    t[228] = check_lookup as _;
    let v = t.as_ptr();
    for shaper in [false, true] {
        for fail in [0, 1, 2, 3, 4, 7, 8, 11, 12] {
            let env = if fail == 1 { ptr::null() } else { &v as JNIEnv };
            let obj = if fail == 2 {
                ptr::null_mut()
            } else {
                ptr::dangling_mut()
            };
            FAIL.with(|f| f.set(fail));
            EVENTS.with(|e| e.borrow_mut().clear());
            let result = unsafe {
                if shaper {
                    tier2::read_measurer_shaper(env, obj) as usize as u8
                } else {
                    tier2::query_sdk_int(env) as u8
                }
            };
            event(result);
            EVENTS.with(|e| observe(20, &[shaper as u8, fail], &e.borrow()));
        }
    }
}
