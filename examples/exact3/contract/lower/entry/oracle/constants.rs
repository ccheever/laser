// Copies of the three support files are staged with a print after the
// reference result. The ordinary integration test keeps its original body.
extern crate self as cl_ffi;
include!("abi/fold.rs");
mod lower_fold_graph;
mod adapter;
mod constant_compatibility;
use adapter::constant;

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut dst = String::new();
    for b in bytes { write!(dst, "{b:02x}").unwrap(); }
    dst
}

fn main() {
    constant_compatibility::constant_matches_the_keyframe_oracle();
}
