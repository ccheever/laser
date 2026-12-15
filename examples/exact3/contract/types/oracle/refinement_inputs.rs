// Use only test inputs. Check both successful type publications and
// the ordered errors, including their spans, through the public API.
pub fn cases(
    path: &std::path::Path,
    mut check: impl FnMut(&contract_syntax::File) -> String,
) -> String {
    let input = std::fs::read_to_string(path).unwrap();
    let (_, part) = input
        .split_once("fn llp1223_sound_interval_refinements()")
        .unwrap();
    let (body, _) = part.split_once("\n#[test]").unwrap();
    let mut results = String::new();
    for definition in body.split(" = r#\"").skip(1) {
        let (source, _) = definition.split_once("\"#;").unwrap();
        let file = contract_syntax::parse(source).unwrap();
        assert!(!file.names.vnext().unwrap().refinements.is_empty());
        let row = check(&file);
        assert!(!row.contains('\n'));
        results.push_str(&row);
        results.push('\n');
    }
    let declarations = body
        .lines()
        .filter(|line| line.trim_start().starts_with("let ") && line.contains("r#\""))
        .count();
    assert!(declarations > 0);
    assert_eq!(results.lines().count(), declarations);
    results
}
