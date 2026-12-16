/// Host storage lives for one read. K decides when a pending exception
/// stops the read and whether a refusal can be reported.
#[cfg(exact_dynamic_colours)]
pub(super) unsafe fn read_int_array<const N: usize>(
    env: JNIEnv,
    arr: JIntArray,
    label: &str,
) -> Option<[JInt; N]> {
    use crate::ah_k as k;
    let mut words = [0; N];
    let mut state = [0; 5];
    let mut op = k::ah_transfer_start(&mut state, 3, !arr.is_null(), N as u64).unwrap();
    loop {
        let result = match op {
            0 => return None,
            2 => return Some(words),
            4 => {
                throw_refusal(env, &format!("{label}.null: expected {N} words"));
                return None;
            }
            5 => {
                throw_refusal(
                    env,
                    &format!(
                        "{label}.length: expected {N} words, got {}",
                        state[2] as i32
                    ),
                );
                return None;
            }
            6 => {
                let f: extern "C" fn(JNIEnv, JIntArray) -> JSize =
                    std::mem::transmute(env_fn(env, FN_GET_ARRAY_LENGTH));
                f(env, arr)
            }
            7 | 12 => exception_pending(env) as i32,
            11 => {
                let get: extern "C" fn(JNIEnv, JIntArray, JSize, JSize, *mut JInt) =
                    std::mem::transmute(env_fn(env, FN_GET_INT_ARRAY_REGION));
                get(env, arr, 0, state[2] as i32, words.as_mut_ptr());
                0
            }
            _ => unreachable!(),
        };
        op = k::ah_transfer_complete(&mut state, op, result).unwrap();
    }
}
