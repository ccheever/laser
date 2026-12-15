mod k { include!(env!("EO_CONST_ABI")); }
const FLAGS: Result<u32,k::ffi::LaserError> = k::eo_mask(5);
fn main() { assert_eq!(FLAGS.unwrap(),5); }
