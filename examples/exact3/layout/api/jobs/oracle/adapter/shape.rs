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
        input.paragraph.as_bytes(),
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
    fn issue(&mut self, t: ShapeTicket, index: usize, input: ShapeInput) {
        let words = ticket_words(t);
        loop {
            let slot = k::la_jobs_pending(
                &mut self.directory,
                &words,
                crate::job::job_count(index),
                true,
            )
            .unwrap();
            assert!(slot != u32::MAX, "duplicate run ticket");
            if let Some(i) = slot.checked_sub(1) {
                assert!(self.pending[i as usize].replace((index, input)).is_none());
                break;
            }
            assert_eq!(
                self.directory[2] as usize,
                self.pending.len(),
                "duplicate ticket"
            );
            let cap = k::la_jobs_grow(crate::job::job_count(self.pending.len())).unwrap() as usize;
            assert_ne!(cap, 0, "shape directory exhausted");
            self.directory.resize(3 + 9 * cap, 0);
            self.pending.resize_with(cap, || None);
            k::la_jobs_rehash(&mut self.directory).unwrap();
        }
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
