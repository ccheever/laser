fn main() {
    for n in [1000, 64000] {
        for scan in [false, true] {
            let result =
                resource_user_range_law(n, scan.then_some(PresentFault::ScanResourceUsers));
            if let Err(msg) = &result {
                assert!(msg.contains("resource user lookup took"));
            }
            let sparse = high_scope_law(n, scan.then_some(PresentFault::DenseScopes));
            if let Err(msg) = &sparse {
                assert!(msg.contains("present scope touched"));
            }
            println!("{n} {scan} {} {}", result.is_ok(), sparse.is_ok());
        }
    }
    for n in [8_000, 64_000] {
        for mode in 0..3 {
            let mut sim = Sim::new::<Disjoint>(Field { n, k: 10 }, 1, Identity::default()).unwrap();
            if mode == 1 { sim.seed_present(PresentSeed::WalkEveryMark); }
            if mode == 2 { sim.inject_present(PresentFault::GatherUnrelated); }
            sim.advance(2, &Settings::default());
            sim.step(1);
            sim.reset_counters();
            sim.present(&Settings::default());
            let w = sim.present_work();
            let cost = w.visited + w.copied + w.comparisons + w.membership + w.page_probes + w.row_probes;
            println!("members {n} {mode} {} {}", w.gathered, cost <= 2560 && w.allocated <= 4064);
        }
    }
}
