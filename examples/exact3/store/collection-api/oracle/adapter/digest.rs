use crate::Invalid;
pub fn digest_id<'a>(parts: impl IntoIterator<Item = &'a str>) -> Result<u32, Invalid> {
    let mut sizes = Vec::new();
    let mut input = Vec::new();
    for part in parts {
        sizes.push(u32::try_from(part.len()).map_err(|_| Invalid::Length)?);
        input.extend(part.as_bytes());
    }
    let id = ca_boundary::ffi::ca_digest_id(&input, &sizes).unwrap();
    u32::try_from(id).map_err(|_| Invalid::Length)
}
