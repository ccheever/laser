// Included alongside the original private fractional-track case generator.
#[test]
fn lc_oracle() {
    use crate::{generate, ranges, scroll_hosts as sh};
    use exact_layout::{Direction, LayoutRect, LayoutUnit, Overflow, ScrollGeometry};
    use serde_json::json;
    use std::io::Write as _;
    let path = std::path::PathBuf::from(std::env::var("LC_RECORD").unwrap());
    let mut file = std::fs::File::create(path.join("cases.jsonl")).unwrap();
    let mut emit = |v: serde_json::Value| writeln!(file, "{v}").unwrap();
    for set in ranges::Set::BOTH {
        let seeds: Vec<_> = ranges::seeds(set).collect();
        emit(json!(["seeds", set as u32, set.name(), seeds]));
        for (id, &c) in ranges::CORPORA.iter().enumerate() {
            let name = c.to_string();
            assert_eq!(ranges::selected(&name), Ok(c));
            let family: Vec<_> = c.families().iter().map(|x| *x as u32).collect();
            let range = c.seeds(set);
            for seed in range.clone() {
                assert_eq!(ranges::Corpus::for_seed(seed), c);
                assert_eq!(ranges::Corpus::containing(seed, set), Some(c));
            }
            emit(json!([
                "range",
                id,
                set as u32,
                name,
                c.current(),
                c.captures_column_fragments(),
                c.len(),
                range.start,
                range.end,
                family,
                c.file("π/frames")
            ]));
        }
    }
    for name in [
        "",
        "Legacy",
        "columns ",
        "block",
        "é",
        "held-out",
        "grid-styl",
        "button-contentx",
        "unknown filename outside the table",
    ] {
        emit(json!([
            "unknown",
            name,
            ranges::selected(name).unwrap_err()
        ]));
    }
    let captured =
        std::fs::read_to_string(data_path("controls-grid-fractional-tracks.tsv")).unwrap();
    let docs = cases();
    assert_eq!(docs.len(), captured.lines().count());
    for ((name, node), line) in docs.into_iter().zip(captured.lines()) {
        let mut fields = line.split('\t');
        assert_eq!(fields.next(), Some(name.as_str()));
        let original = page(&node);
        assert_eq!(fields.next(), Some(hex(&original).as_str()));
        emit(json!(["page", node.browser_html(), "", original]));
        let rows = fields
            .map(|f| {
                f.split(',')
                    .map(|x| x.parse::<i32>().unwrap())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let payload = serde_json::to_string(&rows).unwrap();
        emit(json!([
            "rows",
            payload,
            serde_json::from_str::<Vec<[i32; 6]>>(&payload).unwrap()
        ]));
    }
    for (markup, before) in [("", ""), ("<div>雪</div>", "let x='π';"), ("\0", "\n\t")] {
        emit(json!([
            "page",
            markup,
            before,
            box_page::page(markup, before)
        ]));
    }
    for payload in [
        "[]",
        "[[]]",
        "",
        "[[1,2,3,4,5,6,7]]",
        "[[1,2,3,4,5]]",
        "null",
        "[1]",
        "[[2147483647,-2147483648,0,1,-2,3]]",
        "[[2147483648,2,3,4,5,6]]",
        "[[-2147483649,2,3,4,5,6]]",
        "[[0,1.0,2,3,4,5]]",
        "[[0,1,2,3,4,-0]]",
        "[[0,1,2,3,4,5]]x",
        "[ [ 0, 1, 2, 3, 4, 5 ],\n[6,7,8,9,10,11]]\t",
    ] {
        emit(json!([
            "rows",
            payload,
            serde_json::from_str::<Vec<[i32; 6]>>(payload).ok()
        ]));
    }
    emit(json!(["measured", sh::OBSERVATION, sh::measured_gutters()]));
    for dir in [Direction::Ltr, Direction::Rtl] {
        for bits in 0..4 {
            for pixels in [[13, 11], [0, 0], [65535, 1]] {
                let g = sh::gutters([bits & 1 != 0, bits & 2 != 0], dir, pixels);
                emit(json!([
                    "gutters",
                    bits,
                    dir as u32,
                    pixels,
                    [g.left.raw(), g.right.raw(), g.top.raw(), g.bottom.raw()]
                ]));
            }
        }
    }
    for extent in [
        -97, -96, -95, -33, -32, -31, -1, 0, 1, 31, 32, 33, 63, 64, 65, 95, 96, 97,
    ] {
        for port in [-33, -32, 0, 31, 32, 64] {
            emit(json!([
                "overflow",
                extent,
                port,
                sh::overflows(extent, port)
            ]));
        }
    }
    let all = [
        Overflow::Visible,
        Overflow::Hidden,
        Overflow::Clip,
        Overflow::Scroll,
        Overflow::Auto,
    ];
    let policies: Vec<_> = all.iter().flat_map(|&x| all.map(|y| [x, y])).collect();
    for current in [false, true] {
        emit(json!([
            "initial",
            current,
            sh::pack_policies(&policies),
            sh::pack_bars(&sh::initial(&policies, current))
        ]));
    }
    let mut seed = 149_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 12
    };
    for _ in 0..24 {
        let bars = sh::initial(&policies, true);
        let mut frozen = vec![false; policies.len()];
        let mut publications = Vec::new();
        for _ in 0..40 {
            let index = (next() as usize) % policies.len();
            let mut rect = || LayoutRect {
                x: LayoutUnit::ZERO,
                y: LayoutUnit::ZERO,
                width: LayoutUnit::from_raw((next() % 192) as i32),
                height: LayoutUnit::from_raw((next() % 192) as i32),
            };
            let g = ScrollGeometry {
                port: rect(),
                overflow: rect(),
            };
            publications.push((index, g, next() % 2 == 0));
        }
        let _ = sh::activate(&policies, &bars, &mut frozen, publications.into_iter());
    }
    let corpus = ranges::selected("scroll").unwrap();
    for seed in corpus.seeds(ranges::Set::Development) {
        if generate::stratum(seed).is_some_and(|s| s.starts_with("flex and grid")) {
            continue;
        }
        let doc = generate::generate(seed);
        for overflow_bias in [0, 32] {
            let seeds = crate::engine::Seeds {
                current: true,
                overflow_bias,
                ..Default::default()
            };
            crate::engine::read_seeded(&doc, &seeds).unwrap();
        }
    }
    for (_, doc) in super::scroll_measure::controls() {
        crate::engine::read_for(corpus, &doc).unwrap();
    }
}

#[test]
fn lc_oracle_policy_extras() {
    use crate::document::Element;
    let _ = crate::scroll_hosts::policies(&Node {
        children: vec![
            Node {
                element: Element::image(1, 1),
                ..Node::default()
            },
            Node {
                element: Element::Svg(None),
                ..Node::default()
            },
            Node {
                element: Element::EmptyImage,
                ..Node::default()
            },
            Node {
                element: Element::Button,
                ..Node::default()
            }
            .with(P::Overflow(exact_layout::Overflow::Scroll))
            .with(P::OverflowX(exact_layout::Overflow::Visible)),
        ],
        ..Node::default()
    });
}
