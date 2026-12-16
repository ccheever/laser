extern "C" fn unit_region(_: JNIEnv, _: JString, _: i32, n: i32, p: *mut u16) {
    reply(8);
    let data = [65, 0, 0xd834, 0xdd1e];
    unsafe {
        ptr::copy_nonoverlapping(data.as_ptr(), p, n as usize);
    }
}
extern "C" fn mk_items(_: JNIEnv, _: i32, _: JClass, _: JObject) -> JObject {
    reply(17)
}
extern "C" fn put_item(_: JNIEnv, _: JObjectArray, index: i32, _: JObject) {
    event(index as u8);
    reply(20);
}
extern "C" fn make_item(_: JNIEnv, p: *const u16, _: i32) -> JString {
    event(unsafe { *p } as u8);
    reply(18)
}
#[test]
fn ah_vm_text() {
    let mut t = table();
    t[164] = length_checked as _;
    t[220] = unit_region as _;
    t[228] = check_lookup as _;
    t[6] = sdk_class as _;
    t[23] = release as _;
    t[163] = make_item as _;
    t[172] = mk_items as _;
    t[174] = put_item as _;
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    for tag in [0, 1] {
        for n in -1..=4 {
            for fail in [0, 1, 7, 9] {
                reset(fail, n);
                let s = if fail == 1 {
                    ptr::null_mut()
                } else {
                    ptr::dangling_mut()
                };
                let got = unsafe {
                    if tag == 0 {
                        try_read_jstring_utf16(env, s)
                    } else {
                        try_read_jstring(env, s)
                    }
                };
                event(got.is_some() as u8);
                if let Some(u) = got {
                    for b in u.bytes() {
                        event(b);
                    }
                }
                EVENTS.with(|e| observe(29, &[tag, n as u8, fail], &e.borrow()));
            }
        }
    }
    for fail in [0, 3, 17, 18, 19, 21] {
        for n in 0..=2 {
            reset(fail, n);
            let value = unsafe { new_string_array(env, &["a".into(), "b".into()][..n as usize]) };
            event(!value.is_null() as u8);
            EVENTS.with(|e| observe(30, &[n as u8, fail], &e.borrow()));
        }
    }
}
