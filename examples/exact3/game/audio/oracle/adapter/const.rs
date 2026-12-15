// Only the standalone bindings crate needs this intrinsic. The overlay
// still compiles with the workspace toolchain and unchanged Cargo flags.
#![feature(const_eval_select, core_intrinsics)]
#![allow(internal_features)]
include!(env!("K_BINDINGS"));

#[inline(always)]
pub const fn named(bytes: &[u8], constant: u64) -> u64 {
    const fn known(_: &[u8], value: u64) -> u64 {
        value
    }
    fn dynamic(bytes: &[u8], _: u64) -> u64 {
        ga_named(bytes).unwrap()
    }
    core::intrinsics::const_eval_select((bytes, constant), known, dynamic)
}
