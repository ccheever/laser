/// Observe private clause lookahead without modifying its body.
pub fn capture_clauses(src: &str, data: &mut Vec<u8>) {
    let mut p = Parser::for_file(Lexer::tokenize_recovering(src, Span::point(1,1)).0, src);
    for start in 0..p.tokens.len() {
        for initial in [false, true] {
            for word in ["queue", "parallel", "refreshes", "then"] {
                p.pos = start;
                let mut continued = initial;
                let found = p.clause_ahead(word, &mut continued);
                let mut window = [9u8; 3];
                for (k, t) in window.iter_mut().zip(&p.tokens[start..]) {
                    *k = match &t.kind {
                        TokenKind::Ident(w) if w == word => 0,
                        TokenKind::Ident(_) => 1,
                        TokenKind::Newline => 6,
                        TokenKind::Indent => 7,
                        TokenKind::Dedent => 8,
                        TokenKind::Eof => 9,
                        _ => 5,
                    };
                }
                data.extend(window);
                data.push(initial as u8);
                data.push(u8::try_from(p.pos - start).unwrap() + 4 * continued as u8 + 8 * found as u8);
            }
        }
    }
}

/// Compare a single warm Rust cursor to the K entry over an identical window.
pub fn rust_bench(count: u32) -> u32 {
    let src="a\n  queue\n";
    let mut p=Parser::for_file(Lexer::tokenize(src,1).unwrap(),src);
    let mut total=0;
    for _ in 0..count {
        let q=std::hint::black_box(&mut p);
        q.pos=1;
        let mut cont=false;
        let found=q.clause_ahead("queue",&mut cont);
        total+=u32::try_from(q.pos-1).unwrap()+4*cont as u32+8*found as u32;
    }
    total
}
