// Run this same client against the stock crate and the scratch adapter.
use contract_syntax::{Span, VisitSpans, ast::*};
use std::collections::BTreeMap;

pub(crate) fn main() {
    if let Ok(end) = std::env::var("CS_WALK_FIXED") {
        let mut bad = contract_syntax::ScopedChildLists::Fixed {
            items: [(&[], contract_syntax::Binds::default()); 2],
            front: if end == "front" { 2 } else { 0 },
            back: 3,
        };
        if end == "front" {
            bad.next();
        } else {
            bad.next_back();
        }
        return;
    }
    #[cfg(reference)]
    spellings();
    let s = Span::point(2, 1);
    let mut arms = Node::MatchArms {
        tag: 0,
        subject: Expr::None(s),
        outcome: None,
        arms: vec![ViewMatchArm {
            pattern: MatchPattern::Variant {
                qualifier: None,
                variant: "V".into(),
                bindings: vec!["x".into(), "π".into()],
            },
            body: vec![Node::Children { span: s }],
            span: s,
        }],
        span: s,
    };
    println!("{}", Node::walk(std::slice::from_ref(&arms)).count());
    for (body, b) in arms.scoped_child_lists() {
        println!(
            "{} {:?} {} {}",
            body.len(),
            b.iter().collect::<Vec<_>>(),
            b.is_empty(),
            b.contains("π")
        );
        println!("{}", body[0].child_lists().rev().count());
    }
    for (body, b) in arms.scoped_child_lists_mut().rev() {
        println!("{} {:?}", body.len(), b.iter().collect::<Vec<_>>());
    }
    println!("{}", arms.exprs().count());
    let mut each = Node::Each {
        tag: 0,
        var: "v".into(),
        index: Some("i".into()),
        list: Expr::None(s),
        key: Expr::Ident("v".into(), s),
        body: vec![Node::Children { span: s }],
        span: s,
    };
    println!("{}", each.children().count());
    for (body, b) in each.scoped_child_lists_mut() {
        println!("{:?}", b.iter().collect::<Vec<_>>());
        body[0] = Node::Empty(s);
    }
    println!("{:?}", each.child_lists_mut().next_back().unwrap());
    let mut expr = Expr::Let {
        name: "π".into(),
        value: Box::new(Expr::None(s)),
        body: Box::new(Expr::Ident("π".into(), s)),
        span: s,
    };
    for (operand, b) in expr.scoped_operands_mut() {
        println!("{:?} {:?}", operand, b.iter().collect::<Vec<_>>());
        if b.contains("π") {
            *operand = Expr::Bool(true, s);
        }
    }
    println!("{:?}", expr.operands_mut().collect::<Vec<_>>());
    println!("{:?}", expr.operands().collect::<Vec<_>>());
    println!("{}", expr.scoped_operands().count());
    println!("{:?}", expr.walk().collect::<Vec<_>>());
    let mut step = Step::Perf {
        steps: vec![Step::Reload { span: s }],
        span: Span::point(9, 1),
    };
    println!("{:?}", step.span());
    step.visit_spans(&mut |span| span.line += 3);
    println!("{step:?}");
    let mut map = BTreeMap::from([(s, Span::point(4, 2)), (Span::point(9, 1), s)]);
    map.visit_spans(&mut |span| span.line = 12 - span.line);
    println!("{map:?}");
    deep();
    names();
    if let Ok(path) = std::env::var("CS_WALK_INPUTS") {
        harvested(&path);
    }
}

// Rust's walks iterate with a heap stack, so a chain of any depth answers
// on the default main-thread stack. Build and take the chains apart in
// loops: a recursive drop would overflow in stock Rust as well.
fn deep() {
    let s = Span::point(1, 1);
    let depth = 150_000;
    let mut e = Expr::None(s);
    for _ in 0..depth {
        e = Expr::Some(Box::new(e), s);
    }
    println!("deep expr walk {}", e.walk().count());
    println!("deep expr operands {}", e.operands().count());
    while let Expr::Some(inner, _) = e {
        e = *inner;
    }
    let mut nodes = vec![Node::Empty(s)];
    for _ in 0..depth {
        nodes = vec![Node::Element {
            tag: "e".into(),
            positional: vec![],
            attrs: vec![],
            children: nodes,
            span: s,
            instance: 0,
        }];
    }
    println!("deep node walk {}", Node::walk(&nodes).count());
    while let Some(Node::Element { children, .. }) = nodes.pop() {
        nodes = children;
    }
}

