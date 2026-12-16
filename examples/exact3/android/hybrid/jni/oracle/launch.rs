#[test]
fn ah_vm_launch() {
    for detail in ["", "bad 🧭", &"a".repeat(131073)] {
        assert_eq!(
            vm::plan(true, detail),
            format!("the app refused the plan: {detail}")
        );
        assert_eq!(
            vm::plan(false, detail),
            format!("the session refused the plan: {detail}")
        );
    }
    let mut t = table();
    t[219] = get_vm as _;
    t[171] = length as _;
    t[184] = get_bytes as _;
    t[192] = release_bytes as _;
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    let bytes = contract::compile(STATIC_APP).unwrap().encode();
    let app = crate::window::AndroidApp::from_bytes(&bytes).unwrap();
    let handle = &app as *const _ as JLong;
    let nil = ptr::null_mut();
    for fail in [9, 11] {
        reset(fail, 1);
        let result = unsafe {
            window::Java_exact_android_Native_createInApp(
                env,
                nil,
                handle,
                1,
                1,
                0,
                nil,
                ptr::dangling_mut(),
                ptr::dangling_mut(),
                10.,
                10.,
                1.,
                0.,
                0.,
                0.,
                0.,
                nil,
                nil,
            )
        };
        assert_eq!(result, 0);
        EVENTS.with(|e| {
            assert_eq!(
                e.borrow().as_slice(),
                if fail == 9 {
                    &[6, 9][..]
                } else {
                    &[6, 9, 10, 2, 6, 9, 10, 2, 10][..]
                }
            )
        });
    }
}
