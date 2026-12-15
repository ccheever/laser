//! Translate the preorder and raw leaf ranges returned by K into Rust values.
use crate::cst::{CstChild, CstNode, CstToken, SyntaxKind};
use crate::lex_raw::RawToken;
use crate::parser::blocks::CstEvent;

pub(crate) fn kind(n: u32) -> SyntaxKind {
    use SyntaxKind::*;
    [
        Root,
        Block,
        BraceBlock,
        IndentBlock,
        ParenGroup,
        BracketGroup,
        BraceGroup,
        Line,
        SlashdashItem,
        ComponentDecl,
        StyleDecl,
        ApiDecl,
        AssertDecl,
        AssertScenario,
        PreviewDecl,
        AppDecl,
        DataDecl,
        FragmentDecl,
        QueryDecl,
        ChromeBlock,
        ElementNode,
        ParenArgs,
        Attr,
        StyleRow,
        StateBlock,
        PartBlock,
        MediaBlock,
        OptionalType,
        GenericArgs,
        UnitLiteral,
        TernaryExpr,
        HoleExpr,
        Whitespace,
        Newline,
        Comment,
        Slashdash,
        Ident,
        Number,
        Str,
        Template,
        HexColor,
        AtIdent,
        Punct,
        Error,
    ][n as usize]
}

pub(crate) fn raw_to_cst_token(src: &str, rt: RawToken) -> CstToken {
    let t =
        syntax_ffi::cs_raw_to_cst_token(rt.kind as u32, rt.start, rt.end, rt.line, rt.col).unwrap();
    CstToken {
        kind: kind(t.kind),
        text: src[t.text as usize..t.end as usize].into(),
        start: t.start as usize,
        end: t.end as usize,
        line: t.line,
        col: t.col,
    }
}

pub(crate) fn build_rows(
    src: &str,
    raw: &[RawToken],
    events: Vec<CstEvent>,
) -> (Vec<u32>, Vec<u32>) {
    let capacity = raw.len() + events.len();
    let rows = raw
        .iter()
        .flat_map(|t| [t.kind as u32, t.start, t.end, t.line, t.col])
        .collect::<Vec<_>>();
    let ev = events
        .into_iter()
        .flat_map(|e| [e.start_raw, e.end_raw, e.kind as u32, e.seq])
        .collect::<Vec<_>>();
    let mut stack = vec![0; raw.len()];
    let mut order = vec![0; 6 * capacity];
    let mut nodes = vec![0; 9 * (capacity + 1)];
    let result = syntax_ffi::cs_build_cst(
        src.as_bytes(),
        &rows,
        &ev,
        &mut stack,
        &mut order,
        &mut nodes,
    )
    .unwrap();
    assert_eq!(result.status, 0);
    nodes.truncate(9 * result.value as usize);
    (rows, nodes)
}

pub(crate) fn build_cst(src: &str, raw: &[RawToken], events: Vec<CstEvent>) -> CstNode {
    let (_, nodes) = build_rows(src, raw, events);
    let count = nodes.len() / 9;
    let mut buffer = vec![0; 4 + 11 * count];
    let mut built = vec![None; count];
    for id in (0..count).rev() {
        let row = &nodes[id * 9..][..9];
        let n = syntax_ffi::cs_cst_address(&nodes, id as u32, &mut buffer).unwrap();
        let address = std::str::from_utf8(&buffer[..n as usize]).unwrap().into();
        let mut children = vec![];
        let mut next = id + 1;
        let mut start = row[1] as usize;
        while next < row[7] as usize {
            let child = &nodes[9 * next..][..9];
            children.extend(
                raw[start..child[1] as usize]
                    .iter()
                    .map(|&rt| CstChild::Token(raw_to_cst_token(src, rt))),
            );
            children.push(CstChild::Node(built[next].take().unwrap()));
            start = child[2] as usize;
            next = child[7] as usize;
        }
        children.extend(
            raw[start..row[2] as usize]
                .iter()
                .map(|&rt| CstChild::Token(raw_to_cst_token(src, rt))),
        );
        built[id] = Some(CstNode {
            kind: kind(row[0]),
            address,
            children,
            start: row[3] as usize,
            end: row[4] as usize,
        });
    }
    built[0].take().unwrap()
}
