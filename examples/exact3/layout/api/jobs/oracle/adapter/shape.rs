use jobs_k::ffi as k;

fn ticket_words(t: ShapeTicket) -> [u64; 7] {
    [
        t.session,
        t.generation,
        t.job_id,
        t.node.index.into(),
        t.node.generation.into(),
        t.epoch.0,
        t.run_index.into(),
    ]
}
fn key(i: &ShapeInput) -> [u64; 12] {
    [
        i.paragraph.hash(),
        i.target.start as u64,
        i.target.end as u64,
        i.context.start as u64,
        i.context.end as u64,
        i.font.0.into(),
        i.font.size().to_bits().into(),
        i.features.0.into(),
        i.level.0.into(),
        i.script.0.into(),
        i.lang.0.into(),
        i.metric_revision,
    ]
}
fn edges(input: &ShapeInput) -> [u8; 4] {
    let bytes = input.paragraph.as_bytes();
    [
        input.target.start,
        input.target.end,
        input.context.start,
        input.context.end,
    ]
    .map(|i| bytes.get(i).copied().unwrap_or(0))
}
fn valid_request(input: &ShapeInput) -> bool {
    k::la_jobs_request_valid(&key(input), input.paragraph.len() as u64, &edges(input)).unwrap()
}
fn cache_window(text: &[u8]) -> &[u8] {
    let n = k::la_jobs_limit(1).unwrap() as usize + 1;
    &text[..text.len().min(n)]
}
fn check_chunk(input: &ShapeInput, run: &ShapedRun, start: usize, end: usize) -> bool {
    let mut buf = Vec::with_capacity((end - start) * 5);
    for g in &run.glyphs[start..end] {
        buf.extend([
            g.id,
            g.advance.to_bits(),
            g.x_offset.to_bits(),
            g.y_offset.to_bits(),
            g.cluster,
        ]);
    }
    let prev = start.checked_sub(1).map_or(0, |p| run.glyphs[p].cluster);
    k::la_jobs_validate(
        &key(input),
        &input.paragraph.as_bytes()[..input.paragraph.len().min(u32::MAX as usize)],
        input.paragraph.len() as u64,
        &edges(input),
        run.font.size().to_bits(),
        &buf,
        start == 0,
        prev,
    )
    .unwrap()
}
impl ShapeTables {
    fn standing(&self, hash: u64) -> Option<&ShapeParagraph> {
        let slot = k::la_jobs_standing(&self.keys, hash)
            .unwrap()
            .checked_sub(1)?;
        Some(&self.shapes[slot as usize].0.paragraph)
    }
    fn publish(&mut self, input: ShapeInput, run: Rc<ShapedRun>) {
        let Some(slot) = k::la_jobs_metric(&mut self.keys, &key(&input), true)
            .unwrap()
            .checked_sub(1)
        else {
            return;
        };
        let row = (Rc::new(input), run);
        match self.shapes.get_mut(slot as usize) {
            Some(old) => *old = row,
            None => {
                assert_eq!(self.shapes.len(), slot as usize);
                self.shapes.push(row);
            }
        }
    }
    fn lookup(&mut self, input: &ShapeInput) -> Option<&(Rc<ShapeInput>, Rc<ShapedRun>)> {
        let slot = k::la_jobs_metric(&mut self.keys, &key(input), false)
            .unwrap()
            .checked_sub(1)?;
        self.shapes.get(slot as usize)
    }
    fn ticket_slot(&mut self, t: ShapeTicket, issue: bool) -> Option<usize> {
        let words = ticket_words(t);
        let mut c = [0; 5];
        let mut row = [0; 8];
        let mut action = 0;
        loop {
            let cap = self.rows.len() as u64;
            action = k::la_jobs_pending(
                &mut self.directory,
                &mut c,
                cap,
                &words,
                &row,
                action,
                issue,
            )
            .unwrap();
            match action {
                0 => return None,
                1 => row[0] = self.buckets[c[0] as usize],
                2 | 5 => row = self.rows[c[2] as usize - 1],
                3 => {
                    let i = c[2] as usize - 1;
                    self.rows[i][..7].copy_from_slice(&words);
                    self.rows[i][7] = c[4];
                    self.buckets[c[0] as usize] = c[2];
                    return Some(i);
                }
                4 => {
                    let i = c[2] as usize - 1;
                    if c[1] == 0 {
                        self.buckets[c[0] as usize] = c[3]
                    } else {
                        self.rows[c[1] as usize - 1][7] = c[3]
                    }
                    self.rows[i][7] = c[4];
                    return Some(i);
                }
                6 => {
                    let size = usize::try_from(k::la_jobs_grow(cap).unwrap()).unwrap();
                    self.buckets = vec![0; size];
                    for (i, r) in self.rows.iter_mut().enumerate() {
                        let b = k::la_jobs_rehash(r, size as u64).unwrap() as usize;
                        r[7] = self.buckets[b];
                        self.buckets[b] = i as u64 + 1;
                    }
                    self.rows.resize(size, [0; 8]);
                    self.pending.resize_with(size, || None);
                    action = 0;
                }
                7 => panic!("duplicate run ticket"),
                _ => unreachable!(),
            }
        }
    }
    fn issue(&mut self, t: ShapeTicket, index: usize, input: ShapeInput) {
        let slot = self.ticket_slot(t, true).unwrap();
        assert!(self.pending[slot].replace((index, input)).is_none());
    }
}

fn check_all(input: &ShapeInput, run: &ShapedRun) -> bool {
    let mut start = 0usize;
    loop {
        let total = crate::job::job_count(run.glyphs.len());
        let end = k::la_jobs_glyph_end(crate::job::job_count(start), total).unwrap();
        let valid = check_chunk(input, run, start, end as usize);
        match k::la_jobs_shape_stage(end, total, valid).unwrap() {
            0 => return false,
            1 => start = end as usize,
            2 => return true,
            _ => unreachable!(),
        }
    }
}

fn settle(
    ticket: ShapeTicket,
    index: usize,
    input: &ShapeInput,
    reply: Result<ShapedRun, ShapeFailure>,
    valid: bool,
) -> Result<ShapedRun, ShapeFailure> {
    let code = match &reply {
        Ok(_) => 1 << 32,
        Err(failure) => (2 << 32) | *failure as u64,
    };
    let status = k::la_jobs_settle(
        &ticket_words(ticket), &key(input), input.paragraph.len() as u64, index as u64,
        reply.as_ref().map_or(0, |run| run.glyphs.len() as u64), code, valid,
    ).unwrap();
    match status {
        1 => Ok(reply.unwrap()),
        2 => Err(ShapeFailure::Unavailable),
        3 => Err(ShapeFailure::SessionClosed),
        4 => Err(ShapeFailure::InvalidReply),
        _ => panic!("invalid shape settlement"),
    }
}
