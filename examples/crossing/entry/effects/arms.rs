// @ref LLP 0049.017.013.010#decision-rule
unsafe extern "C" {
    fn laser_k_groups__both32_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__flat32_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__flat16_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__flags32_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__flags16_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__address32_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__address16_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__both16_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__setup_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__mixed_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn iterator_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn four_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn eight_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn sixteen_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn selective_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn matched_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn expert_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_both32(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__laser_mark(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn copy_mark(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn rust_mark(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
}

fn methods(_: bool, name: &str) -> Vec<(&'static str, Method)> {
    if name == "mark" {
        return vec![
            ("k", Sparse(laser_k_groups__laser_mark)),
            ("copy", Sparse(copy_mark)),
            ("rust", Sparse(rust_mark)),
        ];
    }
    vec![
        ("k", Pair(laser_k_groups__both32_delta)),
        ("flat32", Pair(laser_k_groups__flat32_delta)),
        ("flat16", Pair(laser_k_groups__flat16_delta)),
        ("flags32", Pair(laser_k_groups__flags32_delta)),
        ("flags16", Pair(laser_k_groups__flags16_delta)),
        ("address32", Pair(laser_k_groups__address32_delta)),
        ("address16", Pair(laser_k_groups__address16_delta)),
        ("both16", Pair(laser_k_groups__both16_delta)),
        ("setup", Pair(laser_k_groups__setup_delta)),
        ("mixed", Pair(laser_k_groups__mixed_delta)),
        ("rust", Pair(iterator_delta)),
        ("four", Pair(four_delta)),
        ("eight", Pair(eight_delta)),
        ("sixteen", Pair(sixteen_delta)),
        ("selective", Pair(selective_delta)),
        ("matched", Pair(matched_delta)),
        ("expert", Pair(expert_delta)),
        ("copy", Pair(copy_both32)),
        ("same", Pair(laser_k_groups__both32_delta)),
        ("repeat", Pair(iterator_delta)),
    ]
}
include!("../frames/timing.rs");
