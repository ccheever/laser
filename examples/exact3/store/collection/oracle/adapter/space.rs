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
    let [lo, hi] = [11, 12].map(|family| crate::storage::family_key(collection, family, false));
    let mut job = None;
    store
        .range(
            Range {
                lo: Bound::Included(&lo),
                hi: Bound::Excluded(&hi),
                limit: 1,
                reverse: false,
            },
            &mut |key, value| {
                job = Some((key.to_vec(), value.to_vec()));
                false
            },
        )
        .map_err(store_refusal)?;
    let Some((key, cursor)) = job else {
        return Ok(None);
    };
    let space = u32::try_from(
        col_boundary::col_space_job(collection, &key, &cursor, live[0], live[1]).unwrap(),
    )
    .map_err(|_| Refusal::DamagedStore)?;
    let [first, end] = [2, 3].map(|kind| space_key(collection, space, 0, kind));
    let mut state = [0; 5];
    let mut deletes = Vec::new();
    let lo = if cursor.is_empty() {
        Bound::Included(&first[..])
    } else {
        Bound::Excluded(&cursor[..])
    };
    store
        .range(
            Range {
                lo,
                hi: Bound::Excluded(&end),
                limit: 1001,
                reverse: false,
            },
            &mut |found, _| {
                let take = col_boundary::col_space_take(
                    &mut state,
                    found.len() as u32,
                    limit as u64,
                    delete_only,
                )
                .unwrap();
                if take {
                    deletes.push(found.to_vec());
                }
                take
            },
        )
        .map_err(store_refusal)?;
    let tail = match col_boundary::col_space_finish(&mut state, space).unwrap() {
        1 => Operation::Delete(key),
        2 => Operation::Put(key, deletes.last().unwrap().clone()),
        3 => {
            return Err(Refusal::OversizeBatch(Size {
                actual: state[4],
                limit: limit as u64,
            }))
        }
        _ => unreachable!(),
    };
    let part = match state[2] {
        0 => None,
        n => Some(
            Batch::new(deletes[..n as usize].iter().cloned().map(Operation::Delete))
                .map_err(store_refusal)?,
        ),
    };
    let batch = Batch::new(deletes.into_iter().map(Operation::Delete).chain([tail]))
        .map_err(store_refusal)?;
    Ok(Some((batch, part)))
}
