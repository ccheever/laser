use crate::ah_k as transfer;

unsafe fn new_jstring(env: JNIEnv, s: &str) -> JString {
    let units = vm::units(s);
    let mut state = [0; 5];
    match transfer::ah_transfer_start(&mut state, 4, true, units.len() as u64).unwrap() {
        3 => {
            throw_refusal(
                env,
                &format!("jni.string-overflow: {} utf16 units", units.len()),
            );
            ptr::null_mut()
        }
        13 => {
            let f: extern "C" fn(JNIEnv, *const u16, JSize) -> JString =
                std::mem::transmute(env_fn(env, FN_NEW_STRING));
            let p = if units.is_empty() {
                ptr::null()
            } else {
                units.as_ptr()
            };
            let js = f(env, p, state[2] as i32);
            if transfer::ah_transfer_complete(&mut state, 13, (!js.is_null()) as i32).unwrap() == 2
            {
                js
            } else {
                ptr::null_mut()
            }
        }
        _ => ptr::null_mut(),
    }
}
unsafe fn try_read_jstring(env: JNIEnv, s: JString) -> Option<String> {
    read_units(env, s, 1)
}
unsafe fn try_read_jstring_utf16(env: JNIEnv, s: JString) -> Option<String> {
    read_units(env, s, 0)
}
unsafe fn read_jstring(env: JNIEnv, s: JString) -> String {
    try_read_jstring(env, s).unwrap_or_default()
}

unsafe fn read_units(env: JNIEnv, s: JString, tag: u32) -> Option<String> {
    let mut state = [0; 5];
    let mut units = Vec::new();
    let mut op = transfer::ah_transfer_start(&mut state, tag, !s.is_null(), 0).unwrap();
    loop {
        let result = match op {
            0 => return None,
            1 => return Some(String::new()),
            2 => {
                let mut output = String::new();
                let mut tail = units.as_slice();
                while !tail.is_empty() {
                    let mut n = tail.len().min(65536);
                    if n < tail.len() && (0xd800..=0xdbff).contains(&tail[n - 1]) {
                        n -= 1;
                    }
                    let raw: Vec<_> = tail[..n]
                        .iter()
                        .flat_map(|u: &u16| u.to_le_bytes())
                        .collect();
                    let mut buf = vec![0; 3 * n];
                    let used = transfer::ah_fields_decode_utf16_strict(&raw, &mut buf).unwrap();
                    buf.truncate(usize::try_from(used).ok()?);
                    output.push_str(std::str::from_utf8(&buf).ok()?);
                    tail = &tail[n..];
                }
                return Some(output);
            }
            6 => {
                let len: extern "C" fn(JNIEnv, JString) -> JSize =
                    std::mem::transmute(env_fn(env, FN_GET_STRING_LENGTH));
                len(env, s)
            }
            7 | 12 => raw::exception_pending(env) as i32,
            8 => {
                units.resize(state[2] as usize, 0u16);
                let region: extern "C" fn(JNIEnv, JString, JSize, JSize, *mut u16) =
                    std::mem::transmute(env_fn(env, FN_GET_STRING_REGION));
                region(env, s, 0, state[2] as i32, units.as_mut_ptr());
                0
            }
            _ => unreachable!(),
        };
        op = transfer::ah_transfer_complete(&mut state, op, result).unwrap();
    }
}
unsafe fn new_string_array(env: JNIEnv, items: &[String]) -> JObjectArray {
    let mut st = [0; 5];
    let mut op = transfer::ah_transfer_start(&mut st, 6, true, items.len() as u64).unwrap();
    let mut cls = ptr::null_mut();
    let mut arr = ptr::null_mut();
    let mut js = ptr::null_mut();
    loop {
        let result = match op {
            0 => return ptr::null_mut(),
            2 => return arr,
            3 => {
                throw_refusal(env, &format!("jni.array-overflow: {} items", items.len()));
                return ptr::null_mut();
            }
            16 => {
                cls = find_class(env, b"java/lang/String\0");
                (!cls.is_null()) as i32
            }
            17 => {
                let mk: extern "C" fn(JNIEnv, JSize, JClass, JObject) -> JObjectArray =
                    std::mem::transmute(env_fn(env, FN_NEW_OBJECT_ARRAY));
                arr = mk(env, st[2] as i32, cls, ptr::null_mut());
                delete_local_ref(env, cls);
                (!arr.is_null()) as i32
            }
            18 => {
                js = new_jstring(env, &items[st[4] as usize]);
                (!js.is_null()) as i32
            }
            19 | 21 => raw::exception_pending(env) as i32,
            20 => {
                let set: extern "C" fn(JNIEnv, JObjectArray, JSize, JObject) =
                    std::mem::transmute(env_fn(env, FN_SET_OBJECT_ARRAY_ELEMENT));
                set(env, arr, st[4] as i32, js);
                delete_local_ref(env, js);
                0
            }
            22 => {
                delete_local_ref(env, js);
                delete_local_ref(env, arr);
                0
            }
            23 => {
                delete_local_ref(env, arr);
                0
            }
            _ => unreachable!(),
        };
        op = transfer::ah_transfer_complete(&mut st, op, result).unwrap();
    }
}
