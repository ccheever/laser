fn lo_graph_log(units: &Units, name: &str, result: &[String], visits: u64) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_GRAPH_OBSERVATIONS") else {
        return;
    };
    let g = LoGraph::new(units);
    let ids: Vec<_> = result.iter().map(|s| g.slot(s)).collect();
    let line = serde_json::to_string(&(
        g.offsets.as_slice(),
        g.edges.as_slice(),
        g.slot(name),
        visits,
        ids,
    ))
    .unwrap();
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

#[test]
fn lo_graph_cases() {
    let mut state = 0x5ca11ab1effu64;
    let mut draw = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state ^ (state >> 33)
    };
    for n in 0..=17 {
        for kind in 0..5 {
            let mut units = budget::lo_empty();
            for i in 0..n {
                let deps = (0..=n)
                    .filter(|&j| match kind {
                        0 => false,
                        1 => true,
                        2 => i + 1 == j,
                        3 => j == (i + 1) % n,
                        _ => draw() % 4 == 0,
                    })
                    .map(|j| format!("unit{j}"));
                units.packages.insert(format!("unit{i}"), lo_package(deps));
            }
            let name = format!("unit{}", if n == 0 { 0 } else { draw() as usize % n });
            let _ = units.closure(&name);
            let before = units.work.counts();
            let _ = units.closure(&name);
            let after = units.work.counts();
            assert_eq!(before.dependency_edges, after.dependency_edges);
            assert_eq!(before.closures, after.closures);
            let _ = units.closure("missing");
        }
    }
}