// Every public NameSpans map, with keys the visitor reverses and folds
// together, so K must sort each map and keep the last of equal keys.
fn names() {
    let mut ns = NameSpans::default();
    for i in 0..40u32 {
        let k = Span::at(i + 1, 2, 3, 0);
        ns.extents.insert(k, Span::at(i + 1, 4, 5, 0));
        ns.names.insert(Span::at(i + 1, 6, 7, 0), k);
        ns.sources.insert(Span::at(i + 1, 8, 9, 0), k);
        ns.margin_values
            .insert(Span::at(i + 1, 10, 11, 1), (k, format!("m{i}").into()));
    }
    let mut calls = 0u32;
    ns.visit_spans(&mut |span| {
        calls += 1;
        span.line = 100 - span.line % 13;
        span.end_col = span.col;
    });
    println!("names {calls} {ns:?}");
    // 15,000 keys in reverse: the rebuild is a sort, not a shifted prefix.
    let mut big: BTreeMap<Span, u32> = (0..15_000).map(|i| (Span::at(i + 1, 1, 1, 0), i)).collect();
    big.visit_spans(&mut |span| span.line = 20_000 - span.line);
    let first = big.iter().next().map(|(k, v)| (k.line, *v));
    println!("reversed {} {:?} {:?}", big.len(), first, big.values().last());
    let mut wide = NameSpans::default();
    for i in 0..15_000u32 {
        wide.extents.insert(Span::at(i + 1, 1, 1, 0), Span::at(i + 1, 2, 2, 0));
    }
    wide.visit_spans(&mut |span| span.line = 20_000 - span.line / 2);
    let first = wide.extents.iter().next().map(|(k, v)| (k.line, v.line));
    println!("reversed extents {} {:?}", wide.extents.len(), first);
}

// Visit whole parsed files from the harvested suite inputs with a visitor
// that moves and merges keys. Prints counts and a digest of every result.
fn harvested(path: &str) {
    let bytes = std::fs::read(path).unwrap();
    let mut data = &bytes[..];
    let word = |data: &mut &[u8]| {
        let (a, b) = data.split_at(4);
        *data = b;
        u32::from_le_bytes(a.try_into().unwrap())
    };
    let (mut files, mut maps, mut margins, mut writes) = (0u64, 0u64, 0u64, 0u64);
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    while !data.is_empty() {
        let len = word(&mut data);
        let (_line, _col, id) = (word(&mut data), word(&mut data), word(&mut data));
        let (src, rest) = data.split_at(len as usize);
        data = rest;
        let Ok(text) = std::str::from_utf8(src) else { continue };
        let mut file = match contract_syntax::parse_source_partial(text, id) {
            Ok(f) => f,
            Err(p) => match p.file {
                Some(f) => *f,
                None => continue,
            },
        };
        let mut n = 0u32;
        file.visit_spans(&mut |span| {
            n = n.wrapping_add(1);
            span.line = (span.line % 5) + 1 + n % 2;
            span.end_col = span.col;
        });
        files += 1;
        let names = &file.names;
        maps += (names.extents.len() + names.names.len() + names.sources.len()) as u64;
        margins += names.margin_values.len() as u64;
        let text = format!("{file:?}");
        if !text.contains("writes: {}") && text.contains("writes: {") {
            writes += 1;
        }
        for b in text.bytes() {
            digest = (digest ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
    }
    println!("harvested files {files} map entries {maps} margin values {margins} files with writes {writes} digest {digest:016x}");
}

// Byte equality is the sole text operation. Both arguments are Rust str.
#[cfg(reference)]
fn spellings() {
    let mut state = 0x7365_6564_u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let s = Span::point(1, 1);
    let alphabet = [
        '\0',
        '\n',
        '\t',
        'a',
        'A',
        'π',
        '\u{301}',
        '界',
        '🦀',
        '\u{10ffff}',
    ];
    let mut count = 0;
    for _ in 0..100_000 {
        let params: Vec<String> = (0..next() % 6)
            .map(|_| {
                (0..next() % 16)
                    .map(|_| alphabet[next() as usize % alphabet.len()])
                    .collect()
            })
            .collect();
        let mut ranges = vec![];
        let mut bytes = vec![];
        let edges: Vec<u32> = (0..u32::try_from(params.len()).unwrap()).collect();
        for p in &params {
            ranges.push(u32::try_from(bytes.len()).unwrap());
            bytes.extend_from_slice(p.as_bytes());
            ranges.push(u32::try_from(bytes.len()).unwrap());
        }
        let n = u32::try_from(edges.len()).unwrap();
        ranges.extend([0, n]);
        let expr = Expr::Arrow {
            params,
            body: Box::new(Expr::None(s)),
            span: s,
        };
        let (_, b) = expr.scoped_operands().next().unwrap();
        for j in 0..10 {
            let mut query = b
                .iter()
                .nth((next() % n.max(1)) as usize)
                .unwrap_or("")
                .to_owned();
            match j % 4 {
                1 => query.push(alphabet[next() as usize % alphabet.len()]),
                2 => {
                    query.pop();
                }
                3 => query.clear(),
                _ => (),
            }
            let got = walk_ffi::cs_binds_contains(
                n,
                u32::MAX,
                u32::MAX,
                &ranges,
                &edges,
                &bytes,
                query.as_bytes(),
            )
            .unwrap();
            assert_eq!(got, b.contains(&query), "case {count}: {b:?} {query:?}");
            count += 1;
        }
    }
    eprintln!("spelling comparisons {count}");
}
