// A middle component provides a derive of its own inject. The target
// appears first in the inject stream so a single pass cannot succeed.
fn rounds_cases() {
    for mask in 0..32u32 {
        let mut source = String::from(
            "type Viewport = {\n  displayMode: string,\n}\n\ncomponent Root:\n  resource vp = exactViewport() as shape Viewport\n  provide\n    env = vp\n  view\n    Middle()\n\ncomponent Middle:\n  inject\n    env: Viewport\n  derive forwarded = env\n  provide\n    next = forwarded\n  view\n    Target()\n\ncomponent Target:\n  inject\n    next: Viewport\n  view\n    text next.displayMode\n",
        );
        let mut edges = vec![0, 1, 1, 2];
        let mut provisions = vec![0, 0, 0, 1, 1, 2];
        if mask & 1 != 0 {
            source = source.replace("env = vp", "env = none");
            provisions[2] = 4;
        }
        if mask & 2 != 0 {
            source = source.replace("next = forwarded", "other = forwarded");
            provisions[4] = 2;
        }
        if mask & 4 != 0 {
            source.push_str("    Middle()\n");
            edges.extend([2, 1]);
        }
        let packages = vec![(mask >> 3) & 1, (mask >> 4) & 1, 0];
        let file = contract_syntax::parse(&source).unwrap();
        let components: Vec<_> = file
            .components
            .iter()
            .zip(&packages)
            .map(|(c, &p)| (c, if p == 0 { "a" } else { "b" }))
            .collect();
        let errors = platform::check(&file, &components);
        assert!(errors.len() <= 1);
        if mask == 0 {
            assert_eq!(errors.len(), 1);
        }
        let injects = [2, 1, 3, 1, 0, 1];
        let facts = [3, 17, 3, 0, 1, 2, 1, 0, 0, 0, 0, 0];
        println!(
            "rounds\t{packages:?}\t{edges:?}\t{provisions:?}\t{injects:?}\t{facts:?}\t{}",
            errors.len()
        );
    }
}
