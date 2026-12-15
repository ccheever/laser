#[cfg(test)]
fn lo_graph_contract() {
    let mut units = budget::lo_empty();
    for (name, deps) in [("a", vec!["b", "x"]), ("b", vec!["a"])] {
        units
            .packages
            .insert(name.into(), lo_package(deps.into_iter().map(String::from)));
    }
    for _ in 0..2 {
        assert_eq!(units.closure("a"), ["a", "b", "x"]);
        assert_eq!(units.work.counts().dependency_edges, 5);
        assert_eq!(units.work.counts().closures, 1);
        assert!(units.closure("absent").is_empty());
    }
}
