
/// Lend the active thread's declarations without exporting the intern table.
#[doc(hidden)]
pub fn design_profile_names() -> Vec<u8> {
    DECLARED.with(|names| {
        let mut bytes=Vec::new();
        for (name,_,_) in names.borrow().iter() {
            bytes.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
            bytes.extend(name.as_bytes());
        }
        bytes
    })
}
