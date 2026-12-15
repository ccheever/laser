use std::sync::OnceLock;
use vocab_k::ffi;
#[allow(dead_code)]
pub struct Concept {
    pub name: &'static str,
    pub title: &'static str,
    pub names: Vec<&'static str>,
    pub answer: &'static str,
}
pub fn concepts() -> Vec<Concept> {
    static DATA: OnceLock<String> = OnceLock::new();
    DATA.get_or_init(|| super::copied(ffi::cli_concepts))
        .split_terminator('\0')
        .collect::<Vec<_>>()
        .chunks_exact(4)
        .map(|v| Concept {
            name: v[0],
            title: v[1],
            names: v[2].split_terminator(", ").collect(),
            answer: v[3],
        })
        .collect()
}
impl Concept {
    pub fn contract(&self) -> Vec<String> {
        super::copied(|dst| ffi::cli_vocab_blocks(self.answer.as_bytes(), dst))
            .split_terminator('\0')
            .map(String::from)
            .collect()
    }
}
