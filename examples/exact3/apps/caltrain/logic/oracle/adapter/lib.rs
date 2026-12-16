include!(env!("BINDINGS"));
pub fn export(op: u32, session: u64, ptr: u64, size: u32) -> u32 {
    ffi::cl_export(op, session, ptr, size).unwrap()
}
