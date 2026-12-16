pub fn reduction(
    count: usize,
    seed: u64,
    shape: &str,
    d: &str,
    rules: &str,
    html: &str,
    chrome: &str,
    actual: &str,
) -> String {
    text(
        128 + shape.len() + html.len() + chrome.len() + actual.len(),
        |dst| {
            k::lc_reduce_row(
                count as u64,
                seed,
                shape.as_bytes(),
                d.as_bytes(),
                rules.as_bytes(),
                html.as_bytes(),
                chrome.as_bytes(),
                actual.as_bytes(),
                dst,
            )
            .unwrap()
        },
    )
}
pub fn publish(binding: &str, rows: &str) -> String {
    text(256 + binding.len() + rows.len(), |dst| {
        k::lc_reduce_publish(binding.as_bytes(), rows.as_bytes(), dst).unwrap()
    })
}
pub fn measure(expected: &Frames, reading: Reading) -> Option<(Frames, Difference)> {
    let (_, first) = compare_reading(expected, &reading);
    first.map(|d| {
        (
            match reading {
                Reading::Frames(f) => f,
                _ => vec![],
            },
            d,
        )
    })
}
pub(crate) fn compare_reading(expected: &Frames, reading: &Reading) -> (i32, Option<Difference>) {
    let (tag, node, count, actual) = match reading {
        Reading::Frames(f) => (0, 0, 0, tape(f)),
        Reading::Fragments { node, count } => (1, *node as u32, *count as u32, vec![]),
        Reading::Refused(_) => (2, 0, 0, vec![]),
        Reading::Trapped(_) => (3, 0, 0, vec![]),
    };
    let mut result = [0; 8];
    let code = k::lc_ledger_from_reading(
        0,
        tag,
        node,
        count,
        false,
        &tape(expected),
        &actual,
        &[],
        &[],
        &[],
        &mut result,
        &mut [],
        &mut [],
    )
    .unwrap();
    assert!(code >= 0);
    (code, difference_from_words(&result))
}

pub fn target(doc: &document::Node, d: Difference) -> [i64; 5] {
    fn ids(n: &document::Node, output: &mut Vec<u32>) {
        output.push(n.reduction_id.try_into().unwrap());
        for child in &n.children {
            ids(child, output);
        }
    }
    let mut keys = Vec::new();
    ids(doc, &mut keys);
    let mut t = Tree::default();
    t.push(doc, 0);
    let mut result = [0; 5];
    let diff = [
        d.node.try_into().unwrap(),
        edge_id(d.edge) as i32,
        d.expected.is_some() as i32 + 2 * d.actual.is_some() as i32,
        d.expected.unwrap_or_default(),
        d.actual.unwrap_or_default(),
    ];
    assert_eq!(
        k::lc_reduce_target(&t.nodes, &t.props, &keys, &diff, &mut result).unwrap(),
        0
    );
    result
}
pub(crate) fn display(tag: i64) -> exact_layout::Display {
    let property::Property::Display(d) = convert::unpack(0, tag.try_into().unwrap(), 0, 0, &[])
    else {
        unreachable!()
    };
    d
}

pub fn line(file: &str, offset: usize) -> Option<[usize; 3]> {
    let mut row = [0; 3];
    match k::lc_representatives_next(file.as_bytes(), offset.try_into().unwrap(), &mut row).unwrap()
    {
        0 => None,
        1 => Some(row.map(|n| n as usize)),
        other => panic!("row {other}"),
    }
}
pub fn seed_number(field: &str) -> Result<u64, String> {
    let mut seed = [0];
    let message = text(8, |dst| {
        k::lc_representatives_seed(field.as_bytes(), &mut seed, dst).unwrap()
    });
    if message.is_empty() {
        Ok(seed[0])
    } else {
        Err(message)
    }
}
pub fn frame_text(frames: &Frames) -> String {
    let rows = tape(frames);
    text(128, |dst| k::lc_representatives_frames(&rows, dst).unwrap())
}
