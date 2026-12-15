// version_reference is the unmodified tail of bindings::version_inputs.
fn compare_versions(inputs: &[&str], nav: bool) -> (Vec<u8>, Vec<u32>, Vec<u32>) {
    let mut text = Vec::new();
    let mut ends = Vec::new();
    for s in inputs {
        text.extend_from_slice(s.as_bytes());
        ends.push(text.len() as u32);
    }
    let expected = version_reference(inputs.iter().map(|s| s.to_string()).collect(), nav).unwrap();
    let ids = expected
        .values
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if expected.router == Some(i) {
                0
            } else {
                1 + inputs.iter().position(|v| *v == s).unwrap() as u32
            }
        })
        .collect::<Vec<_>>();
    let mut actual = vec![0; inputs.len() + usize::from(nav)];
    let n = crate::web_k::web_bindings_versions(&text, &ends, nav, &mut actual).unwrap();
    assert_eq!(n, ids.len() as i64);
    assert_eq!(&actual[..n as usize], ids.as_slice());
    (text, ends, ids)
}

fn probe_versions(out: &mut Vec<serde_json::Value>) {
    fn check(out: &mut Vec<serde_json::Value>, inputs: &[&str], nav: bool) {
        let (text, ends, ids) = compare_versions(inputs, nav);
        out.push(serde_json::json!([20, nav as u32, text, ends, ids]));
    }
    for nav in [false, true] {
        for items in [
            &[][..],
            &[""],
            &["nav"],
            &["a"],
            &["z"],
            &["b", "a"],
            &["a", "b"],
            &["nav", "nav", "na", "navx", "naw", "na"],
            &["ß", "β", "a", "A", "🐾", "", "a", ""],
            &[
                "s2",
                "s10",
                "s1",
                "bindingVersions[2]",
                "!!liveReader",
                "s2",
            ],
        ] {
            check(out, items, nav);
        }
        let mut items = ["d", "c", "b", "a", "nav", "s", "e"];
        for i in 0..items.len() {
            items.rotate_left(1);
            check(out, &items[..=i], nav);
        }
    }
}
