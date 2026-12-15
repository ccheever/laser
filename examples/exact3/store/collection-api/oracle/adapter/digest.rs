use crate::Invalid;
pub fn digest_id<'a>(parts: impl IntoIterator<Item = &'a str>) -> Result<u32, Invalid> {
    let mut state = [0; 25];
    for part in parts {
        // Keep oversized parts out of the u32 slice ABI. K sees their
        // full byte count and decides the result before the next item.
        let bytes = if u32::try_from(part.len()).is_ok() { part.as_bytes() } else { &[] };
        let code = ca_boundary::ffi::ca_digest_part(false, part.len() as u64, bytes, &mut state).unwrap();
        if code != 0 {
            return Err(Invalid::Length);
        }
    }
    let id = ca_boundary::ffi::ca_digest_part(true, 0, &[], &mut state).unwrap();
    u32::try_from(id).map_err(|_| Invalid::Length)
}
