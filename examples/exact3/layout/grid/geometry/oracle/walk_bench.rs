fn exercise(trees: &[(SimpleTree, NodeKey)], candidate: bool, hinted: bool) -> (u128, u64) {
    let clock = std::time::Instant::now();
    let mut checksum = 0u64;
    for i in 0..2048 {
        let (tree, node) = std::hint::black_box(&trees[i % trees.len()]);
        let mut left = 64;
        let answer = if candidate {
            projected::walk(tree, *node, &mut left, hinted)
        } else {
            geometry::walk(tree, *node, &mut left, hinted)
        };
        checksum = checksum
            .wrapping_mul(37)
            .wrapping_add((u64::from(left) << 1) | u64::from(answer));
    }
    (clock.elapsed().as_nanos(), checksum)
}

fn main() {
    let mut trees = Vec::new();
    for n in [0, 1, 2, 7, 31, 32, 64, 65] {
        let mut t = SimpleTree::default();
        let block = || BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        let node = t.insert(None, block());
        for _ in 0..n {
            t.insert(Some(node), block());
        }
        trees.push((t, node));
    }
    let hinted = std::env::args().nth(1).unwrap() == "natural-item";
    let run = |candidate| exercise(&trees, candidate, hinted);
    if let Some(arm) = std::env::args().nth(2) {
        println!("{}", run(arm == "k").1);
        return;
    }
    assert_eq!(run(false).1, run(true).1);
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let first = pair % 2 == 0;
        let a = run(first);
        let b = run(!first);
        let control = run(false);
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, control.1);
        let (r, k, name) = if first { (b, a, "k") } else { (a, b, "rust") };
        println!("{pair},{name},2048,{},{},{},{}", r.0, k.0, control.0, r.1);
    }
}
