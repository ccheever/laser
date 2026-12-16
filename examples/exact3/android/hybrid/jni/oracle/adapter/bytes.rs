use crate::ah_k as k;

struct Bytes {
    slot: [u64; 7],
    loan: [u32; 5],
}
impl Bytes {
    fn begin(env: JNIEnv, arr: JByteArray, write: bool, n: usize) -> (Self, u32) {
        let mut cursor = Self {
            slot: [0; 7],
            loan: [0; 5],
        };
        let status = k::ah_jni_bytes_begin(
            &mut cursor.slot,
            &mut cursor.loan,
            env as u64,
            arr as u64,
            write,
            n as u64,
        )
        .unwrap();
        (cursor, status)
    }
    fn reply(&mut self, value: i32) -> u32 {
        let [owner, generation, ticket, ..] = self.slot;
        let op = self.loan[1];
        k::ah_jni_bytes_reply(
            &mut self.slot,
            &mut self.loan,
            owner,
            generation as u32,
            ticket,
            op,
            value,
            false,
        )
        .unwrap()
    }
}
pub(super) unsafe fn read_byte_array(env: JNIEnv, arr: JByteArray) -> Option<Vec<u8>> {
    let (mut cursor, mut status) = Bytes::begin(env, arr, false, 0);
    let mut data = ptr::null_mut();
    let mut bytes = Vec::new();
    loop {
        match status {
            0 => return Some(bytes),
            1 => {
                bytes.resize(cursor.loan[2] as usize, 0);
                status =
                    k::ah_jni_bytes_reserve(&mut cursor.slot, &cursor.loan, bytes.len() as u32)
                        .unwrap();
                continue;
            }
            4 => {}
            _ => return None,
        }
        let result = match cursor.loan[1] {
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
                    bytes.copy_from_slice(slice::from_raw_parts(
                        data.cast::<u8>(),
                        cursor.loan[2] as usize,
                    ));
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
        status = cursor.reply(result);
    }
}
pub(super) unsafe fn new_byte_array(env: JNIEnv, data: &[u8]) -> JByteArray {
    let mut arr = ptr::null_mut();
    let (mut cursor, mut status) = Bytes::begin(env, arr, true, data.len());
    while status == 4 {
        let n = cursor.loan[2] as i32;
        let result = match cursor.loan[1] {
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
        status = cursor.reply(result);
    }
    if cursor.loan[1] == 3 {
        throw_refusal(env, &format!("jni.array-overflow: {} bytes", data.len()));
    }
    if status == 0 {
        arr
    } else {
        ptr::null_mut()
    }
}
