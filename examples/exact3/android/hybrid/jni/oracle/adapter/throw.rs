pub(super) unsafe fn throw_refusal(env: JNIEnv, message: &str) {
    let mut op = 1;
    let mut cls = ptr::null_mut();
    loop {
        let yes = match op {
            0 => return,
            1 => exception_pending(env),
            2 => {
                cls = find_class(env, b"java/lang/IllegalStateException\0");
                !cls.is_null()
            }
            3 => {
                let throw: extern "C" fn(JNIEnv, JClass, *const c_char) -> JInt =
                    std::mem::transmute(env_fn(env, FN_THROW_NEW));
                let mut text = super::vm::safe(message).into_bytes();
                text.push(0);
                throw(env, cls, text.as_ptr().cast());
                true
            }
            4 => {
                delete_local_ref(env, cls);
                true
            }
            _ => unreachable!(),
        };
        op = crate::ah_k::ah_jni_throw(op, yes).unwrap();
    }
}
