//! Translate source and child grammar loans for the K session.
use super::*;
use crate::migrate::Edit;

pub(crate) fn shorten_optional_types(src: String) -> String {
    if !syntax_ffi::cs_p_optional_pass(src.as_bytes()).unwrap() {
        return src;
    }
    let (tokens, errors) = Lexer::tokenize_recovering(&src, Span::point(1, 1));
    let mut state = [0; 9];
    let request = syntax_ffi::cs_p_session_open(
        3, 0, tokens.len().try_into().unwrap(), 0, errors.len().try_into().unwrap(), &mut state,
    ).unwrap();
    let mut p = Parser::from_loan(tokens, &src, request);
    let parsed = match request {
        3 => p.file_all_raw(),
        _ => unreachable!(),
    };
    let changes = p.canonical_option_edits.unwrap();
    let reply = syntax_ffi::cs_p_session_finish(
        request, p.pos.try_into().unwrap(), u32::MAX, 0, changes.len().try_into().unwrap(),
        parsed.is_err(), &mut state,
    ).unwrap();
    match reply {
        9 => src,
        7 => {
            let mut rows = Vec::new();
            let mut text = Vec::new();
            for e in changes.into_iter().take(state[7] as usize) {
                rows.extend([e.start.line, e.start.col, e.end.line, e.end.end_col, e.text.len().try_into().unwrap()]);
                text.extend_from_slice(e.text.as_bytes());
            }
            let mut output = vec![0; src.len() + text.len()];
            let size = syntax_ffi::cs_p_apply_optional(src.as_bytes(), &rows, &text, &mut output).unwrap();
            String::from_utf8(output[..size as usize].to_vec()).unwrap()
        }
        _ => unreachable!(),
    }
}

impl<'src> Parser<'src> {
    pub(super) fn new(tokens: Vec<Token>) -> Self {
        Self::from_loan(tokens, "", 0)
    }

    pub(super) fn for_file(tokens: Vec<Token>, source: &'src str) -> Self {
        Self::from_loan(tokens, source, 0)
    }

    fn from_loan(tokens: Vec<Token>, source: &'src str, request: u32) -> Self {
        let p = syntax_ffi::cs_p_boot(
            tokens.len().try_into().unwrap(), source.len().try_into().unwrap(), request,
        ).unwrap();
        assert_eq!(p.tokens as usize, tokens.len());
        assert_eq!((p.cst, p.names), (u32::MAX, 0));
        Self {
            source: &source[..p.source as usize],
            lines: Vec::new(),
            line_count: p.lines,
            #[cfg(test)]
            spelling_work: SpellingWork::default(),
            #[cfg(test)]
            expression_work: 0,
            tokens,
            pos: p.pos as usize,
            names: ParserSpans::default(),
            margin_ranges: Vec::with_capacity(p.margin_ranges as usize),
            expression_ranges: OccurrenceLoan(Vec::with_capacity(p.expression_ranges as usize)),
            depth: p.depth,
            type_depth: p.type_depth as usize,
            stmt_depth: p.stmt_depth as usize,
            view_depth: p.view_depth as usize,
            last: p.last as usize,
            free: Vec::with_capacity(p.free as usize),
            methods: Vec::with_capacity(p.methods as usize),
            in_block: p.in_block,
            retired: Vec::with_capacity(p.retired as usize),
            edits: Vec::with_capacity(p.edits as usize),
            canonical_option_edits: (p.canonical_option_edits != u32::MAX)
                .then(|| Vec::with_capacity(p.canonical_option_edits as usize)),
            recover: p.recover,
            recovered: Vec::with_capacity(p.recovered as usize),
            hidden: Vec::with_capacity(p.hidden as usize),
            first_refused: p.first_refused,
            opt_seq: p.opt_seq,
            loan: Default::default(),
            cst: None,
            stop_before_strict_eq: p.stop_before_strict_eq,
        }
    }
