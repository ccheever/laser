fn words(r: &Reduced) -> [i64; 8] {
    let w = r.witness();
    let d = r.difference;
    [
        w.id as i64,
        w.display as i64,
        w.parent as i64,
        d.node as i64,
        crate::lc_ledger::edge_id(d.edge),
        d.expected.is_some() as i64 + 2 * d.actual.is_some() as i64,
        d.expected.unwrap_or_default() as i64,
        d.actual.unwrap_or_default() as i64,
    ]
}

fn minimize(
    browser: &mut impl Batch,
    mut current: Reduced,
    captures: &mut usize,
    read: &impl Fn(&Node) -> Result<Reading, String>,
) -> Result<Reduced, String> {
    let witness = current.witness();
    let want = words(&current);
    loop {
        let docs = collect_candidates(&current.document, witness);
        let mut state = [0, 0, 0, *captures as u64];
        let mut measured: Option<Reduced> = None;
        let mut replies = Vec::new().into_iter();
        loop {
            let got = measured.as_ref().map(words);
            let op = crate::lc::lc_reduce_one(
                docs.len().try_into().unwrap(),
                BATCH as u32,
                &want,
                got.as_ref().map_or(&[][..], |v| v.as_slice()),
                &mut state,
            )
            .unwrap();
            let at = state[1] as usize;
            *captures = state[3] as usize;
            match op {
                1 => {
                    let batch: Vec<_> = docs[at..state[2] as usize].iter().collect();
                    replies = browser.batch(&batch)?.into_iter();
                    assert_eq!(batch.len(), replies.len());
                }
                2 => {
                    measured = match replies.next().unwrap() {
                        Ok(frames) => Reduced::measure(docs[at].clone(), frames, read)?,
                        Err(_) => None,
                    }
                }
                3 => {
                    current = measured.unwrap();
                    break;
                }
                4 => return Ok(current),
                _ => panic!("reducer request {op}"),
            }
        }
    }
}

fn dev_case(seed: u64) -> Result<Frames, String> {
    let selection = crate::lc::lc_reduce_inspect(seed).unwrap();
    let value =
        u64::try_from(selection).map_err(|_| "Choose a seed from a declared development range")?;
    let corpus = crate::ranges::CORPORA[(value >> 32) as usize];
    match load(corpus, Set::Development)?.swap_remove(value as u32 as usize) {
        (_, Expected::Frames(frames)) => Ok(frames),
        (_, Expected::Digest(_)) => Err("the development store holds frames".into()),
    }
}

fn groups(cases: &[(String, u64, Reduced)]) -> Vec<(usize, usize)> {
    let mut keys = Vec::new();
    let mut rows = Vec::new();
    for (name, _, reduced) in cases {
        rows.extend(crate::lc_ledger::score_tree(&reduced.document));
        rows.push(u32::try_from(keys.len()).unwrap());
        keys.extend_from_slice(name.as_bytes());
        rows.push(u32::try_from(keys.len()).unwrap());
    }
    let mut order = vec![0; cases.len()];
    let mut best = order.clone();
    let mut counts = order.clone();
    let n = crate::lc::lc_reduce_all(
        &cases.iter().map(|r| r.1).collect::<Vec<_>>(),
        &rows,
        &keys,
        &mut vec![0; 4 * order.len()],
        &mut best,
        &mut counts,
        &mut order,
    )
    .unwrap();
    order[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&id| (counts[id as usize] as usize, best[id as usize] as usize))
        .collect()
}
