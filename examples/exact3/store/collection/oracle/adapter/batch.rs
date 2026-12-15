use crate::storage::{spec, RecordLoan};
use col_boundary as k;
impl<'a, S: Store> Apply<'a, S> {
    pub(crate) fn stage(
        schema: &'a Descriptor<'a>,
        store: &'a S,
        jobs: &'a Jobs,
        tickets: &'a Tickets,
        grant: u64,
        input: &Batch,
        writes: &mut Writes,
    ) -> Result<Self, Refusal> {
        let mut stage = Self {
            store,
            jobs,
            tickets,
            ticket_edits: Default::default(),
            marks: Default::default(),
            counts: Default::default(),
            has_hole: false,
            puts: vec![],
            effects: vec![],
            rows: Rows::new(),
        };
        let mut spec = [0u32; 256];
        let mut n = 0;
        crate::storage::emit_spec(schema.collections, schema.sources, |word| {
            if let Some(x) = spec.get_mut(n) {
                *x = word
            }
            n += 1
        });
        let extra;
        let mut heap;
        let mut stack = [0u64; 1088];
        let (words, h) = if n <= spec.len() {
            (&spec[..n], &mut stack[..])
        } else {
            extra = crate::storage::catalog(schema.collections, schema.sources);
            heap = vec![0; 64 + 4 * n];
            (&extra[..], &mut heap[..])
        };
        assert!(k::col_apply_begin(words, h).unwrap());
        let mut cursor = [0];
        let mut code = 0;
        let mut step = 0;
        let mut point = None;
        let mut span = None;
        loop {
            step = k::col_delta_step(&mut cursor, input.deltas.len() as u64, code, step).unwrap();
            if step == 0 {
                break;
            }
            let d = &input.deltas[cursor[0] as usize];
            if step == 1 {
                writes.visit()?;
                let (tag, source, id, hole) = match &d.edit {
                    DeltaEdit::Put(_) => (1, 0, 0, false),
                    DeltaEdit::Remove(_) => (2, 0, 0, false),
                    DeltaEdit::Mark(m) => (3, 0, 0, m.coverage == Coverage::Hole),
                    DeltaEdit::Replace(p) => (4, p.ticket.source, p.ticket.collection, false),
                };
                code = k::col_apply_delta(h, input.source, d.collection, tag, source, id, hole)
                    .unwrap();
                if code == 8 {
                    return Err(Refusal::WrongCollection);
                }
                if code == 9 {
                    return Err(Refusal::WrongPage);
                }
                continue;
            }
            let c = &schema.collections[h[6] as usize];
            match (step, &d.edit) {
                (2, DeltaEdit::Put(row)) => {
                    writes.row_payload(row)?;
                    point = Some(Point::put(c, row)?)
                }
                (3, DeltaEdit::Remove(key)) => point = Some(Point::remove(c, key)?),
                (4, _) => stage.ticket_edits.record(
                    tickets,
                    d.collection,
                    point.as_ref().unwrap().key.clone(),
                    input.seq,
                ),
                (5, _) => stage.point(point.take().unwrap(), input.seq, writes)?,
                (6, DeltaEdit::Mark(mark)) => span = Some(SpanKeys::new(c, &mark.span)?),
                (7, _) => stage.ticket_edits.retire(d.collection, span.as_ref()),
                (8, _) => stage.ticket_edits.retire(d.collection, None),
                (9, DeltaEdit::Mark(mark)) => stage.marks.stage(
                    store,
                    jobs,
                    c,
                    span.take().unwrap(),
                    mark.coverage.clone(),
                    None,
                    writes,
                )?,
                (10, DeltaEdit::Replace(page)) => {
                    stage.ticket_edits.validate(tickets, grant, &page.ticket)?
                }
                (11, DeltaEdit::Replace(page)) => stage.replace(c, page, writes)?,
                _ => unreachable!(),
            }
        }
        stage.has_hole = h[7] != 0;
        let mut check = None;
        loop {
            let code = k::col_apply_drain(
                &mut stage.effects,
                stage.has_hole,
                check.is_some(),
                check.take().unwrap_or(false),
            )
            .unwrap();
            match code {
                0 => break,
                5 => {
                    let (c, pos) = &stage.puts[stage.effects[2] as usize];
                    check = Some(stage.marks.hides(c, pos))
                }
                6 => (),
                n => PutEffect(n).add(&mut stage.counts),
            }
        }
        stage.puts.clear();
        Ok(stage)
    }
    fn point(
        &mut self,
        point: Point<'a, '_>,
        stamp: u64,
        writes: &mut Writes,
    ) -> Result<(), Refusal> {
        let c = point.collection;
        if let Some((pos, effect)) = point.apply(
            self.store,
            self.jobs,
            stamp,
            &mut self.rows,
            writes,
            &mut self.counts,
        )? {
            while !k::col_apply_push(&mut self.effects, effect.0).unwrap() {
                self.effects.resize((self.effects.len() * 2).max(8), 0)
            }
            self.puts.push((c, pos));
        }
        Ok(())
    }
    fn replace(
        &mut self,
        collection: &'a Collection<'a>,
        page: &Page,
        writes: &mut Writes,
    ) -> Result<(), Refusal> {
        let ticket = &page.ticket;
        let span = SpanKeys::new(collection, &ticket.span)?;
        let mut runs = vec![];
        let mut supplied = Supplied::new(page.rows.len());
        let capture = ticket.captured_seq;
        let info = spec(collection);
        let mut slot = [0];
        let mut done = 0;
        loop {
            done = k::col_replace_step(&mut slot, page.rows.len() as u64, runs.len() as u64, done)
                .unwrap();
            let i = slot[0] as usize;
            match done {
                0 => break,
                1 => self.ticket_edits.retire(collection.id, Some(&span)),
                2 => self.marks.stage(
                    self.store,
                    self.jobs,
                    collection,
                    span.clone(),
                    Coverage::Loaded,
                    Some(&mut runs),
                    writes,
                )?,
                3 => {
                    let row = &page.rows[i];
                    writes.visit()?;
                    let point = Point::put(collection, row)?;
                    let p = &point.put.as_ref().unwrap().1;
                    let mut input = RecordLoan::default();
                    input.values(&p.order);
                    input.values(&p.key);
                    input.values(&ticket.span.prefix);
                    let unique = supplied.add(&point.key);
                    let mut dst = [0; 1024];
                    let mut h =
                        vec![
                            0;
                            1024 + info.len() * 4 + input.meta.len() * 4 + input.bytes.len() / 8
                        ];
                    loop {
                        match k::col_page_offer(
                            &info,
                            &input.meta,
                            &input.bytes,
                            &span.lo,
                            &span.hi,
                            unique,
                            &mut h,
                            &mut dst,
                        )
                        .unwrap()
                        {
                            0 => break,
                            4 => return Err(Refusal::WrongKey),
                            13 => h.resize(h.len() * 2, 0),
                            _ => return Err(Refusal::WrongPage),
                        }
                    }
                    let old = point::gather(self.store, &mut self.rows, collection, &point.key)?;
                    let mut phase = k::col_page_protect(
                        0,
                        old.is_some(),
                        old.as_ref().map_or(0, |v| v.stamp),
                        capture,
                        0,
                        0,
                        false,
                    )
                    .unwrap();
                    if phase == 1 {
                        let r = old.as_ref().unwrap();
                        let live =
                            coverage::at_row(self.store, self.jobs, collection, &r.position)?;
                        phase = k::col_page_protect(
                            1,
                            true,
                            r.stamp,
                            capture,
                            r.generation,
                            live,
                            false,
                        )
                        .unwrap()
                    }
                    if phase == 2 {
                        let protected = self.ticket_edits.protected(
                            self.tickets,
                            collection.id,
                            &point.key,
                            capture,
                        );
                        phase = k::col_page_protect(2, false, 0, capture, 0, 0, protected).unwrap()
                    }
                    if phase == 4 {
                        writes.row_payload(row)?;
                        self.point(point, capture, writes)?
                    }
                }
                4 => {
                    let (lo, generation) = &runs[i];
                    let hi = runs.get(i + 1).map_or(&span.hi, |(cut, _)| cut);
                    let mut lower = vec![0; 19 + span.prefix.len() + lo.len()];
                    let mut upper = vec![0; 19 + span.prefix.len() + hi.len()];
                    let n = k::col_run_bounds(
                        collection.id,
                        *generation,
                        &span.prefix,
                        lo,
                        hi,
                        &mut lower,
                        &mut upper,
                    )
                    .unwrap();
                    assert_ne!(n, 0);
                    let prefix = &lower[..n as usize];
                    let bounds = (
                        Bound::Included(lower.as_slice()),
                        Bound::Excluded(upper.as_slice()),
                    );
                    let staged = writes.orders(bounds);
                    let store = self.store;
                    let mut omit = |order: &[u8]| {
                        writes.visit()?;
                        if !k::col_page_strip(order, prefix).unwrap() {
                            return Err(Refusal::DamagedStore);
                        }
                        let key = primary_from_position(collection, &order[prefix.len()..])?;
                        if supplied.contains(&key) {
                            return Ok(());
                        }
                        if let Some(row) =
                            point::gather(self.store, &mut self.rows, collection, &key)?
                        {
                            let current = order_key(collection, &row.position, row.generation)
                                .map_err(|_| Refusal::DamagedStore)?;
                            if k::col_omit(order, &current, row.stamp, capture).unwrap() {
                                self.ticket_edits.record(
                                    self.tickets,
                                    collection.id,
                                    key.clone(),
                                    capture,
                                );
                                self.point(
                                    Point {
                                        collection,
                                        key,
                                        put: None,
                                    },
                                    capture,
                                    writes,
                                )?
                            }
                        }
                        Ok(())
                    };
                    visit_order(
                        store,
                        Range {
                            lo: bounds.0,
                            hi: bounds.1,
                            limit: usize::MAX,
                            reverse: false,
                        },
                        &mut omit,
                    )?;
                    for order in staged {
                        omit(&order)?
                    }
                }
                _ => unreachable!(),
            }
        }
        Ok(())
    }
}
