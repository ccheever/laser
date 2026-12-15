fn native_message(kind: u32, text: &str) -> String {
    let bytes = text.as_bytes();
    let n = gm_host::gm_native_message(kind, bytes, &mut []).unwrap();
    let mut out = vec![0; n as usize];
    gm_host::gm_native_message(kind, bytes, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

pub(super) fn native<T>(operation: &str, run: impl FnOnce() -> T) -> Result<T, String> {
    autoreleasepool(|_| {
        objc2::exception::catch(AssertUnwindSafe(run)).map_err(|_| native_message(0, operation))
    })
}
