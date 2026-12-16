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
// Bound each loan independently of the source length. The extra byte
// lets K select an end that does not cut a UTF-8 scalar.
fn window(bytes: &[u8]) -> &[u8] {
    let loan = &bytes[..bytes.len().min(65537)];
    let n = ffi::aa_window(loan, loan.len() == bytes.len()).unwrap();
    assert!(bytes.is_empty() || n > 0);
    &loan[..usize::try_from(n).unwrap()]
}
pub fn answer(end: SheetEnd, callback: &str) -> Result<String, AuthError> {
    let mut rest = callback.as_bytes();
    let mut buf = Vec::new();
    loop {
        let part = window(rest);
        let start = buf.len();
        buf.resize(start + part.len(), 0);
        match ffi::aa_answer(end as u32, part, &mut buf[start..]).unwrap() {
            -1 => return Err(AuthError::AccessDenied),
            -2 => return Err(AuthError::AuthorizationRefused),
            n => assert_eq!(n, i64::try_from(part.len()).unwrap()),
        }
        rest = &rest[part.len()..];
        if rest.is_empty() {
            return Ok(String::from_utf8(buf).unwrap());
        }
    }
}
// K supplies the absolute bounds. The host lends complete-scalar windows
// and copies the retained bytes without interpreting the parser state.
fn validated_range(bytes: &[u8]) -> Result<&[u8], Refusal> {
    let mut bounds = [0u64; 3];
    let mut rest = bytes;
    loop {
        let part = window(rest);
        if !ffi::aa_url_range(part, &mut bounds).unwrap() {
            return Err(Refusal::Url);
        }
        rest = &rest[part.len()..];
        if rest.is_empty() {
            return Ok(&bytes[bounds[1] as usize..bounds[2] as usize]);
        }
    }
}
fn prepare(cb: &[u8], url: &[u8]) -> Result<(Vec<u8>, usize), Refusal> {
    validated_range(cb)?;
    let mut rest = validated_range(url)?;
    let mut state = [0u8; 38];
    let mut kept = Vec::new();
    loop {
        let (part, tail) = rest.split_at(rest.len().min(65536));
        let start = kept.len();
        kept.resize(start + part.len() + 12, 0);
        let n = ffi::aa_project(part, tail.is_empty(), &mut state, &mut kept[start..]).unwrap();
        kept.truncate(start + usize::try_from(n).map_err(|_| Refusal::Space)?);
        rest = tail;
        if rest.is_empty() {
            let size = workspace(cb.len(), kept.len()).ok_or(Refusal::Space)?;
            return Ok((kept, size));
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
    let (url, size) = prepare(callback.as_bytes(), url.as_bytes())?;
    let mut dst = vec![0; callback.len()];
    match sheet(callback.as_bytes(), &url, false, &mut dst, size) {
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
    let (url, size) = match prepare(cb, url) {
        Ok(parts) => parts,
        Err(code) => return code as isize,
    };
    // Preserve the original C contract even if the client reuses its input.
    let mut tmp = vec![0; cap.min(cb.len())];
    let n = sheet(cb, &url, out.is_null(), &mut tmp, size);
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
