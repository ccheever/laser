// Compare the same two unknown-handler diagnostics. The section starts
// at a borrowed batch and ends at an owned vector on both sides. The
// shipping integrated Rust call returns its owned errors directly.
fn snapshot_cost() {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/typescript.rs"
    ));
    let literal = tests
        .split_once("fn unknown_handlers_continue_through_siblings_children_and_timer_targets() {")
        .unwrap()
        .1
        .split_once("let source=")
        .unwrap()
        .1
        .split_once(";\n")
        .unwrap()
        .0;
    let text = serde_json::from_str::<String>(literal)
        .unwrap()
        .replace("press=saev", "press=save")
        .replace("press=svae", "press=save");
    let path = std::path::Path::new("app.contract");
    let expected = compile_path_output(path, &text, false).err().unwrap();
    assert_eq!(
        expected
            .iter()
            .filter(|e| e.id == "analyze-unknown-action")
            .count(),
        2
    );
    let stock = || {
        let answer = compile_path_output(path, black_box(&text), false)
            .err()
            .unwrap();
        assert_eq!(answer, expected);
    };
    let full = || {
        let answer = snapshot::compile_source_all(path, black_box(&text))
            .err()
            .unwrap();
        assert_eq!(answer, expected);
    };
    let copied = || assert_eq!(black_box(expected.as_slice()).to_vec(), expected);
    let published = || assert_eq!(snapshot::publish(black_box(&expected)), expected);
    stock();
    full();
    copied();
    published();
    println!(
        "pair,rust_ns,k_integrated_ns,rust_repeat_ns,k_section_ns,rust_section_ns,input_bytes,error_count"
    );
    for i in 0..15 {
        let (r, k, rs, ks) = if i % 2 == 0 {
            (
                elapsed(stock),
                elapsed(full),
                elapsed(copied),
                elapsed(published),
            )
        } else {
            let k = elapsed(full);
            let r = elapsed(stock);
            let ks = elapsed(published);
            (r, k, elapsed(copied), ks)
        };
        println!(
            "{i},{r},{k},{},{ks},{rs},{},{}",
            elapsed(stock),
            text.len(),
            expected.len()
        );
    }
}
