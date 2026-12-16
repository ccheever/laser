// Expand one run at a time. Never keep both millions of Rust Faults
// and the corresponding adapter result resident at once.
pub(crate) mod adapted {
    use crate::{k as st_k, lex::{Tok, Token}, Fault, Pos, Seed, Seeds};
    include!("adapter/lex.rs");
}

pub fn run(engine: &str, select: usize) {
    use crate::{lex, Seeds};
    for (i, row) in include_str!("lex_limits.tsv").lines().skip(1).enumerate() {
        if select != 0 && i + 1 != select { continue; }
        let [byte, count, nt, nf]: [usize; 4] = row.split('\t')
            .map(|s| s.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        let text = String::from_utf8(vec![byte.try_into().unwrap(); count]).unwrap();
        let mut one = vec![];
        lex::lex(&text[..count.min(257)], &mut one, Seeds::default());
        let mut faults = Vec::new();
        let lexer = match engine {
            "rust" => lex::lex,
            "adapter" => adapted::lex,
            _ => unreachable!(),
        };
        let tokens = lexer(&text, &mut faults, Seeds::default());
        assert_eq!((tokens.len(),faults.len()), (nt,nf), "{engine} {row}");
        assert!(matches!(tokens.as_slice(), [lex::Token {tok: lex::Tok::End,..}]));
        assert_eq!(tokens[0].span, (count,count));
        assert_eq!((tokens[0].at.line,tokens[0].at.col), (1,count as u32 + 1));
        for (j,(pos,f)) in faults.iter().enumerate() {
            assert_eq!((pos.line,pos.col), (1,j as u32 + 1));
            assert_eq!(*f,one[0].1,"{engine} {row} error {j}");
        }
        println!("{row}");
    }
}
