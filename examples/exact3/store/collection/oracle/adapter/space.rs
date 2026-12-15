fn space_key(id: CollectionId, space: u32, page: u32, kind: u32) -> Vec<u8> {
    let mut dst = [0; 16];
    let n = col_boundary::col_space_key(id, space, page, kind, &mut dst).unwrap();
    dst[..n as usize].to_vec()
}

pub(super) fn job_key(collection: CollectionId, space: u32) -> Vec<u8> {
    space_key(collection, space, 0, 0)
}

pub(super) fn receipt_key(collection: CollectionId, space: u32, page: u32) -> Vec<u8> {
    space_key(collection, space, page, 1)
}

pub(super) fn slice(
    store: &impl Store,
    collection: CollectionId,
    live: [u32; 2],
    limit: usize,
    delete_only: bool,
) -> Result<Option<(Batch, Option<Batch>)>, Refusal> {
    let mut state = [0; 13];
    let mut lo = vec![0; 16];
    let mut hi = [0; 16];
    let bounds = |s: &[u64], a: &[u8], b: &[u8], f: &mut dyn FnMut(&[u8], &[u8]) -> bool| {
        let low = &a[..s[6] as usize];
        store
            .range(
                Range {
                    lo: if s[9] == 0 {
                        Bound::Included(low)
                    } else {
                        Bound::Excluded(low)
                    },
                    hi: Bound::Excluded(&b[..s[7] as usize]),
                    limit: s[8] as usize,
                    reverse: false,
                },
                f,
            )
            .map_err(store_refusal)
    };
    let mut job = None;
    assert_eq!(
        col_boundary::col_space_scan(
            collection,
            &mut state,
            false,
            &[],
            &[],
            live[0],
            live[1],
            &mut lo,
            &mut hi
        )
        .unwrap(),
        2
    );
    bounds(&state, &lo, &hi, &mut |k, v| {
        job = Some((k.to_vec(), v.to_vec()));
        false
    })?;
    let found = job.is_some();
    let (key, cursor) = job.unwrap_or_default();
    lo.resize(cursor.len().max(16), 0);
    match col_boundary::col_space_scan(
        collection, &mut state, found, &key, &cursor, live[0], live[1], &mut lo, &mut hi,
    )
    .unwrap()
    {
        1 => return Ok(None),
        2 => {}
        3 => return Err(Refusal::DamagedStore),
        _ => crate::invariant("space scan"),
    }
    let mut log = vec![];
    let request = state;
    bounds(&request, &lo, &hi, &mut |k, _| loop {
        match col_boundary::col_space_stage(&mut state, &mut log, k, limit as u64, delete_only)
            .unwrap()
        {
            1 => return false,
            2 => return true,
            3 => log.resize((log.len() * 2).max(64), 0),
            _ => crate::invariant("space visit"),
        }
    })?;
    let mut span = [0; 2];
    let read = |r: [u32; 2]| log[r[0] as usize..r[1] as usize].to_vec();
    let tail = match col_boundary::col_space_emit(&mut state, &log, &mut span).unwrap() {
        1 => Operation::Delete(key),
        2 => Operation::Put(key, read(span)),
        3 => {
            return Err(Refusal::OversizeBatch(Size {
                actual: state[4],
                limit: limit as u64,
            }))
        }
        _ => crate::invariant("space tail"),
    };
    let deletes = std::iter::from_fn(|| {
        match col_boundary::col_space_emit(&mut state, &log, &mut span).unwrap() {
            4 => Some(Operation::Delete(read(span))),
            5 => None,
            _ => crate::invariant("space emission"),
        }
    })
    .collect::<Vec<_>>();
    let part = match state[2] {
        0 => None,
        n => Some(Batch::new(deletes[..n as usize].iter().cloned()).map_err(store_refusal)?),
    };
    let batch = Batch::new(deletes.into_iter().chain([tail])).map_err(store_refusal)?;
    Ok(Some((batch, part)))
}
