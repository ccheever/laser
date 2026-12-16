use exact_engine_slice::Outcome;
fn bytes(data: &[u8]) -> String {
    let mut literal = String::from("b\"");
    for b in data {
        literal.push_str(&format!("\\x{b:02x}"));
    }
    literal + "\""
}
mod parse {
    include!(concat!(env!("EXACT_ORACLE"), "/parse.rs"));
}
fn main() {
    parse::cases();
    parse::extensions();
    let tests = include_str!(concat!(env!("RUST_TREE"), "/engine/slice/tests/outcome.rs"));
    let mut cases = Vec::new();
    for input in tests.split("outcome(").skip(2) {
        let (holds, rest) = input.split_once(", ").unwrap();
        let (fails, seen) = rest.split_once(", &[").unwrap();
        let seen = seen
            .split(']')
            .next()
            .unwrap()
            .split(", ")
            .filter(|s| !s.is_empty())
            .map(|s| s.trim_matches('"'))
            .collect::<Vec<_>>();
        cases.push((holds == "true", fails.trim_matches('"'), seen));
    }
    assert_eq!(cases.len(), 6);
    cases.push((false, "a", vec!["a\n\"\\\t"]));
    let mut seed = 715u32;
    for _ in 0..20 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((seed & 1 != 0, "é", vec!["é"; (seed >> 30) as usize]));
    }
    cases.push((true, "f", vec!["\u{80}\u{a0}\u{301}\u{10ffff}é"]));
    for (i, (holds, fails, seen)) in cases.into_iter().enumerate() {
        let o = Outcome {
            name: "step".into(),
            awaits: "a.rs:1".into(),
            holds,
            fails: fails.into(),
            failed: seen
                .iter()
                .map(|s| (s.to_string(), "seen".into()))
                .collect(),
        };
        let mut pairs = vec![];
        for (k, v) in &o.failed {
            for s in [k, v] {
                pairs.extend((u32::try_from(s.len()).expect("K length exceeds u32")).to_le_bytes());
                pairs.extend(s.as_bytes());
            }
        }
        let wrong = o.wrong();
        let code = match wrong.as_deref() {
            None => 0,
            Some(s) if s.starts_with("passes:") => 1,
            Some(s) if s.starts_with("fails:") => 2,
            Some(_) => 3,
        };
        let failures = exact_engine_slice::Report(vec![o]).failures();
        println!(
            "pub fn test_slice_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn slice_check(holds: {holds}, fails: {}, pairs: {}, status: {code}, wrong: {}, report: {})",
            bytes(fails.as_bytes()),
            bytes(&pairs),
            bytes(wrong.unwrap_or_default().as_bytes()),
            bytes(failures.join("").as_bytes())
        );
    }

    let indices = [9, 10, 99, 100];
    let report = exact_engine_slice::Report(
        (1..=100)
            .map(|i| Outcome {
                name: "step".into(),
                awaits: "a.rs:1".into(),
                fails: "x".into(),
                holds: !indices.contains(&i),
                failed: vec![],
            })
            .collect(),
    );
    let failures = report.failures();
    assert_eq!(failures.len(), indices.len());
    for (index, expected) in indices.into_iter().zip(failures) {
        println!(
            "pub fn test_slice_index_{index}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 128]=fixed_new()\n\tlet want={}\n\tlet n=slice_message(holds: false, name: b\"step\", awaits: b\"a.rs:1\", fails: b\"x\", pairs: b\"\", index: {index}, edit dst: dst.as_mut_slice())\n\treturn n==as_i64(want.len) and base_compare(a: dst.as_slice().take(want.len), b: want)==0",
            bytes(expected.as_bytes())
        );
    }
}
