// @ref LLP 0049.017.014#integrated-results
mod inline;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn scalar_register(ptr: *const u8, len: u32) -> u32 {
    // Same live immutable slice as in the other external scalar arms.
    let data = unsafe { core::slice::from_raw_parts(ptr, len as usize) };
    let (n, ascii) = inline::scan(data);
    (n as u32) | ((ascii as u32) << 31)
}
