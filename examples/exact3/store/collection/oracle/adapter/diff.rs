pub(super) fn diff(old: &View, next: &View) -> Edits {
    let mut out = [0; 3072];
    let used = col_boundary::col_diff(
        &packet(old, next),
        old.rows.len() as u32,
        next.rows.len() as u32,
        &mut out,
    )
    .unwrap();
    assert_ne!(used, 0);
    out[..used as usize - 1]
        .chunks_exact(4)
        .map(|e| {
            let read = |v: &View| v.rows.values().nth(e[3] as usize).unwrap().value.clone();
            match e[0] {
                1 => Edit::Delete(Delete {
                    index: e[1],
                    identity: read(old).at.identity,
                }),
                2 => Edit::Insert(Insert {
                    index: e[2],
                    row: read(next),
                }),
                3 => Edit::Move(Move {
                    from: e[1],
                    to: e[2],
                    at: read(next).at,
                }),
                4 => Edit::Update(Update {
                    index: e[1],
                    row: read(next),
                }),
                _ => crate::invariant("view edit"),
            }
        })
        .collect()
}
