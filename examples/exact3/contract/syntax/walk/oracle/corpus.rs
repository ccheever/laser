#![allow(unused_variables, unused_mut, dead_code)]
use contract_syntax::parse_source_partial;
use walk_ffi as k;
include!(env!("WALK_LOANS"));
mod locations {
    use contract_syntax::{
        anatomy::{Anatomy, Mark, PartDecl},
        members::{Deferred, Members, MembersLine},
        params::{ComponentParam, ParamAttr, Params},
        tool::Tool,
        *,
    };
    use walk_ffi as k;
    include!(env!("WALK_LOCATIONS"));
    #[allow(private_bounds)]
    pub(super) fn check(v: &mut (impl VisitSpans + Wire)) -> usize {
        let mut d = Store::default();
        let root = v.pack(&mut d);
        let size = d.rows.len() / 4 + 1;
        let mut requests = vec![0; size];
        let n = k::cs_visit_spans(
            root,
            &d.rows,
            &d.cells,
            &d.ranges,
            &d.edges,
            &mut vec![0; size],
            &mut requests,
            &mut vec![0; d.ranges.len() + 1],
        )
        .unwrap();
        assert_ne!(n, NIL);
        let mut at = 0;
        v.visit_spans(&mut |span| {
            let x = k::cs_span_request(requests[at], &d.rows, &d.cells).unwrap();
            assert_eq!(Span::at(x.line, x.col, x.end_col, x.source_id), *span);
            at += 1;
        });
        assert_eq!(at, n as usize);
        at
    }
}
fn compare<'a, T: 'a>(
    p: &Shared,
    root: u32,
    mode: u32,
    refs: &std::collections::BTreeMap<u32, &T>,
    expected: impl Iterator<Item = &'a T>,
) -> usize {
    let d = &p.d;
    let size = d.rows.len() / 4 + 1;
    let mut dst = vec![0; size];
    let n = k::cs_walk_collect(
        mode,
        root,
        false,
        &d.rows,
        &d.cells,
        &d.ranges,
        &d.edges,
        &mut vec![0; size],
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, NIL);
    let mut seen = 0;
    for item in expected {
        assert!(std::ptr::eq(refs[&dst[seen]], item));
        seen += 1
    }
    assert_eq!(seen, n as usize);
    seen
}
fn expression(e: &Expr) -> usize {
    let mut p = Shared {
        deep: true,
        ..Default::default()
    };
    let root = p.rootexpr(e);
    compare(&p, root, 6, &p.exprs, e.walk())
}
fn word(data: &mut &[u8]) -> u32 {
    let (a, b) = data.split_at(4);
    *data = b;
    u32::from_le_bytes(a.try_into().unwrap())
}
fn suite() {
    let bytes = std::fs::read("capture/inputs.bin").unwrap();
    let mut data = &bytes[..];
    let (mut inputs, mut parsed, mut nodes, mut exprs, mut spans) = (0, 0, 0, 0, 0);
    while !data.is_empty() {
        let len = word(&mut data);
        let (_line, _col, id) = (word(&mut data), word(&mut data), word(&mut data));
        let (src, rest) = data.split_at(len as usize);
        data = rest;
        inputs += 1;
        let mut f = match parse_source_partial(std::str::from_utf8(src).unwrap(), id) {
            Ok(f) => f,
            Err(mut p) => {
                for e in &mut p.errors {
                    spans += locations::check(e)
                }
                let Some(f) = p.file else { continue };
                *f
            }
        };
        parsed += 1;
        for c in f.components.iter_mut().chain(&mut f.members) {
            spans += locations::check(c);
            let mut p = Shared {
                deep: true,
                ..Default::default()
            };
            let root = p.nodes(&c.view);
            nodes += compare(&p, root, 5, &p.nodes, Node::walk(&c.view));
            for e in c.derives.iter().chain(&c.states) {
                exprs += expression(&e.expr)
            }
            for n in Node::walk(&c.view) {
                for e in n.exprs() {
                    exprs += expression(e)
                }
            }
        }
        for item in &mut f.fns {
            spans += locations::check(item);
            exprs += expression(&item.body)
        }
        for t in &mut f.tests {
            spans += locations::check(t)
        }
        for step in &mut f.launch {
            spans += locations::check(step)
        }
        if let Some(v) = f.names.vnext() {
            spans += locations::check(&mut v.clone())
        }
    }
    println!("inputs {inputs} trees {parsed} nodes {nodes} exprs {exprs} spans {spans}");
}
pub(crate) fn main() {
    std::thread::Builder::new()
        .stack_size(128 << 20)
        .spawn(suite)
        .unwrap()
        .join()
        .unwrap()
}
