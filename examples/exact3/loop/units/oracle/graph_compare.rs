fn lo_graph_compare() -> usize {
    let mut state = 0x5ca11ab1effu64;
    let mut draw = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state ^ (state >> 33)
    };
    let mut calls = 0;
    for _ in 0..10_000 {
        let n = 1 + draw() as usize % 18;
        let mut units = budget::lo_empty();
        for i in 0..n {
            let deps = (0..=n)
                .filter(|_| draw() % 5 == 0)
                .map(|j| format!("unit{j}"));
            units.packages.insert(format!("unit{i}"), lo_package(deps));
        }
        let g = LoGraph::new(&units);
        for _ in 0..100 {
            let name = format!("unit{}", draw() as usize % (n + 2));
            assert_eq!(units.closure(&name), g.reach(&name).0);
            calls += 1;
        }
    }
    calls
}
