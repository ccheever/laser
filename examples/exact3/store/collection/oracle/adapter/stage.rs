use crate::storage::{invalid_status, spec, RecordView};

pub(super) fn stage(
    origin: &Origin<'_>,
    store: &impl Store,
    writes: Vec<Write>,
    next: OriginHead,
) -> Result<Batch, OriginRefusal> {
    match col_boundary::col_origin_link(&origin.h.borrow()).unwrap() {
        2 => (origin.links.unwrap().stage)(origin, store, writes, next),
        1 => stage_ordered::<false, _>(origin, store, writes, next),
        _ => Err(OriginRefusal::NotOpen),
    }
}
pub(super) fn stage_ordered<const PROJECTED: bool, S: Store + ?Sized>(
    origin: &Origin<'_>,
    store: &S,
    writes: Vec<Write>,
    next: OriginHead,
) -> Result<Batch, OriginRefusal> {
    use OriginRefusal::*;
    let info = spec(origin.collection);
    let mut h = vec![0; 512 + info.len() * 3];
    let op = next.last_op.unwrap();
    assert_eq!(
        col_boundary::col_stage_new(&info, PROJECTED, next.seq, op.epoch, op.counter, &mut h)
            .unwrap(),
        0
    );
    for w in writes {
        let (tag, loan, fields) = write_loan(w);
        loop {
            match col_boundary::col_stage_add(&mut h, tag, &loan.meta, &loan.bytes, &fields)
                .unwrap()
            {
                0 => break,
                13 => h.resize(2 * h.len(), 0),
                _ => return Err(Damaged),
            }
        }
    }
    loop {
        let list = h[14] as usize;
        let keys: Vec<_> = (1..=h[list] as usize)
            .map(|i| RecordView(&h).bytes(h[list + i] as usize))
            .collect();
        let borrowed = keys.iter().map(Vec::as_slice).collect::<Vec<_>>();
        let values = store.get_many(&borrowed).map_err(store_reason)?;
        let count = u32::try_from(values.len()).map_err(|_| Damaged)?;
        for (key, value) in keys.iter().zip(values) {
            loop {
                match col_boundary::col_stage_value(
                    &mut h,
                    &info,
                    key,
                    value.is_some(),
                    value.as_deref().unwrap_or_default(),
                )
                .unwrap()
                {
                    0 => break,
                    13 => h.resize(2 * h.len(), 0),
                    _ => return Err(Damaged),
                }
            }
        }
        let capacity = col_boundary::col_stage_capacity(&h).unwrap() as usize;
        if capacity > h.len() {
            h.resize(capacity, 0)
        }
        match col_boundary::col_stage_advance(&mut h, count).unwrap() {
            1 => continue,
            2 => break,
            311 => {
                return Err(KeyPresent {
                    index: h[17] as usize,
                })
            }
            312 => {
                return Err(KeyMissing {
                    index: h[17] as usize,
                })
            }
            313 => {
                return Err(InvalidWrite {
                    index: h[17] as usize,
                    reason: invalid_status(u32::try_from(h[18]).expect("collection ABI range")),
                })
            }
            _ => return Err(Damaged),
        }
    }
    let mut operations = Vec::new();
    for i in 0..u32::try_from(h[h[20] as usize]).map_err(|_| Damaged)? {
        let mut dst = vec![0; 128];
        let mode = loop {
            match col_boundary::col_stage_emit(&mut h, i, &mut dst).unwrap() {
                13 => dst.resize(2 * dst.len(), 0),
                tag @ (1 | 2) => break tag,
                code => return Err(super::why(code, &h, "")),
            }
        };
        let key = RecordView(&h).bytes(h[5] as usize);
        dst.truncate(h[6] as usize);
        operations.push(if mode == 1 {
            Operation::Delete(key)
        } else {
            Operation::Put(key, dst)
        });
    }
    Ok(Batch::new(operations).expect("K checked the origin batch"))
}
