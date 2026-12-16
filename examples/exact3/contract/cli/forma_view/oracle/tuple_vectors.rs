fn tuple_fixture() -> exact_forma::Folding {
    let design="forma x\n\naxes\n  size = a | b\n  type = x | y\n\ntheme\n  space.md = 3px\n  gap = space.md\n    when size=b: space.lg\n    when size=b type=y: space.sm\n  pad = calc(gap + space.md)\n";
    exact_forma::traced(|| exact_forma::check(design, &contract_lower::forma_vocab())).unwrap()
}
fn check_tuples(f: &exact_forma::Folding, name: &str, record: bool) {
    let expected = bases_by_tuple(f, name);
    if record {
        probe::check(27, &expected, || tuple_adapter::by_tuple(f, name));
        let (s, axes) = tuple_adapter::loans(f, name);
        println!("{}", json!([s, axes, json!(expected).to_string()]));
    } else {
        assert_eq!(tuple_adapter::by_tuple(f, name), expected);
    }
}
fn tuple_vectors() {
    let mut f = tuple_fixture();
    for name in ["missing", "space.md", "gap", "pad"] {
        check_tuples(&f, name, true);
    }
    f.tokens[0].by_tuple.at = vec![0, 1, 255];
    f.tokens[0].by_tuple.reads = vec![
        (
            vec![0, 2, 1, 1],
            vec!["z".into(), "z".into(), "space.md".into()],
        ),
        (vec![2, 1], vec![]),
    ];
    f.tokens[1].by_tuple.at = vec![0, 0, 0, 0];
    f.tokens[1].by_tuple.reads = vec![(vec![2, 0], vec!["b".into()])];
    f.tokens[2].by_tuple.at = vec![0, 0, 0, 0];
    f.tokens[2].by_tuple.reads = vec![(vec![1], vec!["a".into()])];
    for name in ["space.md", "gap", "pad"] {
        check_tuples(&f, name, true);
    }
    f.tokens[1].name = f.tokens[0].name.clone();
    f.design.axes.clear();
    check_tuples(&f, "space.md", true);
    f.tuples = 1;
    f.tokens[0].by_tuple.at = vec![1];
    f.tokens[0].by_tuple.reads = vec![(vec![], vec!["x".into()])];
    f.tokens[2].by_tuple.at.clear();
    f.tokens[2].by_tuple.reads.clear();
    check_tuples(&f, "space.md", true);
    f.tokens[0].by_tuple.at.clear();
    check_tuples(&f, "space.md", true);
    f.tokens.clear();
    check_tuples(&f, "absent", true);
    f.tuples = 0;
    check_tuples(&f, "absent", true);
}
fn generate_tuples(limit: usize) {
    let mut f = tuple_fixture();
    let mut seed = 531u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    for i in 0..limit {
        f.tuples = next() % 5;
        for token in &mut f.tokens {
            let by = &mut token.by_tuple;
            by.at = (0..next() % 5).map(|_| (next() % 4) as u8).collect();
            by.reads.clear();
            for _ in 0..next() % 4 {
                let edges = (0..next() % 5).map(|_| (next() % 3) as u32).collect();
                let bases = (0..next() % 4)
                    .map(|_| ["space.md", "space.sm", "é", "\n", ""][next() % 5].to_string())
                    .collect();
                by.reads.push((edges, bases));
            }
        }
        check_tuples(&f, ["space.md", "gap", "pad", "absent"][i % 4], false);
    }
    println!("{}", json!({"accepted":limit,"seed":531}));
}
