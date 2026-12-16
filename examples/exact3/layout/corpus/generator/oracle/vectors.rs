fn main() {
    boundaries();
    let mut seen = std::collections::BTreeSet::new();
    let mut state = 0x1186_0005u64;
    for seed in ranges::Set::BOTH.into_iter().flat_map(ranges::seeds) {
        let f = generate::Family::for_seed(seed);
        let s = generate::stratum(seed);
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let first = seen.insert((f, s));
        if seed >= 60 && !first && seed % 500 != 499 && state % 500 != 0 {
            continue;
        }
        let mut v = vec![];
        ordered(&generate::generate(seed), 0, &mut v);
        println!(
            "{}",
            serde_json::json!([
                seed,
                f as u32,
                f.minimum_admitted(),
                s.unwrap_or(""),
                v,
                refusal(&generate::generate(seed))
            ])
        );
    }
    for (id, &corpus) in ranges::CORPORA.iter().enumerate() {
        for set in ranges::Set::BOTH {
            let answers = generate::variety(corpus, set);
            println!(
                "{}",
                serde_json::json!(["population", id, set as u32, answers])
            );
        }
    }
    for first in (0..6).chain((6..19u64).map(|i| i * 1000)) {
        let family = generate::Family::for_seed(first);
        let mut distinct: [std::collections::BTreeSet<String>; 3] = Default::default();
        for seed in first..first + 3 {
            let doc = generate::generate(seed);
            let keys = [
                doc.html(),
                ledger::shape(&doc, true),
                ledger::shape(&doc, false),
            ];
            if seed == first {
                println!(
                    "{}",
                    serde_json::json!(["projection", first, family.to_string(), keys])
                );
            }
            for (seen, key) in distinct.iter_mut().zip(keys) {
                seen.insert(key);
            }
        }
        println!(
            "{}",
            serde_json::json!(["prefix", first, distinct.map(|s| s.len())])
        );
    }
}
fn boundaries() {
    use document::{Element, Node};
    use exact_layout::{Display as D, FloatSide as F, Overflow};
    use property::Property as P;
    use std::num::NonZeroU8;
    let cases = vec![
        Node {
            element: Element::Button,
            ..Node::default()
        }
        .with(P::Display(D::Inline)),
        Node {
            element: Element::Button,
            children: vec![Node {
                element: Element::Span,
                ..Node::default()
            }],
            ..Node::default()
        },
        Node {
            element: Element::Button,
            text: "ok".into(),
            ..Node::default()
        },
        Node::default().with(P::LegacyBox("-webkit-box")),
        Node::default().with(P::LegacyVertical("vertical")),
        Node::default()
            .with(P::LegacyBox("-webkit-box"))
            .with(P::LegacyVertical("vertical"))
            .with(P::LegacyClamp(NonZeroU8::new(1).unwrap())),
        Node {
            children: vec![
                Node::default().with(P::Display(D::InlineFlex)),
                Node::default().with(P::Float(F::Left)),
            ],
            ..Node::default()
        },
        Node::default()
            .with(P::LegacyBox("-webkit-box"))
            .with(P::LegacyVertical("vertical"))
            .with(P::LegacyClamp(NonZeroU8::new(1).unwrap()))
            .with(P::Overflow(Overflow::Hidden)),
    ];
    for node in cases {
        let mut row = vec![];
        ordered(&node, 0, &mut row);
        println!("{}", serde_json::json!(["probe", row, refusal(&node)]));
    }
    for seed in [0, 2, 6, 9, 6000, 14000, 15000, 16000, 17000, 18000] {
        let f = generate::Family::for_seed(seed);
        let mut values = vec![];
        let mut ends = vec![];
        let mut distinct = std::collections::BTreeSet::new();
        for i in [seed, seed, seed + 1, seed + 1, seed + 2] {
            let key = ledger::shape(&generate::generate(i), false);
            values.extend(key.bytes());
            ends.push(values.len() as i32);
            distinct.insert(key);
        }
        println!(
            "{}",
            serde_json::json!([
                "keys",
                f as u32,
                f.refusal().unwrap_or(""),
                values,
                ends,
                distinct.len()
            ])
        );
    }
}
