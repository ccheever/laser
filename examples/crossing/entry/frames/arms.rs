// @ref LLP 0049.017.013.008#experiment-before-raising-limits
unsafe extern "C" {
    fn laser_k_groups__laser_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_supply(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__laser_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__short_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_short(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn iterator_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn selective_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn four_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn eight_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn sixteen_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn matched_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
}

fn methods(_: bool, name: &str) -> Vec<(&'static str, Method)> {
    if name == "lift" {
        return vec![
            ("k", Pair(laser_k_groups__laser_lift)),
            ("copy", Pair(copy_supply)),
            ("rust", Pair(fast_lift)),
        ];
    }
    vec![
        ("k", Pair(laser_k_groups__laser_delta)),
        ("same", Pair(laser_k_groups__laser_delta)),
        ("copy", Pair(copy_delta)),
        ("rust", Pair(iterator_delta)),
        ("selective", Pair(selective_delta)),
        ("four", Pair(four_delta)),
        ("eight", Pair(eight_delta)),
        ("sixteen", Pair(sixteen_delta)),
        ("matched", Pair(matched_delta)),
        ("short", Pair(laser_k_groups__short_delta)),
        ("twin", Pair(copy_short)),
        ("repeat", Pair(iterator_delta)),
    ]
}

include!("timing.rs");
