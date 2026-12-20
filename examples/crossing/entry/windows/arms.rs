// @ref LLP 0049.017.013.011#experiment
unsafe extern "C" {
    fn parallel_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn deferred_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn expert_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn pairs_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn vector_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__window_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__previous_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__carried_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__expanded_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn expert_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn iterator_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn four_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn eight_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn sixteen_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn selective_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn matched_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn overlap_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn front_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_window(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__twist_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn rust_twist(a: View, b: View, s: u32, o: *mut u32) -> u32;
}

fn methods(_: bool, name: &str) -> Vec<(&'static str, Method)> {
    if name == "twist" {
        return vec![
            ("k", Pair(laser_k_groups__twist_twist)),
            ("copy", Pair(copy_twist)),
            ("rust", Pair(rust_twist)),
            ("pairs", Pair(pairs_twist)),
            ("vector", Pair(vector_twist)),
            ("expert", Pair(expert_twist)),
            ("same", Pair(laser_k_groups__twist_twist)),
            ("repeat", Pair(rust_twist)),
        ];
    }
    vec![
        ("k", Pair(laser_k_groups__window_delta)),
        ("previous", Pair(laser_k_groups__previous_delta)),
        ("carried", Pair(laser_k_groups__carried_delta)),
        ("expanded", Pair(laser_k_groups__expanded_delta)),
        ("expert", Pair(expert_delta)),
        ("rust", Pair(iterator_delta)),
        ("four", Pair(four_delta)),
        ("eight", Pair(eight_delta)),
        ("sixteen", Pair(sixteen_delta)),
        ("selective", Pair(selective_delta)),
        ("matched", Pair(matched_delta)),
        ("overlap", Pair(overlap_delta)),
        ("front", Pair(front_delta)),
        ("deferred", Pair(deferred_delta)),
        ("parallel", Pair(parallel_delta)),
        ("copy", Pair(copy_window)),
        ("same", Pair(laser_k_groups__window_delta)),
        ("repeat", Pair(iterator_delta)),
    ]
}

include!("../frames/timing.rs");
