/// The compilation's version hash.
pub fn compiler_identity() -> u64 {
    cl_ffi::cl_compiler_identity().unwrap()
}
