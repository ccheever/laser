mod pack;
/// Lookahead calls in a scratch copy. The parser bodies stay unchanged.
pub fn observations(source: &str) -> (Vec<u32>,Vec<u8>,Vec<u8>) {
    let mut p=Parser::new(Lexer::tokenize(source,1).unwrap());
    let mut answers=vec![];
    for i in 0..p.tokens.len() {
        p.pos=i;
        answers.push(p.arrow_ahead() as u8 | (p.is_enum_match_ahead() as u8)<<1 |
            (p.is_slate_enum_eq_ahead() as u8)<<2 | (p.at_slashdash() as u8)<<3 |
            (p.eat_block_colon() as u8)<<4);
    }
    let (a,b)=pack::pack(&p.tokens);
    (a,b,answers)
}
/// Already-tokenized benchmark input.
pub fn arrow_loop(source:&str,n:u32) -> (u32,usize,u128) {
    let p=Parser::new(Lexer::tokenize(source,1).unwrap());
    let mut count=0;
    let now=std::time::Instant::now();
    for _ in 0..n {count+=std::hint::black_box(&p).arrow_ahead() as u32;}
    (count,p.tokens.len()*std::mem::size_of::<Token>(),now.elapsed().as_nanos())
}
mod emit;
/// Preorder AST with occurrence IDs and ordered ranges, or exact diagnostic.
pub fn observe(src:&str,mode:u32)->Vec<u8>{if mode>=100{emit::surface(src,mode-100)}else{emit::observe(src,mode)}}
