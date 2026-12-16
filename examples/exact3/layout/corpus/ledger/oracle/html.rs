pub fn parse(
    html: &str,
    rows: &std::collections::BTreeMap<String, property::Property>,
) -> Result<document::Node, String> {
    let mut keys = vec![];
    let mut ends = vec![];
    let mut values = vec![];
    let mut extra = vec![];
    for (name, property) in rows {
        keys.extend_from_slice(name.as_bytes());
        ends.push(keys.len().try_into().unwrap());
        values.extend(pack(property, &mut extra));
    }
    parse_table(
        html,
        &Declarations {
            keys,
            ends,
            values,
            extra,
        },
    )
}
pub fn parse_table(html: &str, rows: &Declarations) -> Result<document::Node, String> {
    let Declarations {
        keys,
        ends,
        values,
        extra,
    } = rows;
    let mut nodes = vec![0; 8 * (1 + html.len() / 10)];
    let mut props = vec![0; capacity(6, 6, html.len() / 2)];
    let mut bytes = vec![0; html.len()];
    let capacity = nodes.len() / 8;
    let mut dst = vec![0; self::capacity(512, 4, html.len())];
    let count = k::lc_representatives_parse(
        html.as_bytes(),
        &keys,
        &ends,
        &values,
        &extra,
        &mut nodes,
        &mut props,
        &mut bytes,
        &mut vec![0; capacity],
        &mut vec![0; capacity],
        &mut vec![0; capacity],
        &mut dst,
    )
    .unwrap();
    if count <= -3 {
        dst.truncate((-3 - count) as usize);
        return Err(String::from_utf8(dst).unwrap());
    }
    assert!(count > 0, "invalid parse result {count}: {html:?}");
    Ok(restore(
        &nodes[..count as usize * 8],
        &props,
        &extra,
        &bytes,
        &vec![0; count as usize],
    ))
}

fn restore(
    nodes: &[i32],
    props: &[i32],
    extra: &[i32],
    bytes: &[u8],
    ids: &[u32],
) -> document::Node {
    let mut children: Vec<(i32, document::Node)> = vec![];
    for (id, row) in nodes.chunks_exact(8).enumerate().rev() {
        let mut node = document::Node {
            reduction_id: ids[id] as usize,
            element: match row[1] {
                0 => document::Element::Div,
                1 => document::Element::Span,
                2 => document::Element::Button,
                3 => document::Element::image(row[2] as u16, row[3] as u16),
                _ => unreachable!(),
            },
            text: String::from_utf8(bytes[row[6] as usize..][..row[7] as usize].to_vec()).unwrap(),
            properties: props[row[4] as usize..][..6 * row[5] as usize]
                .chunks_exact(6)
                .map(|p| {
                    convert::unpack(
                        p[0],
                        p[1],
                        p[2],
                        p[3],
                        &extra[p[4] as usize..][..p[5] as usize],
                    )
                })
                .collect(),
            ..Default::default()
        };
        while children.last().is_some_and(|(depth, _)| *depth > row[0]) {
            node.children.push(children.pop().unwrap().1);
        }
        children.push((row[0], node));
    }
    assert_eq!(children.len(), 1);
    children.pop().unwrap().1
}

pub struct Declarations {
    pub keys: Vec<u8>,
    pub ends: Vec<u32>,
    pub values: Vec<i32>,
    pub extra: Vec<i32>,
}
pub fn declarations(corpus: Corpus) -> Declarations {
    let mut t = Tree::default();
    for set in [Set::Development, Set::HeldOut] {
        for seed in corpus.seeds(set) {
            t.push(&crate::generate::generate(seed), 0);
        }
    }
    let boundaries: Vec<_> = t
        .nodes
        .chunks_exact(8)
        .map(|p| (p[4] / 6 + p[5]) as u32)
        .collect();
    t.extra.resize(t.extra.len() + 5, 0);
    let mut cap = 1024;
    loop {
        let mut keys = vec![0; capacity(0, 64, cap)];
        let mut ends = vec![0; cap];
        let mut values = vec![0; capacity(0, 6, cap)];
        let n = k::lc_representatives_declarations(
            &t.props,
            &boundaries,
            &mut t.extra,
            &mut vec![0; cap],
            &mut vec![0; capacity(0, 64, cap)],
            &mut vec![0; capacity(0, 4, cap)],
            &mut keys,
            &mut ends,
            &mut values,
        )
        .unwrap();
        if n == -1 {
            cap = grow(cap);
            continue;
        }
        let n = usize::try_from(n).unwrap();
        ends.truncate(n);
        values.truncate(n * 6);
        keys.truncate(ends.last().copied().unwrap_or(0) as usize);
        return Declarations {
            keys,
            ends,
            values,
            extra: t.extra,
        };
    }
}
