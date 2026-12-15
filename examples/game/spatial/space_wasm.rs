#[path = "space_diff.rs"]
mod checks;
#[no_mangle]
pub extern "C" fn space_checks() -> u32 {
    checks::run()
}
#[no_mangle]
pub extern "C" fn space_ties() -> u32 {
    checks::ties()
}
use checks::search;
