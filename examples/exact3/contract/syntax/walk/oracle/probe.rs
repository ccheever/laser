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
