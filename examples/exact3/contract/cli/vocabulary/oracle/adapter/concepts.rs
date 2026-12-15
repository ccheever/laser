use super::views::Views;
use vocab_k::ffi;
#[allow(dead_code)]
pub struct Concept {
    pub name: &'static str,
    pub title: &'static str,
    pub names: Vec<&'static str>,
    pub answer: &'static str,
}
pub fn concepts() -> Vec<Concept> {
    let mut data = Views::new(2, include_str!("concepts.md"));
    let mut rows = Vec::new();
    while data.more() {
        rows.push(Concept {
            name: data.field(),
            title: data.field(),
            names: data.list(),
            answer: data.field(),
        });
    }
    rows
}
impl Concept {
    pub fn contract(&self) -> Vec<String> {
        super::copied(|dst| ffi::cli_vocab_blocks(self.answer.as_bytes(), dst))
            .split_terminator('\0')
            .map(String::from)
            .collect()
    }
}
