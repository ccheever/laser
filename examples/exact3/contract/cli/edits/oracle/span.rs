use contract::edits::span_byte_range;
use contract_syntax::Span;

const TEST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/migrate.rs"));

fn main() {
    let before = TEST.split_once("let before = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    for source in ["", "a\nb\n", "é😺x\r\nβ", before] {
        let mut seed = 76431u32;
        let mut cases = vec![(0,0,0),(1,0,2),(1,1,1),(1,2,1),(1,2,6),(1,3,7),
            (1,4,5),(1,7,8),(1,8,9),(1,9,9),(2,1,2),(2,2,3),(3,1,1),
            (4,18,23),(1,u32::MAX,u32::MAX),(u32::MAX,1,3)];
        for _ in 0..12 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            cases.push((seed%8, (seed>>8)%30, (seed>>16)%30));
        }
        let bytes=source.as_bytes().iter().map(|v|format!("{v:02x}")).collect::<String>();
        for (line,col,end) in cases {
            let span=Span::at(line,col,end,0);
            let answer=span_byte_range(source,span);
            let (a,b)=answer.unwrap_or_default();
            println!("{bytes}\t{line}\t{col}\t{end}\t{}\t{a}\t{b}",u8::from(answer.is_some()));
        }
    }
}
