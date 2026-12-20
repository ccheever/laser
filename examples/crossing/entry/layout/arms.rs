// @ref LLP 0049.017.013.013#page-composition
unsafe extern "C" {
    fn laser_k_groups__flow_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn dirty_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn copy_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn safe_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn tuned_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn vector_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn other_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(any(broadcast_trial, schedule_trial))]
    fn laser_k_groups__prior_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(broadcast_trial)]
    fn laser_k_groups__bridge_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(broadcast_trial)]
    fn laser_k_groups__wide_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(broadcast_trial)]
    fn laser_k_groups__tree_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(broadcast_trial)]
    fn laser_k_groups__parallel_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(any(broadcast_trial, tree_trial, schedule_trial))]
    fn matched_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(broadcast_trial)]
    fn scalar_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(schedule_trial)]
    fn laser_k_groups__direct_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(schedule_trial)]
    fn ordinary_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    #[cfg(schedule_trial)]
    fn straight_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
    fn expert_flowline(a: View, b: View, s: u32, o: *mut u32) -> u32;
}

fn methods(_: bool, _: &str) -> Vec<(&'static str, Method)> {
    vec![
        ("k", Pair(laser_k_groups__flow_flowline)),
        ("same", Pair(laser_k_groups__flow_flowline)),
        ("copy", Pair(copy_flowline)),
        ("safe", Pair(safe_flowline)),
        ("tuned", Pair(tuned_flowline)),
        ("vector", Pair(vector_flowline)),
        ("other", Pair(other_flowline)),
        ("expert", Pair(expert_flowline)),
        #[cfg(not(any(broadcast_trial, tree_trial, schedule_trial)))]
        ("encore", Pair(expert_flowline)),
        #[cfg(any(broadcast_trial, schedule_trial))]
        ("prior", Pair(laser_k_groups__prior_flowline)),
        #[cfg(broadcast_trial)]
        ("bridge", Pair(laser_k_groups__bridge_flowline)),
        #[cfg(broadcast_trial)]
        ("scalar", Pair(scalar_flowline)),
        #[cfg(broadcast_trial)]
        ("wide", Pair(laser_k_groups__wide_flowline)),
        #[cfg(any(broadcast_trial, tree_trial, schedule_trial))]
        ("matched", Pair(matched_flowline)),
        #[cfg(broadcast_trial)]
        ("tree", Pair(laser_k_groups__tree_flowline)),
        #[cfg(broadcast_trial)]
        ("parallel", Pair(laser_k_groups__parallel_flowline)),
        #[cfg(schedule_trial)]
        ("direct", Pair(laser_k_groups__direct_flowline)),
        #[cfg(schedule_trial)]
        ("ordinary", Pair(ordinary_flowline)),
        #[cfg(schedule_trial)]
        ("straight", Pair(straight_flowline)),
        ("repeat", Pair(safe_flowline)),
    ]
}

#[cfg(schedule_trial)]
include!("../schedule/offsets.rs");

fn pages(path: &str) {
    #[cfg(schedule_trial)]
    offsets();
    let (g, _) = laser_ir::load_k_selection(std::path::Path::new(path)).unwrap();
    let mut z = 577;
    let mut count = 0;
    let mut distinguishes = false;
    for n in [1usize, 4, 8, 17, 33, 65, 257] {
        for cut in 0..=n {
            for short in 0..4 {
                let x = (0..n + 2).map(|_| random(&mut z)).collect::<Vec<_>>();
                let y = (0..n + 4).map(|_| random(&mut z)).collect::<Vec<_>>();
                let origin = random(&mut z);
                let left = if short & 1 == 0 {
                    cut + 1
                } else {
                    cut.saturating_sub(1)
                };
                let right = if short & 2 == 0 {
                    n - cut + 1
                } else {
                    (n - cut).saturating_sub(1)
                };
                let run = |f: &mut dyn FnMut(&mut [u32], &mut [u32], u32) -> u32, stale: bool| {
                    let (mut a, mut b) = (x.clone(), y.clone());
                    let mid = f(&mut a[1..1 + cut], &mut b[1..1 + left], origin);
                    let end = f(
                        &mut a[1 + cut..1 + n],
                        &mut b[2 + cut..2 + cut + right],
                        if stale { origin } else { mid },
                    );
                    (mid, end, a, b)
                };
                let mut spec =
                    |a: &mut [u32], b: &mut [u32], s| oracle(false, "flowline", a, b, s, 0);
                let want = run(&mut spec, false);
                if short == 0 && cut > 0 && cut < n {
                    distinguishes |= run(&mut spec, true) != want;
                }
                assert_eq!(
                    want,
                    run(
                        &mut |a, b, s| pilot("flowline", &g.modules, a, b, s, 0),
                        false
                    )
                );
                for (tag, f) in methods(false, "flowline") {
                    let got = run(&mut |a, b, s| invoke(f, a, b, s, 0), false);
                    assert_eq!(want, got, "{tag} {n} {cut} {short}");
                }
                count += 1;
            }
        }
    }
    adjacent();
    assert!(distinguishes);
    println!("pages {count} cases, stale origin distinguished");
}

// Leave the low ABI words intact and exercise the caller's freedom
// over high bits. This tail call is used only for correctness.
core::arch::global_asm!(
    ".text\n.p2align 2\n_dirty_flowline:",
    "orr x1,x1,#0xffffffff00000000",
    "orr x3,x3,#0xffff000000000000",
    "orr x4,x4,#0xffffffff00000000",
    "b _laser_k_groups__flow_flowline"
);

fn adjacent() {
    let mut z = 803;
    let mut count = 0;
    let mut controls = methods(false, "flowline");
    controls.push(("high", Pair(dirty_flowline)));
    for n in [0usize, 1, 4, 8, 17, 33, 65, 257] {
        let x = (0..n + 2).map(|_| random(&mut z)).collect::<Vec<_>>();
        let y = (0..n + 5).map(|_| random(&mut z)).collect::<Vec<_>>();
        let s = u32::MAX;
        let (mut a, mut b) = (x.clone(), y.clone());
        let end = oracle(false, "flowline", &mut a[1..1 + n], &mut b[1..4 + n], s, 0);
        for &(tag, f) in &controls {
            let (mut p, mut q) = (x.clone(), y.clone());
            let full = invoke(f, &mut p[1..1 + n], &mut q[1..4 + n], s, 0);
            assert!(p == a && q == b && end == full);
            for cut in 0..=n {
                p.copy_from_slice(&x);
                q.copy_from_slice(&y);
                let mid = invoke(f, &mut p[1..1 + cut], &mut q[1..1 + cut], s, 0);
                assert_eq!(mid, if cut == 0 { s } else { b[cut] });
                let joined = invoke(f, &mut p[1 + cut..1 + n], &mut q[1 + cut..1 + n], mid, 0);
                assert!(p == a && q == b && joined == full, "{tag} {n} {cut}");
            }
        }
        count += n + 1;
    }
    println!("adjacent {count} cuts including high bits");
}

include!("timing.rs");
