struct ParagraphRows(itemize_owner::paragraph::host::Session);

impl Drop for ParagraphRows {
    fn drop(&mut self) {
        let _ = self.0.abandon(0);
    }
}

impl ParagraphRows {
    fn new() -> Self {
        let mut rows = itemize_owner::paragraph::host::Session::new(1).unwrap();
        rows.create(0).unwrap();
        Self(rows)
    }

    async fn charge(&mut self, work: &mut crate::work::Work) {
        loop {
            let code = self.0.charge(0, work.steps, work.can_wait_for_shaping, 1).unwrap();
            assert!(code < 512);
            work.steps = (code & 255) as u8;
            if code < 256 { return; }
            crate::work::checkpoint().await;
        }
    }

    async fn gather<T>(&mut self, count: u32, work: &mut crate::work::Work) {
        let visits = self.0.visits(0, count, core::mem::size_of::<T>().try_into().unwrap()).unwrap();
        for _ in 0..visits { self.charge(work).await; }
    }

    async fn read(&mut self, flow: &Flow, bidi: Option<&Paragraph>, work: &mut crate::work::Work)
        -> (Vec<engine_k::TeItemizeCell>, usize)
    {
        let count = flow.cells.len();
        let mut scratch = crate::work::filled(work, [0u32; 4], count).await;
        let mut cells = Vec::with_capacity(count);
        let mut q = [0u32; 520];
        let class = |c: &exact_text_tables::BidiClass| *c as u32;
        for (i,c) in flow.cells.iter().enumerate() {
            let bytes = flow.source(i);
            let raw;
            let atomic: &[u32] = if let Some(a) = flow.atomic(i) {
                raw = [a.node.index, a.node.generation, a.width.raw() as u32,
                    a.height.raw() as u32, a.baseline.raw() as u32, i.try_into().unwrap(), a.out_of_flow as u32];
                &raw
            } else { &[] };
            let original = bidi.and_then(|b| b.original.get(i)).map_or(0, class);
            let resolved = bidi.and_then(|b| b.classes.get(i)).map_or(0, class);
            let level = bidi.and_then(|b| b.levels.get(i)).map_or(256, |x| u32::from(x.unwrap_or(255)));
            assert!(self.0.cell(0, c.byte().try_into().unwrap(), flow.byte(i+1).try_into().unwrap(),
                c.itemize_word(), bytes.start.try_into().unwrap(), bytes.end.try_into().unwrap(),
                flow.style(i).try_into().unwrap(), original, resolved, level, atomic).unwrap());
            let mut row = [0; 9];
            assert!(self.0.project(0,i.try_into().unwrap(),bidi.map_or(0,|b| b.base.into()),&mut row).unwrap());
            cells.push(engine_k::TeItemizeCell{byte:row[0], packed:row[1], level:row[2], style:row[3],script:0});
            loop {
                self.charge(work).await;
                match engine_k::te_script_step(&mut q,scratch.as_flattened_mut(),row[4],row[5]).unwrap() {
                    0=>continue, 1=>break, _=>panic!("script state")
                }
            }
        }
        for _ in 0..q[6] { self.charge(work).await; }
        assert!(engine_k::te_script_finish(&q,scratch.as_flattened_mut()).unwrap());
        for (cell, row) in cells.iter_mut().zip(scratch) { cell.script=row[0]; }
        (cells,q[2] as usize)
    }
}

#[cfg(test)]
async fn scripts(flow:&Flow,work:&mut crate::work::Work)->(Vec<Script>,usize){
    const TAGS:&[Script]=&[VALUES];
    let (cells,through)=ParagraphRows::new().read(flow,None,work).await;
    (cells.into_iter().map(|c|TAGS[c.script as usize]).collect(),through)
}
