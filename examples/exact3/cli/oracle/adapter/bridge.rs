use crate::spec::OpSpec;
#[path = "pack.rs"]
mod pack;
mod library {
    include!("manual.rs");
}
use library::ffi as k;

static TABLE: &[u8] = include_bytes!("grammar.bin");

// Rust promises a static reference. Intern the bytes returned by K in
// read-only storage without leaking a new string on every call.
pub fn word(family: u32, tag: u32) -> &'static str {
    let mut bytes = [0; 12];
    let n = k::xcli_word(family, tag, &mut bytes).unwrap() as usize;
    let word = std::str::from_utf8(&bytes[..n]).unwrap();
    include_str!("intern.txt")
        .lines()
        .find(|s| *s == word)
        .unwrap()
}

fn render(mut f: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut dst = vec![0; f(&mut []).try_into().unwrap()];
    assert_eq!(f(&mut dst), dst.len() as u64);
    String::from_utf8(dst).unwrap()
}

fn project(op: &OpSpec) -> (pack::Loan, u32) {
    let (mut data, _) = pack::Loan::table(&[]);
    let row = data.row(op, 0);
    (data, row)
}

pub fn usage(op: &OpSpec) -> String {
    let (data, row) = project(op);
    render(|dst| k::xcli_usage(&data.0, row, dst).unwrap())
}
pub fn writes(op: &OpSpec) -> bool {
    let (data, row) = project(op);
    k::xcli_writes(&data.0, row).unwrap()
}
pub fn verb(op: &OpSpec) -> String {
    let (data, row) = project(op);
    render(|dst| k::xcli_verb(&data.0, row, dst).unwrap())
}
pub fn top() -> String {
    render(|dst| k::xcli_top(TABLE, dst).unwrap())
}
pub fn parser_refusals() -> Vec<&'static str> {
    let n = k::xcli_parser_refusals(TABLE, &mut []).unwrap();
    let mut offsets = vec![0; n as usize];
    assert_eq!(k::xcli_parser_refusals(TABLE, &mut offsets).unwrap(), n);
    offsets
        .into_iter()
        .map(|p| {
            let s = &TABLE[p as usize..];
            let n = u32::from_le_bytes(s[..4].try_into().unwrap()) as usize;
            std::str::from_utf8(&s[4..4 + n]).unwrap()
        })
        .collect()
}
pub fn total_bytes() -> usize {
    k::xcli_total_bytes(TABLE).unwrap().try_into().unwrap()
}
pub fn page() -> String {
    let mut tape = vec![0; TABLE.len()];
    let mut pretty = vec![0; TABLE.len()];
    render(|dst| loop {
        match k::xcli_page(TABLE, &mut tape, &mut pretty, dst).unwrap() {
            -1 => pretty.resize(pretty.len() * 2, 0),
            n => break n.try_into().unwrap(),
        }
    })
}
