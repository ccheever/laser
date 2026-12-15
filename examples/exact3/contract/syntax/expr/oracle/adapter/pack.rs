use super::*;
pub(super) fn pack(tokens: &[Token]) -> (Vec<u32>, Vec<u8>) {
    assert!(tokens.len()<=u32::MAX as usize/11,"syntax token limit");
    let mut words = Vec::with_capacity(tokens.len() * 11);
    let mut text = vec![];
    for t in tokens {
        let start = text.len();
        let mut bits = 0;
        let mut unit = u32::MAX;
        let tag = match &t.kind {
            TokenKind::Ident(s) => { text.extend(s.as_bytes()); 0 }
            TokenKind::Number(n) => { bits=n.to_bits(); 1 }
            TokenKind::Unit(n,u) => {
                bits=n.to_bits();
                unit=crate::grammar_table::KNOWN_UNITS.iter().position(|v| v==u).unwrap().try_into().unwrap();
                2
            }
            TokenKind::Str(s) => {text.extend(s.as_bytes());3}
            TokenKind::Template(s) => {text.extend(s.as_bytes());4}
            TokenKind::Punct(s) => {text.extend(s.as_bytes());5}
            TokenKind::Newline => 6,
            TokenKind::Indent => 7,
            TokenKind::Dedent => 8,
            TokenKind::Eof => 9,
        };
        let s=t.span;
        words.extend([tag,s.line,s.col,s.end_col,s.source_id,t.raw_idx.unwrap_or(u32::MAX),
            start.try_into().unwrap(),text.len().try_into().unwrap(),(bits & u64::from(u32::MAX)).try_into().unwrap(),(bits>>32).try_into().unwrap(),unit]);
    }
    (words,text)
}
