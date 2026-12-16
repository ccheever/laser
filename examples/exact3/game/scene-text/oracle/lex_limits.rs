// Expand one run at a time. Never keep both millions of Rust Faults
// and the corresponding adapter result resident at once.
pub(crate) mod adapted {
    use crate::{k as st_k, lex::{Tok, Token}, Fault, Pos, Seed, Seeds};
    include!("adapter/lex.rs");

    pub fn checked(text: &str, faults: &mut Vec<(Pos, Fault)>, seeds: Seeds) -> Vec<Token> {
        assert_eq!(initial(536870895), WINDOW - 7);
        assert_eq!(initial(536870896), WINDOW);
        assert_eq!(initial(usize::MAX), WINDOW);
        assert_eq!(larger(WINDOW / 2 + 1), Some(WINDOW));
        assert_eq!(larger(WINDOW), None);
        scan(text, faults, seeds, WINDOW).unwrap()
    }

    pub fn compare_pages(text: &str, seeds: Seeds, goal: usize) {
        let (mut a, mut b) = (vec![], vec![]);
        let expected = crate::lex::lex(text, &mut a, seeds);
        let actual = scan(text, &mut b, seeds, goal).unwrap();
        assert_eq!(a, b, "{text:?} {goal}");
        assert_eq!(expected.len(), actual.len(), "{text:?} {goal}");
        for (x,y) in expected.into_iter().zip(actual) {
            assert_eq!((x.tok,x.at,x.span),(y.tok,y.at,y.span),"{text:?} {goal}");
        }
    }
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
            "single" => adapted::checked,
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
