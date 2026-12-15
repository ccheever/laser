#![allow(dead_code, private_interfaces, unused_imports)]
use exact_gpu_device::*;
use exact_gpu_manifest::{dxil::*, vulkan::*, *};
mod bridge {
    pub(crate) use super::compare as k;
    include!("adapter/common.rs");
}
mod typed;
// Compile once. Relink the two independent Rust harnesses with each K archive.
#[path = "compare.rs"]
pub(crate) mod compare;
#[path = "scale.rs"]
mod scale;
unsafe extern "C" {
    fn laser_gm_boundaries(result: *mut bool) -> u32;
}
#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    let comparison = std::panic::catch_unwind(compare::main);
    let scaling = std::panic::catch_unwind(scale::main);
    let typed = std::panic::catch_unwind(typed::check);
    if typed.is_err() {
        eprintln!("typed comparison failure");
        return 1;
    }
    let mut passed = false;
    // The generated bool export writes only this stack slot on success.
    if unsafe { laser_gm_boundaries(&mut passed) } != 0 || !passed {
        eprintln!("private K boundary failure");
        return 1;
    }
    if comparison.is_err() || scaling.is_err() {
        return 1;
    }
    0
}
