// Use the shipping private methods verbatim, with just the fields they borrow.
mod elements;
mod pack;
mod symbols;
use contract_syntax::{Component, Node};
use std::{hint::black_box, time::Instant};
mod sources {
    pub struct Sources;
    impl Sources {
        pub fn path(&self, _: contract_syntax::Span) -> &std::path::Path {
            std::path::Path::new("app.contract")
        }
    }
}
struct Graph {
    elements: Vec<elements::Element>,
    editor: bool,
}
struct Resolver<'a> {
    component: Option<&'a Component>,
    graph: Graph,
}
fn shipping(c: &Component) -> Vec<u8> {
    let mut r = Resolver {
        component: Some(c),
        graph: Graph {
            elements: vec![],
            editor: true,
        },
    };
    for node in Node::walk(&c.view) {
        if let Node::Element {
            tag, span, attrs, ..
        } = node
        {
            r.element(tag, *span, attrs)
        }
    }
    let mut dst = Vec::new();
    elements::write(&mut dst, &sources::Sources, &r.graph.elements);
    dst
}
fn packed(c: &Component) -> Vec<u8> {
    let mut p = pack::Pack::default();
    p.word(1);
    p.word(0);
    let mut n: u32 = 0;
    for node in Node::walk(&c.view) {
        if let Node::Element {
            tag, span, attrs, ..
        } = node
        {
            p.element(tag, *span, Some(&c.name), "app.contract", attrs);
            n += 1;
        }
    }
    p.rows[4..8].copy_from_slice(&n.to_le_bytes());
    p.finish()
}
fn projected(p: &[u8]) -> Vec<u8> {
    let mut out = vec![0; p.len().max(32)];
    loop {
        let n = symbols::ffi::cli_symbol_elements(p, &mut out).unwrap();
        if n == -1 {
            out.resize(out.len() * 2, 0);
            continue;
        }
        out.truncate(n.try_into().unwrap());
        return out;
    }
}
fn main() {
    let src = format!(
        "component App\n  view\n{}",
        "    input aria-label=\"Élan\" testId=\"entry\"\n".repeat(32)
    );
    let file = contract_syntax::parse(&src).unwrap();
    let c = &file.components[0];
    let p = packed(c);
    let expected = shipping(c);
    assert_eq!(projected(&p), expected);
    let mode = std::env::args().nth(1);
    for i in 0..15 {
        for j in 0..4 {
            let k = (i + j) % 4;
            if mode.as_ref().is_some_and(|x| x != &k.to_string()) {
                continue;
            }
            let now = Instant::now();
            for _ in 0..100 {
                let v = match k {
                    1 => projected(black_box(&p)),
                    2 => projected(&packed(black_box(c))),
                    _ => shipping(black_box(c)),
                };
                assert_eq!(black_box(&v), &expected);
            }
            println!(
                "{i},{k},{},{},{}",
                now.elapsed().as_nanos(),
                p.len(),
                expected.len()
            );
        }
    }
}
