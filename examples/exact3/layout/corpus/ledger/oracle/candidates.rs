pub fn simpler(p: &property::Property) -> u32 {
    let mut x = vec![];
    let row = pack(p, &mut x);
    k::lc_property_simpler(&row, &x, &mut [0; 24], &mut [0; 5])
        .unwrap()
        .try_into()
        .unwrap()
}

fn assess(t: &Tree, ids: &[u32], witness: &[u32]) -> Option<[u32; 4]> {
    let mut stack = vec![0; ids.len()];
    let mut dst = vec![
        0;
        capacity(
            capacity(capacity(256, 8, t.nodes.len()), 8, t.props.len()),
            4,
            t.text.len()
        )
    ];
    let mut score = [0; 4];
    loop {
        match k::lc_reduce_assess(
            &t.nodes, &t.props, &t.extra, &t.text, ids, witness, &mut stack, &mut dst, &mut score,
        )
        .unwrap()
        {
            1 => return Some(score),
            0 => return None,
            -1 => dst.resize(grow(dst.len()), 0),
            code => panic!("assessment {code}"),
        }
    }
}

pub fn score_tree(doc: &document::Node) -> [u32; 4] {
    let mut t = Tree::default();
    t.push(doc, 0);
    assess(&t, &vec![0; t.nodes.len() / 8], &[]).unwrap()
}

pub fn candidates(doc: &document::Node, ids: &[u32], witness: &[u32]) -> Vec<document::Node> {
    let mut src = Tree::default();
    src.push(doc, 0);
    let initial = assess(&src, ids, &[]).unwrap();
    let mut t = Tree {
        nodes: vec![0; src.nodes.len()],
        props: vec![0; src.props.len()],
        extra: vec![0; src.extra.len() + 5],
        text: vec![0; src.text.len() + 1],
    };
    let mut kept = vec![0; ids.len()];
    let mut scores = vec![];
    let mut keys = vec![];
    let mut drafts = vec![];
    let mut info = vec![0; 2 * ids.len() + src.props.len() / 6];
    let mut edits = vec![
        0;
        capacity(
            capacity(capacity(8, 8, ids.len()), 4, src.text.len()),
            4,
            src.props.len()
        )
    ];
    let mut tmp = vec![0; edits.len()];
    let used = loop {
        let n = k::lc_reduce_plan(
            &src.nodes, &src.props, &src.extra, ids, &src.text, witness[0], &mut info, &mut tmp,
            &mut edits,
        )
        .unwrap();
        if n != -1 {
            break usize::try_from(n).expect("plan");
        }
        edits.resize(grow(edits.len()), 0);
        tmp.resize(edits.len(), 0);
    };
    for change in edits[..4 * used].chunks_exact(4) {
        t.nodes.resize(src.nodes.len(), 0);
        t.text.fill(0);
        let n = k::lc_reduce_candidate(
            &src.nodes,
            &src.props,
            &src.extra,
            &src.text,
            ids,
            change,
            &mut t.nodes,
            &mut t.props,
            &mut t.extra,
            &mut t.text,
            &mut kept,
        )
        .unwrap();
        let n = usize::try_from(n).expect("candidate");
        t.nodes.truncate(8 * n);
        let Some(score) = assess(&t, &kept[..n], witness) else {
            continue;
        };
        scores.extend(score);
        scores.push(keys.len().try_into().unwrap());
        for v in &kept[..n] {
            keys.extend(v.to_le_bytes());
        }
        for v in t.nodes.iter().chain(&t.props[..score[1] as usize * 6]) {
            keys.extend(v.to_le_bytes());
        }
        keys.extend_from_slice(&t.text[..score[2] as usize]);
        scores.push(keys.len().try_into().unwrap());
        drafts.push(Some(restore(
            &t.nodes,
            &t.props,
            &t.extra,
            &t.text,
            &kept[..n],
        )));
    }
    let mut order = vec![0; drafts.len()];
    let n = k::lc_reduce_order(&initial, &scores, &keys, &mut order).unwrap();
    order[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&i| drafts[i as usize].take().unwrap())
        .collect()
}
