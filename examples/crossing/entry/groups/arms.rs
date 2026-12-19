// @ref LLP 0049.017.013.006#evidence-before-any-speed-claim
unsafe extern "C" {
    fn laser_k_groups__laser_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
    fn copy_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
    fn laser_k_groups__three_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
    fn laser_k_groups__mixed_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
    fn laser_k_values__laser_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
    fn tuned_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
    fn laser_k_groups__laser_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn copy_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_values__laser_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_values__branch_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_values__add_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn select_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn simple_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn tuned_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_groups__laser_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn copy_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_groups__four_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_groups__sixteen_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_values__laser_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn fast_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn scalar_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn tuned_ribbon(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn laser_k_groups__laser_echo(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn copy_echo(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn fast_echo(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    fn scalar_echo(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
}

#[cfg(echo_trial)]
fn methods(_repair: bool, name: &str) -> Vec<(&'static str, Method)> {
    assert!(matches!(name, "echo" | "unrolled"));
    unsafe extern "C" {
        fn rust_three(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
        fn rust_four(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
        fn rust_six(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
        fn rust_eight(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    }
    vec![
        ("k", Sparse(laser_k_groups__laser_echo)),
        ("same", Sparse(laser_k_groups__laser_echo)),
        ("copy", Sparse(copy_echo)),
        ("rust", Sparse(fast_echo)),
        ("scalar", Sparse(scalar_echo)),
        ("three", Sparse(rust_three)),
        ("four", Sparse(rust_four)),
        ("six", Sparse(rust_six)),
        ("eight", Sparse(rust_eight)),
        ("repeat", Sparse(fast_echo)),
    ]
}

#[cfg(seed_trial)]
fn methods(repair: bool, _name: &str) -> Vec<(&'static str, Method)> {
    unsafe extern "C" {
        fn laser_k_groups__seed_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
        fn copy_seed_lift(a: View, b: View, s: u32, out: *mut u32) -> u32;
        fn laser_k_groups__seed_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
        fn copy_seed_repair(a: View, b: View, s: u32, m: u32, out: *mut u32) -> u32;
    }
    if repair {
        vec![
            ("k", Sparse(laser_k_groups__seed_repair)),
            ("same", Sparse(laser_k_groups__seed_repair)),
            ("copy", Sparse(copy_seed_repair)),
            ("previous", Sparse(laser_k_groups__laser_repair)),
            ("rust", Sparse(fast_repair)),
            ("scalar", Sparse(scalar_repair)),
            ("select", Sparse(select_repair)),
            ("simple", Sparse(simple_repair)),
            ("tuned", Sparse(tuned_repair)),
            ("repeat", Sparse(fast_repair)),
        ]
    } else {
        vec![
            ("k", Pair(laser_k_groups__seed_lift)),
            ("same", Pair(laser_k_groups__seed_lift)),
            ("copy", Pair(copy_seed_lift)),
            ("previous", Pair(laser_k_groups__laser_lift)),
            ("control", Pair(copy_lift)),
            ("rust", Pair(fast_lift)),
            ("ordered", Pair(ordered_lift)),
            ("scalar", Pair(scalar_lift)),
            ("tuned", Pair(tuned_lift)),
            ("repeat", Pair(fast_lift)),
        ]
    }
}

#[cfg(not(any(echo_trial, seed_trial, join_trial)))]
fn methods(_repair: bool, name: &str) -> Vec<(&'static str, Method)> {
    match name {
        "lift" => vec![
            ("k", Pair(laser_k_groups__laser_lift)),
            ("same", Pair(laser_k_groups__laser_lift)),
            ("copy", Pair(copy_lift)),
            ("three", Pair(laser_k_groups__three_lift)),
            ("mixed", Pair(laser_k_groups__mixed_lift)),
            ("old", Pair(laser_k_values__laser_lift)),
            ("strict", Pair(laser_lift)),
            ("rust", Pair(fast_lift)),
            ("ordered", Pair(ordered_lift)),
            ("scalar", Pair(scalar_lift)),
            ("tuned", Pair(tuned_lift)),
            ("repeat", Pair(fast_lift)),
        ],
        "repair" | "dense" | "cluster" => vec![
            ("k", Sparse(laser_k_groups__laser_repair)),
            ("same", Sparse(laser_k_groups__laser_repair)),
            ("copy", Sparse(copy_repair)),
            ("old", Sparse(laser_k_values__laser_repair)),
            ("branch", Sparse(laser_k_values__branch_repair)),
            ("add", Sparse(laser_k_values__add_repair)),
            ("rust", Sparse(fast_repair)),
            ("scalar", Sparse(scalar_repair)),
            ("select", Sparse(select_repair)),
            ("simple", Sparse(simple_repair)),
            ("tuned", Sparse(tuned_repair)),
            ("repeat", Sparse(fast_repair)),
        ],
        "ribbon" => vec![
            ("k", Sparse(laser_k_groups__laser_ribbon)),
            ("same", Sparse(laser_k_groups__laser_ribbon)),
            ("copy", Sparse(copy_ribbon)),
            ("four", Sparse(laser_k_groups__four_ribbon)),
            ("sixteen", Sparse(laser_k_groups__sixteen_ribbon)),
            ("old", Sparse(laser_k_values__laser_ribbon)),
            ("rust", Sparse(fast_ribbon)),
            ("scalar", Sparse(scalar_ribbon)),
            ("tuned", Sparse(tuned_ribbon)),
            ("repeat", Sparse(fast_ribbon)),
        ],
        "echo" => vec![
            ("k", Sparse(laser_k_groups__laser_echo)),
            ("same", Sparse(laser_k_groups__laser_echo)),
            ("copy", Sparse(copy_echo)),
            ("rust", Sparse(fast_echo)),
            ("scalar", Sparse(scalar_echo)),
            ("repeat", Sparse(fast_echo)),
        ],
        _ => unreachable!(),
    }
}

fn timed(repair: bool, name: &str, width: usize) -> Vec<(&'static str, Method)> {
    let mut arms = methods(repair, name);
    if let Ok(choice) = std::env::var(format!("REPEAT_{name}_{width}")) {
        let selected = arms.iter().find(|(s, _)| *s == choice).unwrap().1;
        let last = arms.last_mut().unwrap();
        assert_eq!(last.0, "repeat");
        last.1 = selected;
    }
    arms
}
