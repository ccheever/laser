use crate::ah_k as k;

// These are opaque ABI loans for AhRequest and AhVmLoan. K initializes
// the fields and validates owner, generation, ticket and operation.
fn complete(slot: &mut [u64; 7], loan: &mut [u32; 5], value: i32) -> u32 {
    let [owner, generation, ticket, ..] = *slot;
    let op = loan[1];
    k::ah_jni_bytes_reply(
        slot,
        loan,
        owner,
        generation as u32,
        ticket,
        op,
        value,
        false,
    )
    .unwrap()
}
pub(super) unsafe fn read_byte_array(env: JNIEnv, arr: JByteArray) -> Option<Vec<u8>> {
    let (mut slot, mut loan) = ([0; 7], [0; 5]);
    let mut status =
        k::ah_jni_bytes_begin(&mut slot, &mut loan, env as u64, arr as u64, false, 0).unwrap();
    let mut data = ptr::null_mut();
    let mut bytes = Vec::new();
    loop {
        match status {
            0 => return Some(bytes),
            1 => {
                bytes.resize(loan[2] as usize, 0);
                status = k::ah_jni_bytes_reserve(&mut slot, &loan, bytes.len() as u32).unwrap();
                continue;
            }
            4 => {}
            _ => return None,
        }
        let result = match loan[1] {
            6 => {
                let len: extern "C" fn(JNIEnv, JByteArray) -> JSize =
                    std::mem::transmute(env_fn(env, FN_GET_ARRAY_LENGTH));
                len(env, arr)
            }
            9 => {
                let get: extern "C" fn(JNIEnv, JByteArray, *mut JBoolean) -> *mut JByte =
                    std::mem::transmute(env_fn(env, FN_GET_BYTE_ARRAY_ELEMENTS));
                data = get(env, arr, ptr::null_mut());
                if !data.is_null() {
                    assert!(k::ah_jni_copy(
                        slice::from_raw_parts(data.cast::<u8>(), loan[2] as usize,),
                        &mut bytes
                    )
                    .unwrap());
                }
                (!data.is_null()) as i32
            }
            10 => {
                let rel: extern "C" fn(JNIEnv, JByteArray, *mut JByte, JInt) =
                    std::mem::transmute(env_fn(env, FN_RELEASE_BYTE_ARRAY_ELEMENTS));
                rel(env, arr, data, JNI_ABORT);
                0
            }
            _ => unreachable!(),
        };
        status = complete(&mut slot, &mut loan, result);
    }
}
pub(super) unsafe fn new_byte_array(env: JNIEnv, data: &[u8]) -> JByteArray {
    let mut arr = ptr::null_mut();
    let (mut slot, mut loan) = ([0; 7], [0; 5]);
    let mut status = k::ah_jni_bytes_begin(
        &mut slot,
        &mut loan,
        env as u64,
        arr as u64,
        true,
        data.len() as u64,
    )
    .unwrap();
    while status == 4 {
        let n = loan[2] as i32;
        let result = match loan[1] {
            14 => {
                let mk: extern "C" fn(JNIEnv, JSize) -> JByteArray =
                    std::mem::transmute(env_fn(env, FN_NEW_BYTE_ARRAY));
                arr = mk(env, n);
                (!arr.is_null()) as i32
            }
            15 => {
                let set: extern "C" fn(JNIEnv, JByteArray, JSize, JSize, *const JByte) =
                    std::mem::transmute(env_fn(env, FN_SET_BYTE_ARRAY_REGION));
                set(env, arr, 0, n, data.as_ptr().cast());
                0
            }
            _ => unreachable!(),
        };
        status = complete(&mut slot, &mut loan, result);
    }
    if loan[1] == 3 {
        throw_refusal(env, &super::vm::notice(3, "", data.len(), 0));
    }
    if status == 0 {
        arr
    } else {
        ptr::null_mut()
    }
}
