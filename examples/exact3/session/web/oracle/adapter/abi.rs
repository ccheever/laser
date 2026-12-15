#![allow(unused)]
include!("sw.rs");
#[link(name = "sw", kind = "static")]
unsafe extern "C" {}
