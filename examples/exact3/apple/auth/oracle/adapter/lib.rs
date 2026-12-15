#![allow(non_snake_case)]
include!(env!("AA_BINDING"));
#[link(name = "aa", kind = "static")]
extern "C" {}
include!("sheet.rs");
mod keychain;
pub use keychain::*;
#[cfg(target_vendor = "apple")]
mod security;
#[cfg(target_vendor = "apple")]
pub use security::Security;
