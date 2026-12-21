// @ref LLP 0049.017.014#chunk-contracts
#[repr(C)]
pub struct Ids {
    ptr: *const u64,
    len: u32,
}

// The host holds the store lock and supplies an initialized slice and a
// distinct reply slot. Compare the same first-match scan at the K ABI.
#[no_mangle]
pub unsafe extern "C" fn rust_locate(
    ids: Ids,
    incarnation: u64,
    owner: u64,
    needle: u64,
    reply: *mut u64,
) -> u32 {
    let found = if ids.len != 0 && incarnation != 0 && incarnation == owner && needle != 0 {
        unsafe { std::slice::from_raw_parts(ids.ptr, ids.len as usize) }
            .iter()
            .position(|&id| id == needle)
    } else {
        None
    };
    unsafe { reply.write(found.map_or(0, |i| i as u64 + 1)) };
    0
}
