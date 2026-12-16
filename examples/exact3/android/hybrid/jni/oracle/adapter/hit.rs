pub(super) unsafe fn jni_hits(env: JNIEnv, nodes: JLongArray) -> Vec<u64> {
    let mut values = Vec::new();
    if crate::ah_k::ah_jni_hits(!nodes.is_null(), false, 0).unwrap() == u32::MAX {
        let length: extern "C" fn(JNIEnv, JArray) -> JSize =
            std::mem::transmute(env_fn(env, FN_GET_ARRAY_LENGTH));
        let n = crate::ah_k::ah_jni_hits(true, true, length(env, nodes)).unwrap();
        if n != 0 {
            values.resize(n as usize, 0u64);
            let read: extern "C" fn(JNIEnv, JLongArray, JSize, JSize, *mut JLong) =
                std::mem::transmute(env_fn(env, FN_GET_LONG_ARRAY_REGION));
            read(env, nodes, 0, n as JSize, values.as_mut_ptr().cast());
        }
    }
    values
}
