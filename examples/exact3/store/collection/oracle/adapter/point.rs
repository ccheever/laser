use crate::layout::{failure, reason};
use crate::storage::{invalid_status, spec, RecordLoan, RecordView};
use col_boundary as k;
pub(crate) struct PutEffect(u32);
impl PutEffect {
    pub(crate) fn add(self, c: &mut Counts) {
        let mut a = [
            c.inserted,
            c.edited,
            c.moved,
            c.identical,
            c.absent,
            c.removed,
        ];
        assert!(k::col_point_count(&mut a, self.0).unwrap());
        [
            c.inserted,
            c.edited,
            c.moved,
            c.identical,
            c.absent,
            c.removed,
        ] = a;
    }
}
pub(crate) struct Rows {
    index: Vec<u64>,
    values: Vec<Vec<u64>>,
}
impl Rows {
    pub(crate) fn new() -> Self {
        Self {
            index: vec![],
            values: vec![],
        }
    }
    fn slot(&mut self, key: &[u8]) -> u64 {
        loop {
            let result = k::col_rows_slot(&mut self.index, key).unwrap();
            if result != 0 {
                return result;
            }
            self.index
                .resize(64 + self.index.len() * 2 + key.len() / 8, 0);
        }
    }
}
impl Rows {
    fn fetch(
        &mut self,
        store: &impl Store,
        c: &Collection<'_>,
        key: &[u8],
        desc: &[u32],
        consume: bool,
    ) -> Result<(usize, Option<PrimaryRecord>), Refusal> {
        let request = self.slot(key);
        let i = (request / 2 - 1) as usize;
        if request & 1 != 0 {
            let (mut values, error) = match store.get_many(&[key]) {
                Ok(v) => (v, 0),
                Err(e) => (vec![], failure(e)),
            };
            let code = k::col_rows_reply(values.len() as u64, error).unwrap();
            if code != 0 {
                return Err(reason(code as u64));
            }
            let heap = crate::storage::checked_heap(desc, c, key, values.pop().unwrap(), None)?;
            self.values.push(heap.unwrap_or_default());
        }
        let heap = &mut self.values[i];
        let row = match k::col_row_load(heap, consume).unwrap() {
            0 => None,
            1 => Some(RecordView(heap).record()),
            2 => Some(RecordView(&std::mem::take(heap)).record()),
            _ => return Err(Refusal::DamagedStore),
        };
        Ok((i, row))
    }
}
pub(crate) fn gather(
    store: &impl Store,
    rows: &mut Rows,
    c: &Collection<'_>,
    key: &[u8],
) -> Result<Option<PrimaryRecord>, Refusal> {
    rows.fetch(store, c, key, &spec(c), false).map(|(_, row)| row)
}
pub(crate) fn locate(c: &Collection<'_>, row: &Row) -> Result<Position, Refusal> {
    let spec = spec(c);
    let mut meta = Vec::with_capacity(3 + row.fields.len() * 2);
    meta.extend([
        row.shape as u64,
        row.version as u64,
        row.fields.len() as u64,
    ]);
    for value in &row.fields {
        let (tag, bits) = match value {
            Value::Null => (0, 0),
            Value::Unsigned(v) => (1, *v),
            Value::Signed(v) => (2, *v as u64),
            Value::Number(v) => (3, v.to_bits()),
            Value::Boolean(v) => (4, *v as u64),
            Value::Text(v) => (5, v.len() as u64),
            Value::Bytes(v) => (6, v.len() as u64),
        };
        meta.extend([tag, bits])
    }
    let mut stack = [0; 256];
    let mut heap = Vec::new();
    let mut h = &mut stack[..];
    loop {
        match k::col_point_position(&spec, &meta, h).unwrap() {
            0 => {
                let at = h[5] as usize;
                let project = |list: u64| {
                    let p = list as usize;
                    (1..=h[p] as usize)
                        .map(|i| row.fields[h[h[p + i] as usize + 2] as usize].clone())
                        .collect()
                };
                return Ok(Position {
                    order: project(h[at]),
                    key: project(h[at + 1]),
                });
            }
            13 => {
                let next = h.len() * 2;
                heap.resize(next, 0);
                h = &mut heap;
            }
            n => return Err(position_error(invalid_status(n))),
        }
    }
}
fn refusal(e: Invalid, position: bool) -> Refusal {
    match k::col_point_error(
        matches!(e, Invalid::Length),
        matches!(e, Invalid::Number),
        position,
    )
    .unwrap()
    {
        4 => Refusal::WrongKey,
        5 => Refusal::WrongNumber,
        9 => Refusal::WrongShape,
        _ => unreachable!(),
    }
}
pub(crate) fn position_error(e: Invalid) -> Refusal {
    refusal(e, true)
}
fn row_error(e: Invalid) -> Refusal {
    refusal(e, false)
}

