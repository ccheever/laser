use exact_grants::policy::AppGrantPolicy;
fn main() {
    let input =
        std::fs::read_to_string(std::path::Path::new(env!("GR_WORK")).join("typed.jsonl")).unwrap();
    assert!(!input.is_empty());
    for line in input.lines() {
        let (text, expected): (String, String) = serde_json::from_str(line).unwrap();
        let result = AppGrantPolicy::parse_json(&text);
        assert_eq!(format!("{result:?}"), expected, "{text:?}");
    }
    println!("{} typed policy results matched", input.lines().count());
}
