use contract::functions;
use std::sync::OnceLock;
use vocab_k::ffi;

fn get(id: u32) -> String {
    super::copied(|dst| ffi::cli_vocab_section(id, dst))
}
fn section(key: &str) -> &'static str {
    assert_eq!(key, "rules");
    static RULES: OnceLock<String> = OnceLock::new();
    RULES.get_or_init(|| get(0))
}
fn overrides() -> std::collections::BTreeMap<String, String> {
    let fields = get(1);
    fields
        .split_terminator('\0')
        .collect::<Vec<_>>()
        .chunks_exact(2)
        .map(|v| (v[0].into(), v[1].into()))
        .collect()
}
fn lines(id: u32) -> Vec<String> {
    get(id)
        .trim_end_matches('\n')
        .lines()
        .map(|line| line.strip_prefix("  ").unwrap().to_owned())
        .collect()
}
fn function_lines() -> (Vec<String>, String) {
    let mut standard = lines(2);
    let intrinsic = standard.pop().unwrap();
    (standard, intrinsic)
}
struct TagLine {
    tags: Vec<&'static str>,
    attrs: Vec<&'static str>,
    events: Vec<&'static str>,
}
fn tag_lines() -> Vec<TagLine> {
    static TAGS: OnceLock<String> = OnceLock::new();
    TAGS.get_or_init(|| get(3))
        .split_terminator('\0')
        .collect::<Vec<_>>()
        .chunks_exact(3)
        .map(|row| TagLine {
            tags: row[0].split_whitespace().collect(),
            attrs: row[1].split_whitespace().collect(),
            events: row[2].split_whitespace().collect(),
        })
        .collect()
}
fn steps() -> Vec<String> {
    lines(4)
}
fn operations() -> String {
    get(5)
}
fn part_calls() -> Vec<(String, String)> {
    get(6)
        .split_terminator('\0')
        .collect::<Vec<_>>()
        .chunks_exact(2)
        .map(|row| (row[0].into(), row[1].into()))
        .collect()
}
struct How {
    title: String,
    rule: String,
    kind: String,
    code: String,
}
fn hows() -> Vec<How> {
    get(7)
        .split_terminator('\0')
        .collect::<Vec<_>>()
        .chunks_exact(4)
        .map(|row| How {
            title: row[0].into(),
            rule: row[1].into(),
            kind: row[2].into(),
            code: row[3].into(),
        })
        .collect()
}
fn card() -> String {
    super::copied(ffi::cli_card)
}
const HELP: &str = include_str!("../../../reference/operations.txt");
