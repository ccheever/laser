extern "C" fn get_bytes(_: JNIEnv, _: JByteArray, _: *mut JBoolean) -> *mut JByte {
    static DATA: [u8; 3] = [0, 127, 255];
    event(9);
    if FAIL.with(Cell::get) == 9 {
        ptr::null_mut()
    } else {
        DATA.as_ptr().cast_mut().cast()
    }
}
extern "C" fn release_bytes(_: JNIEnv, _: JByteArray, _: *mut JByte, mode: JInt) {
    event(10);
    event(mode as u8);
}
extern "C" fn mk_bytes(_: JNIEnv, n: JSize) -> JByteArray {
    event(n as u8);
    reply(14)
}
extern "C" fn put_bytes(_: JNIEnv, _: JByteArray, start: JSize, n: JSize, data: *const JByte) {
    event(15);
    event(start as u8);
    event(n as u8);
    for &b in unsafe { std::slice::from_raw_parts(data, n as usize) } {
        event(b as u8);
    }
}
#[test]
fn ah_vm_bytes() {
    let mut t = table();
    t[171] = length as _;
    t[176] = mk_bytes as _;
    t[184] = get_bytes as _;
    t[192] = release_bytes as _;
    t[208] = put_bytes as _;
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    for n in [-1, 0, 1, 2, 3] {
        for fail in [0, 6, 9] {
            reset(fail, n);
            let arr = if fail == 6 {
                ptr::null_mut()
            } else {
                ptr::dangling_mut()
            };
            if let Some(bytes) = unsafe { raw::read_byte_array(env, arr) } {
                event(1);
                for b in bytes {
                    event(b);
                }
            } else {
                event(0);
            }
            EVENTS.with(|e| observe(27, &[n as u8, fail], &e.borrow()));
        }
    }
    for n in 0..=3 {
        for fail in [0, 14] {
            reset(fail, n);
            let value = unsafe { raw::new_byte_array(env, &[0, 127, 255][..n as usize]) };
            event(!value.is_null() as u8);
            EVENTS.with(|e| observe(28, &[n as u8, fail], &e.borrow()));
        }
    }
}
