/// Exercise private predicates even when their caller is also ported.
pub fn view_probes(src: &str, pos: usize) -> (bool, bool, [u32; 4]) {
    let mut p = Parser::for_file(Lexer::tokenize(src, 2).unwrap(), src);
    let probes = (p.at_part(), p.at_state());
    p.pos = pos % (p.tokens.len() + 1);
    let span = Span::point(1, 1);
    p.record_extent(span);
    let t = p.names.extents[&span];
    (probes.0, probes.1, [t.line, t.col, t.end_col, t.source_id])
}
