use crate::storage::{invalid_status, spec, RecordLoan};
use exact_collection_api::{Invalid, Position};

fn encode(
    collection: &Collection<'_>,
    tag: u32,
    pos: Option<&Position>,
) -> Result<Vec<u8>, Invalid> {
    let info = spec(collection);
    let mut loan = RecordLoan::default();
    if let Some(p) = pos {
        loan.values(&p.order);
        loan.values(&p.key);
    }
    let mut h = vec![0; 1024 + 3 * info.len() + loan.meta.len() * 4 + loan.bytes.len() / 8];
    let mut dst = vec![0; 1024];
    let status =
        col_boundary::col_order_wire(&info, tag, &loan.meta, &loan.bytes, &mut h, &mut dst)
            .unwrap();
    if status != 0 {
        return Err(invalid_status(status));
    }
    dst.truncate(h[6] as usize);
    Ok(dst)
}
pub(crate) struct Locators {
    index: Vec<u32>,
    data: Vec<u8>,
}
impl Locators {
    fn push(&mut self, key: &[u8], value: &[u8]) -> bool {
        loop {
            match col_boundary::col_locator(
                &mut self.index,
                &mut self.data,
                key,
                match u32::try_from(value.len()) {
                    Ok(n) => n,
                    Err(_) => return false,
                },
            )
            .unwrap()
            {
                0 => return true,
                1 => self.index.resize(2 * self.index.len(), 0),
                2 => self.data.resize(2 * self.data.len(), 0),
                _ => return false,
            }
        }
    }
}
fn read_run(
    store: &impl Store,
    origin: &Origin<'_>,
    seq: u64,
    from: &Cut,
    reverse: bool,
    limit: usize,
) -> Result<Run, OriginRefusal> {
    use OriginRefusal::Damaged;
    let collection = origin.collection;
    let (tag, pos) = match from {
        Cut::Low => (0, None),
        Cut::High => (3, None),
        Cut::Before(p) => (1, Some(p)),
        Cut::After(p) => (2, Some(p)),
    };
    let cut = encode(collection, tag, pos).map_err(OriginRefusal::InvalidWindow)?;
    let family = order_prefix(collection.id, &[], 0);
    let mut dst = vec![0; family.len() * 2 + cut.len() + 1];
    let split = col_boundary::col_origin_bounds(&family, &cut, reverse, &mut dst).unwrap();
    let (lo, hi) = dst.split_at(split as usize);
    let mut positions = Locators {
        index: vec![0; 16],
        data: vec![0; 256],
    };
    store
        .range(
            Range {
                lo: Bound::Included(lo),
                hi: Bound::Excluded(hi),
                limit,
                reverse,
            },
            &mut |k, v| positions.push(k, v),
        )
        .map_err(store_reason)?;
    let command = col_boundary::col_project_begin(
        &mut positions.index,
        u32::try_from(cut[0]).expect("collection ABI range"),
        reverse,
        col_boundary::col_origin_link(&origin.h.borrow()).unwrap() == 2,
        limit as u64,
    )
    .unwrap();
    let mut slots = positions.index.clone();
    let mut rows: Vec<Option<Presented>> = (0..slots[0]).map(|_| None).collect();
    let mut append = |row: PrimaryRecord| {
        let p = encode(collection, 4, Some(&row.position)).map_err(|_| Damaged)?;
        let i = col_boundary::col_project_slot(&mut slots, &positions.data, &p).unwrap();
        if i == 0 {
            return Err(Damaged);
        }
        rows[i as usize - 1] = Some(Presented {
            at: Located {
                identity: row.identity,
                position: row.position,
            },
            row: row.body,
        });
        Ok(())
    };
    match command {
        1 => visit_primaries(store, collection, seq, from, reverse, limit, append)?,
        2 | 3 => {
            (origin.links.unwrap().read)(store, collection, seq, command, &positions, &mut append)?
        }
        5 => (),
        _ => return Err(Damaged),
    }
    if !col_boundary::col_project_done(&slots).unwrap() {
        return Err(Damaged);
    }
    Ok(rows.into_iter().map(Option::unwrap).collect())
}

pub(crate) fn visit_projected(
    store: &dyn Store,
    collection: &Collection<'_>,
    seq: u64,
    mut command: u32,
    positions: &Locators,
    append: &mut dyn FnMut(PrimaryRecord) -> Result<(), OriginRefusal>,
) -> Result<(), OriginRefusal> {
    use OriginRefusal::Damaged;
    let h = &positions.index;
    if command == 2 {
        let mut count = [0];
        let mut lo = [0; 7];
        let mut hi = [0; 7];
        let limit = col_boundary::col_project_count(collection.id, h, &mut lo, &mut hi, &mut count)
            .unwrap() as usize;
        store
            .range(
                Range {
                    lo: Bound::Included(&lo),
                    hi: Bound::Excluded(&hi),
                    limit,
                    reverse: false,
                },
                &mut |_, _| col_boundary::col_project_seen(&mut count).unwrap(),
            )
            .map_err(store_reason)?;
        command = col_boundary::col_project_reply(h, command, count[0]).unwrap();
    }
    match command {
        5 => return Ok(()),
        3 => (),
        _ => return Err(Damaged),
    }
    let mut cursor = [0; 3];
    let mut keys = Vec::new();
    let mut values = Vec::new();
    let mut row = None;
    let mut ok = true;
    loop {
        command = col_boundary::col_project_next(h, &mut cursor, command, ok).unwrap();
        match command {
            6 => match primary_from_position(
                collection,
                &positions.data[cursor[1] as usize..cursor[2] as usize],
            ) {
                Ok(key) => keys.push(key),
                Err(_) => ok = false,
            },
            12 => {
                let borrowed: Vec<_> = keys.iter().map(Vec::as_slice).collect();
                values = store.get_many(&borrowed).map_err(store_reason)?;
                command = col_boundary::col_project_reply(h, 3, values.len() as u64).unwrap();
            }
            9 => {
                let i = cursor[0] as usize - 1;
                row = read_primary(collection, &keys[i], values[i].take())
                    .ok()
                    .flatten();
                ok = row.is_some();
            }
            10 => ok = check_primary(row.as_ref().unwrap(), seq).is_ok(),
            11 => append(row.take().unwrap())?,
            5 => return Ok(()),
            _ => return Err(Damaged),
        }
    }
}
