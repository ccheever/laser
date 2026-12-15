use super::k;
#[cfg(not(aim_text_only))]
use super::ShownIdentity;
#[cfg(not(aim_text_only))]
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
#[cfg(not(aim_text_only))]
pub(super) fn live(generation: Option<u32>, wanted: u32) -> bool {
    k::aim_live(generation.is_some(), wanted, generation.unwrap_or_default()).unwrap()
}

// The existing caller promises a readable, immutable span for the loan.
pub(super) unsafe fn read<'a>(bytes: *const u8, len: usize) -> Result<&'a str, String> {
    read_windows(bytes, len, u32::MAX as usize)
}

pub(super) unsafe fn read_windows<'a>(
    bytes: *const u8,
    len: usize,
    width: usize,
) -> Result<&'a str, String> {
    assert!((4..=u32::MAX as usize).contains(&width));
    let data = if len == 0 || bytes.is_null() {
        &[]
    } else {
        std::slice::from_raw_parts(bytes, len)
    };
    let mut diagnostic = [0; 80];
    if k::aim_span(data.len() as u64).unwrap() && data.len() <= width {
        let n = k::aim_read(len != 0 && bytes.is_null(), data, &mut diagnostic).unwrap() as usize;
        if n != 0 {
            return Err(String::from_utf8(diagnostic[..n].to_vec()).unwrap());
        }
    } else {
        let mut at = 0;
        while at < data.len() {
            let end = at + width.min(data.len() - at);
            let reply =
                k::aim_read_piece(&data[at..end], at as u64, end < data.len(), &mut diagnostic)
                    .unwrap();
            match reply {
                0 => at = end,
                1..=0xffff_ffff => {
                    return Err(String::from_utf8(diagnostic[..reply as usize].to_vec()).unwrap())
                }
                _ => at += reply as u32 as usize,
            }
        }
    }
    // Retain Rust's safety check when constructing a borrowed str at the FFI.
    Ok(std::str::from_utf8(data).expect("K accepted invalid UTF-8"))
}
