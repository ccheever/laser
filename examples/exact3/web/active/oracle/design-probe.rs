// Append this to the prefix of tests/mechanism_matrix.rs before the
// first #[test], as tests/active_design_probe.rs in the scratch tree.
#[test]
fn web_active_repeat_design() {
    let rows = mechanisms();
    let temp = tempfile::tempdir().unwrap();
    let app = temp.path().join("app");
    let out = temp.path().join("site");
    let mut failures = std::collections::BTreeMap::<String, usize>::new();
    let mut n = 0;
    assert_eq!(rows[18].name, "dynamic-property");
    assert_eq!(rows[20].name, "head");
    assert_eq!(rows[52].name, "design-mode");
    for round in 0..64 {
        for first in [18, 20] {
            for second in [50, 51, 52] {
                if out.exists() {
                    fs::remove_dir_all(&out).unwrap();
                }
                let name = format!("{}+{}", rows[first].name, rows[second].name);
                let result = publish(&rows, &[first, second], &app, &out);
                if !qualifies(&name, result.exit_code, &result.findings) {
                    let messages = result.findings.iter().map(|x| &x.message).collect::<Vec<_>>();
                    let key = format!("{} {:?}", name, messages);
                    if !failures.contains_key(&key) {
                        println!("first {round} {name} {:?}", result.findings);
                    }
                    *failures.entry(key).or_default() += 1;
                }
                n += 1;
            }
        }
    }
    println!("comparisons {n} {failures:?}");
    assert!(failures.is_empty());
}
