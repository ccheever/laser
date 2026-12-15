// Exercise package boundaries and hiding on a graph with a second path
// and a back edge. The pinned visitor computes all expected decisions.
fn provider_cases() {
    for mask in 0..64u32 {
        let mut text = String::from(
            "type Viewport = {\n  displayMode: string,\n}\n\ncomponent Root:\n  resource vp = exactViewport() as shape Viewport\n  provide\n    env = vp\n  view\n    Middle()\n",
        );
        let mut edges = vec![0, 1, 1, 2];
        if mask & 1 != 0 {
            text.push_str("    Target()\n");
            edges.extend([0, 2]);
        }
        text.push_str("\ncomponent Middle:\n");
        let mut providers = vec![0, 0, 0];
        if mask & 2 != 0 {
            text.push_str("  provide\n    env = none\n");
            providers.extend([1, 0, 1]);
        }
        text.push_str("  view\n    Target()\n\ncomponent Target:\n  inject\n    env: Viewport\n  view\n    text env.displayMode\n");
        if mask & 4 != 0 {
            text.push_str("    Middle()\n");
            edges.extend([2, 1]);
        }
        if mask & 8 != 0 {
            text = text.replace("env = vp", "other = vp");
            providers[1] = 1;
        }
        let packages = vec![(mask >> 4) & 1, (mask >> 5) & 1, 0];
        let file = contract_syntax::parse(&text).unwrap();
        let components: Vec<_> = file
            .components
            .iter()
            .zip(&packages)
            .map(|(c, &p)| (c, if p == 0 { "a" } else { "b" }))
            .collect();
        let expected = platform::check(&file, &components);
        assert!(expected.len() <= 1);
        println!(
            "provider\t{packages:?}\t{edges:?}\t{providers:?}\t{}",
            expected.len()
        );
    }
}
