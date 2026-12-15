use super::change::starts;
use crate::coverage::projection;
use crate::storage::{spec, RecordLoan, RecordView};
use col_boundary as k;
impl<'a, 'schema, S: Store> Reader<'a, 'schema, S> {
    pub fn new(engine: &'a Engine<'schema, S>, demand: &'a Demand) -> Result<Self, Refusal> {
        if !k::col_reader_velocity(demand.velocity_rows_per_second.to_bits()).unwrap() {
            return Err(Refusal::WrongNumber);
        }
        let (collection, source) = engine.collection_source(demand.collection)?;
        let keys = SpanKeys::from_cuts(collection, &demand.prefix, (&Cut::Low, &Cut::High))?;
        if let Anchor::At(at) = &demand.anchor {
            if !k::col_reader_anchor(
                collection.id,
                at.identity.collection,
                super::change::equal(&at.identity.key, &at.position.key),
                starts(&at.position.order, &demand.prefix),
            )
            .unwrap()
            {
                return Err(Refusal::WrongKey);
            }
            primary_key(collection, &at.identity.key)?;
            projection(collection, &[], &[], Some(&at.position))?;
        }
        Ok(Self {
            engine,
            info: spec(collection),
            collection,
            prefix: &demand.prefix,
            cut_family: cut_prefix(collection.id, &keys.prefix),
            keys,
            source,
        })
    }
    pub fn locate(&self, at: &Located) -> Result<Option<LocatedRow>, Refusal> {
        let key = primary_key(self.collection, &at.identity.key)?;
        let Some(record) = self.engine.lookup_record(self.collection, &key)? else {
            return Ok(None);
        };
        if !k::col_reader_anchor(
            at.identity.collection,
            record.identity.collection,
            super::change::equal(&record.identity.key, &at.identity.key),
            starts(&record.position.order, self.prefix),
        )
        .unwrap()
        {
            return Ok(None);
        }
        let position = self.position(&record.position)?;
        Ok(Some((
            position,
            Arc::new(Held::new(key, record, &mut Default::default())?),
        )))
    }
    pub fn position(&self, p: &Position) -> Result<Vec<u8>, Refusal> {
        Ok(projection(self.collection, &[], &[], Some(p))?.lo)
    }
    pub fn cut(&self, cut: &Cut) -> Result<Vec<u8>, Refusal> {
        Ok(projection(self.collection, self.prefix, &[cut], None)
            .map_err(|_| Refusal::WrongKey)?
            .lo)
    }
    pub fn scan(&self, at: Vec<u8>, forward: bool, limit: usize) -> Result<Side, Refusal> {
        let id = self.collection.id;
        let keys = &self.keys;
        let mut h = [0; 12];
        let mut cursor = [0; 1024];
        let mut next = vec![];
        let mut data = vec![];
        let mut a = [0; 1024];
        let mut b = [0; 1024];
        let mut generation = 0;
        let mut loaded = false;
        if !k::col_scan_begin(
            &mut h,
            forward,
            u32::try_from(limit).map_err(|_| Refusal::WrongKey)?,
            &at,
            &mut cursor,
        )
        .unwrap()
        {
            return Err(Refusal::WrongKey);
        }
        let stop = loop {
            let step = k::col_scan_step(
                &mut h,
                &mut cursor,
                id,
                &keys.prefix,
                &keys.lo,
                &keys.hi,
                &next,
                loaded,
                generation,
                &mut a,
                &mut b,
            )
            .unwrap();
            let cut = &cursor[..h[5] as usize];
            let reverse = h[1] == 0;
            let lo = &a[..h[6] as usize];
            let hi = &b[..h[7] as usize];
            match step {
                0 => break Some(end(forward)),
                1 => {
                    let cover = at_encoded(
                        &self.engine.store,
                        &self.engine.jobs,
                        id,
                        &keys.prefix,
                        cut,
                        reverse,
                    )?;
                    generation = cover.generation;
                    loaded = cover.state() == Coverage::Loaded
                }
                2 => {
                    next = self.engine.jobs.near(
                        id,
                        &keys.prefix,
                        cut,
                        if forward { &keys.hi } else { &keys.lo },
                        forward,
                    )
                }
                3 => {
                    let mut failure = false;
                    self.engine
                        .store
                        .range(
                            Range {
                                lo: Bound::Excluded(lo),
                                hi: Bound::Excluded(hi),
                                reverse,
                                limit: h[8] as usize,
                            },
                            &mut |key, _| {
                                let n = k::col_scan_point(&h, key).unwrap() as usize;
                                if n == 0 {
                                    failure = true
                                } else {
                                    next = key[h[11] as usize..n].to_vec()
                                }
                                false
                            },
                        )
                        .map_err(store_refusal)?;
                    if failure {
                        return Err(Refusal::DamagedStore);
                    }
                }
                4 => visit_order(
                    &self.engine.store,
                    Range {
                        lo: Bound::Included(lo),
                        hi: Bound::Excluded(hi),
                        reverse,
                        limit: h[8] as usize,
                    },
                    |key| loop {
                        match k::col_scan_store(&mut h, &mut data, key).unwrap() {
                            2 => data.resize((data.len() * 2).max(128), 0),
                            1 => return Ok(()),
                            _ => return Err(Refusal::DamagedStore),
                        }
                    },
                )?,
                5 => break None,
                6 => {
                    let covered =
                        self.engine
                            .tickets
                            .borrow()
                            .covers(id, &keys.prefix, cut, forward);
                    let state = match k::col_scan_gap(covered).unwrap() {
                        2 => EdgeState::Loading,
                        _ => EdgeState::Hole,
                    };
                    break Some(Edge {
                        state,
                        cut: decode_cut(self.collection, self.prefix, cut)?,
                    });
                }
                _ => return Err(Refusal::DamagedStore),
            }
        };
        let mut positions = Vec::with_capacity(h[3] as usize);
        let mut item = [0; 3];
        while k::col_scan_emit(&mut h, &data, &mut item).unwrap() {
            positions.push((
                data[item[0] as usize..][..item[1] as usize].to_vec(),
                item[2],
            ))
        }
        Ok(Side {
            positions,
            stop,
            target: None,
        })
    }
    fn read_rows(&self, records: &[&[u8]]) -> Result<Vec<Option<Vec<u8>>>, Refusal> {
        let info = &self.info;
        let mut h = vec![0; 1024 + info.len() * 4];
        let mut field = [0; 1032];
        let mut keys = vec![];
        let mut state = [0; 3];
        let mut n = 0;
        loop {
            match k::col_reader_key(&mut state, records.len() as u64, n != 0).unwrap() {
                0 => return Ok(vec![]),
                1 => {
                    let key = records[state[0] as usize];
                    keys.push(key.to_vec());
                    n = k::col_notice_field(info, key, &mut h, &mut field).unwrap();
                }
                2 => keys.push(field[..n as usize].to_vec()),
                3 => break,
                _ => unreachable!(),
            }
        }
        let query: Vec<_> = keys.iter().map(Vec::as_slice).collect();
        let values = self.engine.store.get_many(&query).map_err(store_refusal)?;
        if !k::col_gather_size(
            u32::try_from(query.len()).map_err(|_| Refusal::DamagedStore)?,
            u32::try_from(values.len()).map_err(|_| Refusal::DamagedStore)?,
        )
        .unwrap()
        {
            return Err(Refusal::DamagedStore);
        }
        Ok(values)
    }
    fn complete(
        &self,
        lease: &Lease,
        key: &[u8],
        value: &[u8],
        fields: &[Option<Vec<u8>>],
    ) -> Result<Option<PrimaryRecord>, Refusal> {
        let info = &self.info;
        let field = fields.first().and_then(Option::as_deref);
        let mut old = RecordLoan::default();
        if k::col_reader_loan(!fields.is_empty(), field.is_some()).unwrap() {
            if let Some(p) = lease.view.keys.get(key) {
                let held = &lease.view.rows[p];
                let v = &held.value;
                old = RecordLoan::row(&v.row);
                old.meta.push(v.at.identity.collection as u64);
                old.values(&v.at.identity.key);
                old.values(&v.at.position.order);
                old.values(&v.at.position.key);
                old.meta
                    .extend([held.generation, 0, held.apart.len() as u64]);
                for s in &held.apart {
                    old.meta.extend([
                        s.slot as u64,
                        s.length as u64,
                        u64::from_be_bytes(s.hash[..8].try_into().unwrap()),
                        u64::from_be_bytes(s.hash[8..].try_into().unwrap()),
                    ])
                }
            }
        }
        let mut h = vec![
            0;
            256 + info.len() * 4
                + old.meta.len() * 4
                + (old.bytes.len() + value.len() + field.map_or(0, |f| f.len())) / 8
        ];
        loop {
            match k::col_patch_complete(
                info,
                value,
                field.unwrap_or_default(),
                field.is_some(),
                &old.meta,
                &old.bytes,
                &mut h,
            )
            .unwrap()
            {
                0 => return Ok(None),
                1 => return Ok(Some(RecordView(&h).record())),
                13 => h.resize(h.len() * 2, 0),
                _ => return Err(Refusal::DamagedStore),
            }
        }
    }
    pub fn patch(&self, lease: &Lease) -> Result<Rows, Refusal> {
        let mut rows = lease.view.rows.as_ref().clone();
        if lease.points.is_empty() {
            return Ok(rows);
        }
        let mut missing = vec![];
        let mut choices = vec![];
        let mut journal = vec![0; 2 + lease.points.len()];
        for (key, point) in lease.points.iter() {
            if let Some(p) = lease.view.keys.get(key) {
                rows.remove(p);
            }
            let record = match &point.body {
                Body::Ready(value, fields) => self.complete(lease, key, value, fields)?,
                _ => None,
            };
            let action =
                k::col_patch_choice(matches!(point.body, Body::Deleted), record.is_some()).unwrap();
            if k::col_patch_push(&mut journal, choices.len().try_into().unwrap(), action).unwrap()
                == 2
            {
                missing.push(key.as_slice())
            }
            choices.push((key, record))
        }
        let mut fetched = self.read_rows(&missing)?.into_iter();
        let low = self.cut(&lease.view.low.cut)?;
        let high = self.cut(&lease.view.high.cut)?;
        let mut buf = Default::default();
        loop {
            let action = k::col_patch_next(&mut journal).unwrap();
            if action == 0 {
                break;
            }
            let (key, ready) = &mut choices[journal[1] as usize - 1];
            let key = *key;
            let record = match action {
                2 => ready.take().unwrap(),
                3 => {
                    crate::storage::read_projected(&self.info, self.collection, key, &mut fetched)?
                        .ok_or(Refusal::DamagedStore)?
                }
                _ => unreachable!(),
            };
            if starts(&record.position.order, self.prefix) {
                let p = self.position(&record.position)?;
                if k::col_patch_inside(&low, &high, &p).unwrap() {
                    rows.insert(p, Arc::new(Held::new(key.clone(), record, &mut buf)?));
                }
            }
        }
        Ok(rows)
    }
    pub fn gather(
        &self,
        staged: impl Iterator<Item = (Vec<u8>, u64)>,
        mut rows: Rows,
    ) -> Result<Rows, Refusal> {
        let mut missing = vec![];
        for (pos, g) in staged {
            let held = rows.get(&pos);
            if k::col_gather_keep(held.is_some(), held.map_or(0, |r| r.generation), g).unwrap() {
                continue;
            }
            let key = crate::storage::projected_key(&self.info, &pos)?;
            missing.push((pos, g, key))
        }
        let mut values = self
            .read_rows(&missing.iter().map(|v| v.2.as_slice()).collect::<Vec<_>>())?
            .into_iter();
        let mut buf = Default::default();
        let count = missing.len() as u64;
        let mut index = [0];
        for (pos, g, key) in missing {
            let record =
                crate::storage::read_projected(&self.info, self.collection, &key, &mut values)?;
            if k::col_read_reply(count, &mut index, record.is_some()).unwrap() != 1 {
                return Err(Refusal::DamagedStore);
            }
            let record = record.unwrap();
            if !k::col_gather_check(
                g,
                record.generation,
                &pos,
                &self.position(&record.position)?,
            )
            .unwrap()
            {
                return Err(Refusal::DamagedStore);
            }
            rows.insert(pos, Arc::new(Held::new(key, record, &mut buf)?));
        }
        assert_eq!(k::col_read_reply(count, &mut index, false).unwrap(), 0);
        Ok(rows)
    }
}
