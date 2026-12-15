use super::{k, ShownIdentity};
pub(super) fn same(previous: Option<ShownIdentity>, shown: ShownIdentity) -> bool {
    let a = previous.unwrap_or(shown).construction;
    let b = shown.construction;
    k::aim_identity(
        previous.is_some(),
        a.stamp == b.stamp,
        a.session,
        b.session,
        a.generation,
        b.generation,
    )
    .unwrap()
}
pub(super) fn live(generation: Option<u32>, wanted: u32) -> bool {
    k::aim_live(generation.is_some(), wanted, generation.unwrap_or_default()).unwrap()
}

// The existing caller promises a readable, immutable span for the loan.
pub(super) unsafe fn read<'a>(bytes: *const u8, len: usize) -> Result<&'a str, String> {
    if !bytes.is_null() && !k::aim_span(len as u64).unwrap() {
        return Err("UTF-8 input exceeds the image ABI length".into());
    }
    let data = if len == 0 || bytes.is_null() {
        &[]
    } else {
        std::slice::from_raw_parts(bytes, len)
    };
    let mut diagnostic = [0; 80];
    let n = k::aim_read(len != 0 && bytes.is_null(), data, &mut diagnostic).unwrap() as usize;
    if n != 0 {
        return Err(String::from_utf8(diagnostic[..n].to_vec()).unwrap());
    }
    // Retain Rust's safety check when constructing a borrowed str at the FFI.
    Ok(std::str::from_utf8(data).expect("K accepted invalid UTF-8"))
}
