// @ref LLP 0049.017.013.005#how-to-decide
unsafe extern "C" {
    fn laser_k_values__laser_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_values__mixed_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_values__matched_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_values__laser_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn laser_k_values__branch_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn laser_k_values__bottom_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn laser_k_values__add_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn laser_k_values__laser_ribbon(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn select_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn simple_repair(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn fast_ribbon(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
    fn scalar_ribbon(a: View, b: View, s: u32, m: u32, o: *mut u32) -> u32;
}

fn methods(repair: bool, name: &str) -> Vec<(&'static str, Method)> {
    if name == "ribbon" {
        vec![
            ("k", Sparse(laser_k_values__laser_ribbon)),
            ("same", Sparse(laser_k_values__laser_ribbon)),
            ("rust", Sparse(fast_ribbon)),
            ("scalar", Sparse(scalar_ribbon)),
        ]
    } else if repair {
        vec![
            ("k", Sparse(laser_k_values__laser_repair)),
            ("same", Sparse(laser_k_values__laser_repair)),
            ("branch", Sparse(laser_k_values__branch_repair)),
            ("bottom", Sparse(laser_k_values__bottom_repair)),
            ("add", Sparse(laser_k_values__add_repair)),
            ("strict", Sparse(laser_repair)),
            ("rust", Sparse(fast_repair)),
            ("scalar", Sparse(scalar_repair)),
            ("select", Sparse(select_repair)),
            ("simple", Sparse(simple_repair)),
        ]
    } else {
        vec![
            ("k", Pair(laser_k_values__laser_lift)),
            ("same", Pair(laser_k_values__laser_lift)),
            ("mixed", Pair(laser_k_values__mixed_lift)),
            ("matched", Pair(laser_k_values__matched_lift)),
            ("strict", Pair(laser_lift)),
            ("bottom", Pair(bottom_lift)),
            ("rust", Pair(fast_lift)),
            ("scalar", Pair(scalar_lift)),
            ("calls", Pair(calls_lift)),
            ("ordered", Pair(ordered_lift)),
        ]
    }
}
