unsafe extern "C" { fn laser_ks_env_zero(out_ret: *mut u32) -> u32; }
const fn make(dst:*mut u32)->u32 { unsafe {laser_ks_env_zero(dst)} }
