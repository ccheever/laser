pub fn generate(r: &mut crate::Stream, i: usize) {
    let generation = r.pick(8) as u8;
    let change = Change {
        key: [&[r.pick(4) as u8][..], &3u64.to_be_bytes()].concat(),
        generation: r.next() % 6,
    };
    let mut job = Job::new(
        SpanKeys {
            prefix: r.next().to_be_bytes().to_vec(),
            lo: vec![0],
            hi: vec![3],
        },
        1,
    );
    job.cursor = Cursor {
        point: (r.pick(2) == 0).then(|| change.clone()),
        position: (r.pick(2) == 0).then(|| r.next().to_be_bytes().to_vec()),
        search: match r.pick(6) {
            0 => Search::Start,
            1 => Search::After(change.key),
            2 => Search::Found(change),
            3 => Search::End,
            4 => Search::Right,
            _ => Search::Done,
        },
    };
    let mut b = job.encode().unwrap();
    r.alter(&mut b, i);
    let echo = Job::decode(&b, generation.into())
        .map(|v| v.encode().unwrap())
        .unwrap_or_default();
    super::vector(
        "job",
        &[&[generation, b.len().try_into().unwrap()], &b, &echo],
    )
}
