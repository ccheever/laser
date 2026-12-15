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
    // A cancellation still takes precedence over an unusable callback.
    let callback = if u32::try_from(callback.len()).is_ok() {
        callback
    } else {
        ""
    };
    let mut buf = vec![0; callback.len()];
    match ffi::aa_answer(end as u32, callback.as_bytes(), &mut buf).unwrap() {
        -1 => Err(AuthError::AccessDenied),
        -2 => Err(AuthError::AuthorizationRefused),
        n => {
            assert_eq!(n, i64::try_from(buf.len()).unwrap());
            Ok(String::from_utf8(buf).unwrap())
        }
    }
}
fn workspace(callback: usize, url: usize) -> Option<usize> {
    let bytes = ffi::aa_workspace(callback.try_into().ok()?, url.try_into().ok()?).unwrap();
    usize::try_from(bytes).ok().filter(|&n| n != 0)
}
fn sheet(cb: &[u8], url: &[u8], null: bool, dst: &mut [u8], size: usize) -> i64 {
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
    let size = workspace(callback.len(), url.len()).ok_or(Refusal::Space)?;
    let mut dst = vec![0; callback.len()];
    match sheet(callback.as_bytes(), url.as_bytes(), false, &mut dst, size) {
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
    // Refuse unrepresentable spans before forming slices or allocating.
    let callback_len = if callback.is_null() { 0 } else { callback_len };
    let url_len = if url.is_null() { 0 } else { url_len };
    let Some(size) = workspace(callback_len, url_len) else {
        return Refusal::Space as isize;
    };
    let cb = unsafe { bytes(callback, callback_len) };
    let url = unsafe { bytes(url, url_len) };
    // Preserve the original C contract even if the client reuses its input.
    let mut tmp = vec![0; cap.min(cb.len())];
    let n = sheet(cb, url, out.is_null(), &mut tmp, size);
    let Ok(result) = isize::try_from(n) else {
        return Refusal::Space as isize;
    };
    if n > 0 {
        let Ok(count) = usize::try_from(n) else {
            return Refusal::Space as isize;
        };
        if count > tmp.len() || out.is_null() {
            return Refusal::Space as isize;
        }
        unsafe { std::ptr::copy_nonoverlapping(tmp.as_ptr(), out, count) }
    }
    result
}
