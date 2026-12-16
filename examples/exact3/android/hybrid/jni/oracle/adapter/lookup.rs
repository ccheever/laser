pub(crate) unsafe fn read_measurer_shaper(env: JNIEnv, measurer: JObject) -> JObject {
    lookup(env, measurer, true).0
}
pub(crate) unsafe fn query_sdk_int(env: JNIEnv) -> i32 {
    lookup(env, ptr::null_mut(), false).1
}
unsafe fn lookup(env: JNIEnv, measurer: JObject, shaper: bool) -> (JObject, i32) {
    let mut cls = ptr::null_mut();
    let mut fid = ptr::null_mut();
    let mut obj = ptr::null_mut();
    let mut sdk = 0;
    let mut op = 2;
    loop {
        let yes = match op {
            0 => return (ptr::null_mut(), 29),
            1 => return (obj, super::vm::select(6, sdk as u32 as u64, 0) as i32),
            2 => !env.is_null() && (!shaper || !measurer.is_null()),
            3 => {
                cls = if shaper {
                    get_object_class(env, measurer)
                } else {
                    find_class(env, b"android/os/Build$VERSION\0")
                };
                !cls.is_null()
            }
            4 | 9 | 12 => exception_pending(env),
            5 | 10 | 13 => {
                super::clear_exception(env);
                false
            }
            6 | 8 | 14 => {
                delete_local_ref(env, cls);
                false
            }
            7 => {
                let (index, name, sig) = if shaper {
                    (FN_GET_FIELD_ID, c"tier2Shaper", c"Ljava/lang/Object;")
                } else {
                    (FN_GET_STATIC_FIELD_ID, c"SDK_INT", c"I")
                };
                let f: extern "C" fn(JNIEnv, JClass, *const c_char, *const c_char) -> JObject =
                    std::mem::transmute(env_fn(env, index));
                fid = f(env, cls, name.as_ptr(), sig.as_ptr());
                !fid.is_null()
            }
            11 => {
                if shaper {
                    let f: extern "C" fn(JNIEnv, JObject, JObject) -> JObject =
                        std::mem::transmute(env_fn(env, FN_GET_OBJECT_FIELD));
                    obj = f(env, measurer, fid);
                } else {
                    let f: extern "C" fn(JNIEnv, JClass, JObject) -> i32 =
                        std::mem::transmute(env_fn(env, FN_GET_STATIC_INT_FIELD));
                    sdk = f(env, cls, fid);
                }
                false
            }
            15 => {
                delete_local_ref(env, obj);
                false
            }
            _ => unreachable!(),
        };
        op = crate::ah_k::ah_jni_lookup(shaper, op, yes).unwrap();
    }
}
