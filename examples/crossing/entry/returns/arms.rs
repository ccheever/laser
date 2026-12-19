// @ref LLP 0049.017.013.009#revision-for-implementation
unsafe extern "C" {
    fn laser_k_groups__laser_lift(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_duo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__laser_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn iterator_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn four_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn eight_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn sixteen_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn matched_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn selective_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__laser_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn iterator_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn four_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn eight_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn sixteen_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn matched_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn thirtytwo_undo(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__brief_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__flat_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_flat(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_brief(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__direct_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn laser_k_groups__assisted_delta(a: View, b: View, s: u32, o: *mut u32) -> u32;
}

fn methods(_: bool, name: &str) -> Vec<(&'static str, Method)> {
    if name == "lift" {
        return vec![
            ("k", Pair(laser_k_groups__laser_lift)),
            ("copy", Pair(copy_duo)),
            ("rust", Pair(fast_lift)),
        ];
    }
    if name.ends_with("undo") {
        return vec![
            ("k", Pair(laser_k_groups__laser_undo)),
            ("same", Pair(laser_k_groups__laser_undo)),
            ("copy", Pair(copy_undo)),
            ("rust", Pair(iterator_undo)),
            ("four", Pair(four_undo)),
            ("eight", Pair(eight_undo)),
            ("sixteen", Pair(sixteen_undo)),
            ("thirtytwo", Pair(thirtytwo_undo)),
            ("matched", Pair(matched_undo)),
            ("repeat", Pair(iterator_undo)),
        ];
    }
    let (k, copy): (Lift, Lift) = if name == "flat" {
        (laser_k_groups__flat_delta, copy_flat)
    } else if name == "brief" {
        (laser_k_groups__brief_delta, copy_brief)
    } else {
        (laser_k_groups__laser_delta, copy_delta)
    };
    vec![
        ("k", Pair(k)),
        ("same", Pair(k)),
        ("copy", Pair(copy)),
        ("rust", Pair(iterator_delta)),
        ("selective", Pair(selective_delta)),
        ("four", Pair(four_delta)),
        ("eight", Pair(eight_delta)),
        ("sixteen", Pair(sixteen_delta)),
        ("matched", Pair(matched_delta)),
        ("assisted", Pair(laser_k_groups__assisted_delta)),
        ("direct", Pair(laser_k_groups__direct_delta)),
        ("repeat", Pair(iterator_delta)),
    ]
}

fn roundtrip(x: &[u32], y: &[u32], s: u32, a: usize, b: usize) {
    let (mut l, mut r) = (x.to_vec(), y.to_vec());
    let (p, q) = (&mut l[1..=a], &mut r[1..=b]);
    invoke(Pair(laser_k_groups__laser_delta), p, q, s, 0);
    let sum = invoke(Pair(laser_k_groups__laser_undo), p, q, s, 0);
    let expected = if a <= b {
        s as u64 + x[1..=a].iter().map(|&v| v as u64).sum::<u64>()
    } else {
        s as u64
    };
    assert!(sum == expected as u32 && l == x && r == y);
}

include!("../frames/timing.rs");
