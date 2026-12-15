use super::views::Views;
use contract::functions;
use vocab_k::ffi;
const SOURCE: &str = include_str!("card.md");

fn get(id: u32) -> String {
    super::copied(|dst| ffi::cli_vocab_section(id, dst))
}
fn fields(id: u32) -> String {
    super::copied(|dst| ffi::cli_vocab_fields(id, dst))
}
fn section(key: &str) -> &'static str {
    assert_eq!(key, "rules");
    Views::new(0, SOURCE).field()
}
#[derive(Default)]
struct Overrides(Vec<(String, String)>);
impl Overrides {
    fn keys(&self) -> impl Iterator<Item = &String> {
        self.0.iter().map(|pair| &pair.0)
    }
}
fn overrides() -> Overrides {
    Overrides(
        fields(0)
            .split_terminator('\0')
            .collect::<Vec<_>>()
            .chunks_exact(2)
            .map(|v| (v[0].into(), v[1].into()))
            .collect(),
    )
}
fn function_lines() -> (Vec<String>, String) {
    (
        fields(1).split_terminator('\0').map(String::from).collect(),
        fields(2),
    )
}
struct TagLine {
    tags: Vec<&'static str>,
    attrs: Vec<&'static str>,
    events: Vec<&'static str>,
}
fn tag_lines() -> Vec<TagLine> {
    let mut data = Views::new(1, SOURCE);
    let mut rows = Vec::new();
    while data.more() {
        rows.push(TagLine {
            tags: data.list(),
            attrs: data.list(),
            events: data.list(),
        });
    }
    rows
}
fn steps() -> Vec<String> {
    fields(3).split_terminator('\0').map(String::from).collect()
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
