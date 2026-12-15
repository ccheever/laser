use exact_auth_oauth::AuthError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Callback = -1,
    Url = -2,
    Redirect = -3,
    Space = -4,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetEnd {
    Callback = 0,
    Cancelled = 1,
    Failed = 2,
}
pub fn answer(end: SheetEnd, callback: &str) -> Result<String, AuthError> {
    let mut buf = vec![0; callback.len()];
    match ffi::aa_answer(end as u32, callback.as_bytes(), &mut buf).unwrap() {
        -1 => Err(AuthError::AccessDenied),
        -2 => Err(AuthError::AuthorizationRefused),
        n => {
            assert_eq!(n, buf.len() as i64);
            Ok(String::from_utf8(buf).unwrap())
        }
    }
}
fn sheet(cb: &[u8], url: &[u8], null: bool, dst: &mut [u8]) -> i64 {
    let size = ffi::aa_workspace(cb.len() as u64, url.len() as u64).unwrap() as usize;
    ffi::aa_sheet(
        cb,
        url,
        null,
        &mut vec![0; url.len()],
        &mut vec![0; size],
        &mut vec![0; size],
        dst,
    )
    .unwrap()
}
pub fn sheet_scheme(callback: &str, url: &str) -> Result<String, Refusal> {
    let mut dst = vec![0; callback.len()];
    match sheet(callback.as_bytes(), url.as_bytes(), false, &mut dst) {
        -1 => Err(Refusal::Callback),
        -2 => Err(Refusal::Url),
        -3 => Err(Refusal::Redirect),
        -4 => Err(Refusal::Space),
        n => {
            dst.truncate(n.try_into().unwrap());
            Ok(String::from_utf8(dst).unwrap())
        }
    }
}
/// # Safety
/// Input pointers must cover their lengths. Output must be writable for cap bytes.
#[no_mangle]
pub unsafe extern "C" fn exact_apple_auth_sheet_scheme(
    callback: *const u8,
    callback_len: usize,
    url: *const u8,
    url_len: usize,
    out: *mut u8,
    cap: usize,
) -> isize {
    unsafe fn bytes<'a>(p: *const u8, n: usize) -> &'a [u8] {
        if p.is_null() {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(p, n) }
        }
    }
    let cb = unsafe { bytes(callback, callback_len) };
    let url = unsafe { bytes(url, url_len) };
    // Preserve the original C contract even if the client reuses its input.
    let mut tmp = vec![0; cap.min(cb.len())];
    let n = sheet(cb, url, out.is_null(), &mut tmp);
    if n > 0 {
        unsafe { std::ptr::copy_nonoverlapping(tmp.as_ptr(), out, n as usize) }
    }
    n as isize
}
