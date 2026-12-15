pub(super) fn generated(r: &mut crate::Stream, i: usize) {
    let collection = r.next() as u32;
    let space = if r.pick(4) == 0 { 0 } else { r.next() as u32 };
    let mut key = job_key(collection, space);
    if r.pick(4) == 0 {
        r.alter(&mut key, i)
    }
    let [first, end] = extent(collection, space);
    let mut cursor = match r.pick(6) {
        0 => vec![],
        1 => end,
        2 => first.clone(),
        3 => r.next().to_be_bytes().to_vec(),
        _ => [first.as_slice(), &r.next().to_be_bytes()[..]].concat(),
    };
    if !cursor.is_empty() && r.pick(3) == 0 {
        r.alter(&mut cursor, i)
    }
    let live = [
        if r.pick(5) == 0 { space } else { 1 },
        if r.pick(6) == 0 { space } else { 2 },
    ];
    let actual = crate::k::col_space_job(collection, &key, &cursor, live[0], live[1]);
    let expected = (|| -> Result<u32, Refusal> {
        let lo = [&collection_prefix(collection)[..], &[JOBS]].concat();
        /*decode*/
        Ok(space)
    })();
    assert_eq!(
        actual,
        Ok(expected.map(u64::from).unwrap_or(1 << 32)),
        "retired {collection} {key:?} {cursor:?} {live:?}"
    );
}