impl<'schema, 'row> Point<'schema, 'row> {
    pub(crate) fn remove(
        collection: &'schema Collection<'schema>,
        key: &[Value],
    ) -> Result<Self, Refusal> {
        Ok(Self {
            collection,
            key: primary_key(collection, key)?,
            put: None,
        })
    }
    pub(crate) fn put(
        collection: &'schema Collection<'schema>,
        row: &'row Row,
    ) -> Result<Self, Refusal> {
        let position = locate(collection, row)?;
        Ok(Self {
            collection,
            key: primary_key(collection, &position.key)?,
            put: Some((row, position)),
        })
    }
    pub(crate) fn apply(
        self,
        store: &impl Store,
        jobs: &Jobs,
        seq: u64,
        rows: &mut Rows,
        writes: &mut Writes,
        counts: &mut Counts,
    ) -> Result<Option<(Position, PutEffect)>, Refusal> {
        let Self {
            collection,
            key,
            put,
        } = self;
        // The descriptor loan is immutable across the lookup and the
        // replacement. Both K operations can use the same projection.
        let desc = spec(collection);
        let (slot, previous) = rows.fetch(store, collection, &key, &desc, true)?;
        let mut old_order = vec![];
        let mut old_generation = 0;
        let mut done = 0;
        loop {
            done = k::col_prior_read(previous.is_some(), done).unwrap();
            match done {
                0 => break,
                1 => {
                    let prior = previous.as_ref().unwrap();
                    old_order = order_key(collection, &prior.position, prior.generation)
                        .map_err(|_| Refusal::DamagedStore)?;
                }
                2 => {
                    old_generation = coverage::at_row(
                        store,
                        jobs,
                        collection,
                        &previous.as_ref().unwrap().position,
                    )?
                }
                _ => unreachable!(),
            }
        }
        let old = previous
            .as_ref()
            .map_or_else(RecordLoan::default, RecordLoan::primary);
        drop(previous);
        let new = put
            .as_ref()
            .map_or_else(RecordLoan::default, |(r, _)| RecordLoan::row(r));
        let mut h = vec![
            0;
            144 + 4 * desc.len()
                + 5 * (old.meta.len() + new.meta.len())
                + (old.bytes.len() + new.bytes.len()) / 8
                + key.len() / 4
        ];
        let request = loop {
            match k::col_point_open(
                &desc,
                &old.meta,
                &old.bytes,
                &new.meta,
                &new.bytes,
                old_generation,
                &mut h,
            )
            .unwrap()
            {
                0 if h[1] == 13 => h.resize(h.len() * 2, 0),
                0 => {
                    return Err(position_error(invalid_status(
                        u32::try_from(h[1]).expect("collection ABI range"),
                    )))
                }
                code => break code,
            }
        };
        drop((old, new));
        let (generation, order) = match request {
            1 => (0, vec![]),
            2 | 3 => {
                let position = &put.as_ref().unwrap().1;
                let gen = if request == 2 {
                    h[13]
                } else {
                    coverage::at_row(store, jobs, collection, position)?
                };
                (gen, order_key(collection, position, gen)?)
            }
            _ => unreachable!(),
        };
        let effect = k::col_point_apply(&mut h, &key, &old_order, &order, generation, seq).unwrap();
        if effect == 0 {
            return Err(if h[1] == 13 {
                Refusal::Full
            } else {
                row_error(invalid_status(
                    u32::try_from(h[1]).expect("collection ABI range"),
                ))
            });
        }
        loop {
            match k::col_point_step(&mut h).unwrap() {
                0 => break,
                1 => writes.delete(RecordView(&h).bytes(h[20] as usize))?,
                2 => writes.put(
                    RecordView(&h).bytes(h[20] as usize),
                    RecordView(&h).bytes(h[22] as usize),
                )?,
                3 => writes.delete(old_order.clone())?,
                4 => writes.put(order.clone(), vec![])?,
                5 => {
                    writes.delete(key.clone())?;
                }
                6 => {
                    let record = RecordView(&h).record();
                    let wire = record.encode(marker(collection)).map_err(row_error)?;
                    rows.values[slot] = crate::storage::checked_heap(
                        &desc,
                        collection,
                        &key,
                        Some(wire.clone()),
                        None,
                    )?
                    .unwrap();
                    writes.put(key.clone(), wire)?;
                }
                _ => unreachable!(),
            }
        }
        match effect {
            5 | 6 => {
                PutEffect(effect).add(counts);
                Ok(None)
            }
            1..=4 => Ok(Some((put.unwrap().1, PutEffect(effect)))),
            _ => unreachable!(),
        }
    }
}
