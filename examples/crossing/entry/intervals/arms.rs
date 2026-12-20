// @ref LLP 0049.017.013.012#work-and-evidence
unsafe extern "C" {
    fn laser_k_groups__exact_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_exact(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__old_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn shift_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn rust_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn pairs_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn vector_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn schedule_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn safe_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn expert_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
}

fn methods(_: bool, name: &str) -> Vec<(&'static str, Method)> {
    assert_eq!(name, "twist");
    vec![
        ("k", Pair(laser_k_groups__exact_twist)),
        ("copy", Pair(copy_exact)),
        ("old", Pair(laser_k_groups__old_twist)),
        ("shift", Pair(shift_twist)),
        ("rust", Pair(rust_twist)),
        ("pairs", Pair(pairs_twist)),
        ("vector", Pair(vector_twist)),
        ("schedule", Pair(schedule_twist)),
        ("safe", Pair(safe_twist)),
        ("expert", Pair(expert_twist)),
        ("same", Pair(laser_k_groups__exact_twist)),
        ("repeat", Pair(rust_twist)),
    ]
}

include!("../frames/timing.rs");
