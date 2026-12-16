impl TxnJournal {
    pub(crate) fn begin(&mut self, turn: DedupStamp) {
        assert!(core_k::core_journal_begin(&mut self.k, turn.0).unwrap());
    }
    pub(crate) fn stamp(&self) -> TouchStamp {
        TouchStamp::from_k3([self.k[0], self.k[1], self.k[2]])
    }
    /// K writes the record of an inverse into the log and moves the mark it
    /// displaces: the journal's own, the column's given, or the one carried.
    fn note(
        k: &mut [u32; 9],
        records: &mut Vec<KRecord>,
        images: &mut Vec<Image>,
        undo: Undo,
        column: Option<&mut TouchStamp>,
        image: Option<u32>,
    ) {
        let (tag, key, word, carried, preimage) = split(undo);
        let mut mark = column.as_deref().copied().unwrap_or(carried).k3();
        let mut record = [0; 7];
        let image = image.unwrap_or(word);
        assert!(core_k::core_journal_note(k, &mut mark, tag, key, image, &mut record).unwrap());
        if let Some(column) = column {
            *column = TouchStamp::from_k3(mark);
        }
        records.push(record);
        images.push(preimage);
    }
    /// Room for n more records and their preimages.
    fn reserve(records: &mut Vec<KRecord>, images: &mut Vec<Image>, n: usize) -> Result<(), CoreFault> {
        records.try_reserve(n)?;
        images.try_reserve(n)?;
        Ok(())
    }
    /// Whether K finds this the tag's first touch within the stamp.
    fn first_touch(&self, tag: u32) -> bool {
        core_k::core_journal_first_touch(&self.k, &NO_MARK.k3(), tag).unwrap()
    }
    pub(crate) fn before_cell(
        &mut self,
        id: CellId,
        old: CellState,
        previous: TouchStamp,
    ) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.cells.try_reserve(1)?;
        self.cells.push(old);
        self.record(Undo::Demand(id, previous));
        Ok(())
    }
    pub(crate) fn reserve_one(&mut self) -> Result<(), CoreFault> {
        Self::reserve(&mut self.records, &mut self.images, 1)
    }
    pub(crate) fn record(&mut self, undo: Undo) {
        Self::note(&mut self.k, &mut self.records, &mut self.images, undo, None, None);
    }
    pub(crate) fn before_heads(&mut self, old: Heads) -> Result<(), CoreFault> {
        if self.first_touch(k_tags::HEADS) {
            self.reserve_one()?;
            self.record(Undo::Heads(old, NO_MARK));
        }
        Ok(())
    }
    // A caller can inspect a refused turn before replay. Its partially edited
    // order is no longer readable; the retained collection is.
    pub(crate) fn original_keyed(&self) -> Option<&crate::keyed::Collections> {
        self.records.iter().zip(&self.images).find_map(|(k, image)| match (k[0], image) {
            (k_tags::KEYED, Image::Keyed(original)) => Some(original),
            _ => None,
        })
    }
    pub(crate) fn before_keyed(
        &mut self,
        old: &crate::keyed::Collections,
    ) -> Result<(), CoreFault> {
        if self.first_touch(k_tags::KEYED) {
            self.reserve_one()?;
            self.record(Undo::Keyed(old.clone(), NO_MARK));
        }
        Ok(())
    }
    /// The entry a removal takes out of the index of text bindings.
    pub(crate) fn binding_removed(
        &mut self,
        key: u64,
        entry: Vec<CellId>,
    ) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.record(Undo::Binding(key, entry));
        Ok(())
    }
    /// The slot's mark in a writer's column when K finds this its first touch.
    fn first<'m>(
        k: &[u32; 9],
        marks: &'m mut Pages<TouchStamp>,
        slot: u32,
        tag: u32,
    ) -> Result<Option<&'m mut TouchStamp>, CoreFault> {
        marks.ensure(slot)?;
        let mark = marks.get_mut(slot).ok_or(CoreFault::OutOfBounds)?;
        let first = core_k::core_journal_first_touch(k, &mark.k3(), tag).unwrap();
        Ok(first.then_some(mark))
    }
    pub(crate) fn before_meta(&mut self, slot: u32, old: Meta) -> Result<(), CoreFault> {
        if let Some(mark) = Self::first(&self.k, &mut self.meta_marks, slot, k_tags::META)? {
            Self::reserve(&mut self.records, &mut self.images, 1)?;
            let undo = Undo::Meta(slot, old, *mark);
            Self::note(&mut self.k, &mut self.records, &mut self.images, undo, Some(mark), None);
        }
        Ok(())
    }
    #[cfg(test)]
    fn retain_records(&mut self, keep: impl Fn(u32) -> bool) {
        let kept: Vec<bool> = self.records.iter().map(|r| keep(r[0])).collect();
        let mut at = kept.iter();
        self.records.retain(|_| *at.next().unwrap());
        let mut at = kept.iter();
        self.images.retain(|_| *at.next().unwrap());
    }
    #[cfg(test)]
    pub(crate) fn drop_layout_records(&mut self) {
        self.retain_records(|tag| !matches!(tag, k_tags::LAYOUT | k_tags::LAYOUT_PAGE));
    }
    #[cfg(test)]
    pub(crate) fn drop_style_records(&mut self) {
        self.retain_records(|tag| tag != k_tags::STYLE);
    }
    pub(crate) fn before_body(&mut self, old: crate::style_ir::BodyFont) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.record(Undo::Body(old));
        Ok(())
    }
    pub(crate) fn before_insets(&mut self, values: [i32; 4]) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.record(Undo::Insets(values));
        Ok(())
    }
    pub(crate) fn before_layout_env(
        &mut self,
        env: crate::layout_seam::LayoutEnv,
    ) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.record(Undo::LayoutEnv(Box::new(env)));
        Ok(())
    }
    pub(crate) fn before_font_viewport(&mut self, old: [f32; 2]) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.record(Undo::FontViewport(old));
        Ok(())
    }
    pub(crate) fn before_inset_reader(
        &mut self,
        id: SlotId,
        before: u8,
        after: u8,
    ) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.record(Undo::InsetReader(id, before, after));
        Ok(())
    }
    /// Before the box in `slot` is marked as named or unmarked.
    pub(crate) fn before_named(&mut self, slot: u32) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.record(Undo::Named(slot));
        Ok(())
    }
    pub(crate) fn node_touched(&self, slot: u32) -> bool {
        self.node_marks
            .get(slot)
            .is_some_and(|m| core_k::core_journal_touched(&self.k, &m.k3()).unwrap())
    }
    pub(crate) fn before_layout(
        &mut self,
        id: SlotId,
        rows: &mut PagedColumn<LayoutRow>,
    ) -> Result<(), CoreFault> {
        let slot = id.slot;
        let Some(mark) = Self::first(&self.k, &mut self.layout_marks, slot, k_tags::LAYOUT)? else {
            return Ok(());
        };
        Self::reserve(&mut self.records, &mut self.images, 2)?;
        self.layout_rows.try_reserve(1)?;
        if rows.rows.get(slot).is_none() {
            rows.rows.ensure(slot)?;
            let page = Undo::LayoutPage(slot);
            Self::note(&mut self.k, &mut self.records, &mut self.images, page, None, None);
        }
        // Each list has its room reserved before an element is written into it.
        let stood = match rows.rows.get(slot).and_then(Option::as_ref) {
            Some((generation, row)) => {
                self.layout_preimages.reserve_one()?;
                let preimage = (*generation, row.try_copy()?);
                self.layout_preimages.push(preimage);
                true
            }
            None => false,
        };
        self.layout_rows.extend(Some((id, stood)));
        let undo = Undo::Layout(slot, *mark);
        let stood = Some(u32::from(stood));
        Self::note(&mut self.k, &mut self.records, &mut self.images, undo, Some(mark), stood);
        Ok(())
    }
    pub(crate) fn layout_touched(&self, mark: Watermark) -> impl Iterator<Item = &SlotId> {
        self.layout_rows[mark.layout_rows..]
            .iter()
            .map(|(id, _)| id)
    }
    pub(crate) fn layout_rows_len(&self) -> usize {
        self.layout_rows.len()
    }
    pub(crate) fn layout_row_id(&self, index: usize) -> SlotId {
        self.layout_rows[index].0
    }
    pub(crate) fn records_len(&self) -> usize {
        self.records.len()
    }
    /// The newest inverse, as K's words name it, taken without replay.
    pub(crate) fn pop_record(&mut self) -> Option<Undo> {
        let k = self.records.pop()?;
        rebuild(k[0], &k, self.images.pop()?).ok()
    }
    pub(crate) fn before_node(
        &mut self,
        slot: u32,
        nodes: &mut PagedColumn<(Text, crate::scene_delta::Properties)>,
    ) -> Result<bool, CoreFault> {
        let Some(mark) = Self::first(&self.k, &mut self.node_marks, slot, k_tags::NODE)? else {
            return Ok(false);
        };
        let needs_page = nodes.rows.get(slot).is_none();
        Self::reserve(&mut self.records, &mut self.images, 1 + usize::from(needs_page))?;
        if needs_page {
            nodes.rows.ensure(slot)?;
            let page = Undo::NodePage(slot);
            Self::note(&mut self.k, &mut self.records, &mut self.images, page, None, None);
        }
        let undo = Undo::Node(slot, nodes.rows.get(slot).cloned().flatten(), *mark);
        Self::note(&mut self.k, &mut self.records, &mut self.images, undo, Some(mark), None);
        Ok(true)
    }
    pub(crate) fn replay(
        &mut self,
        start: usize,
        session: &mut crate::CoreSession,
    ) -> Result<u64, CoreFault> {
        let mut total = 0;
        loop {
            let (done, count) = self.replay_step(start, session, usize::MAX)?;
            total += count;
            if done {
                return Ok(total);
            }
        }
    }
    /// K takes each record newest first: it restores the journal's own marks
    /// and hands back a column's or carried mark, and its tag says which
    /// writer undoes the change.
    pub(crate) fn replay_step(
        &mut self,
        start: usize,
        session: &mut crate::CoreSession,
        limit: usize,
    ) -> Result<(bool, u64), CoreFault> {
        let len = self.records.len();
        let work = core_k::core_journal_work(len as u64, start as u64, limit as u64).unwrap();
        if work == u64::MAX {
            return Err(CoreFault::OutOfBounds);
        }
        let mut replayed = 0usize;
        while replayed < work as usize {
            let k = self.records.pop().ok_or(CoreFault::InvalidPlan)?;
            let image = self.images.pop().ok_or(CoreFault::InvalidPlan)?;
            replayed += 1;
            let mut mark = [0; 3];
            let tag = core_k::core_journal_undo(&mut self.k, &k, &mut mark).unwrap();
            let previous = TouchStamp::from_k3(mark);
            match rebuild(tag, &k, image)? {
                Undo::Ticket(old) => session.door.restore(old)?,
                Undo::Layout(slot, _) => {
                    self.layout_rows.pop().ok_or(CoreFault::InvalidPlan)?;
                    let old = match k[3] != 0 {
                        true => Some(self.layout_preimages.pop().ok_or(CoreFault::InvalidPlan)?),
                        false => None,
                    };
                    session.layout.rollback_row(slot, old)?;
                    *self
                        .layout_marks
                        .get_mut(slot)
                        .ok_or(CoreFault::OutOfBounds)? = previous;
                }
                Undo::LayoutPage(slot) => session.layout.rollback_page(slot)?,
                Undo::Body(old) => session.layout.body = old,
                Undo::Insets(old) => session.layout.restore_insets(old),
                Undo::FontViewport(old) => session.layout.restore_font_viewport(old),
                Undo::LayoutEnv(old) => session.layout.restore_layout_env(*old),
                Undo::InsetReader(id, before, after) => {
                    session.layout.restore_inset_reader(id, before, after)
                }
                Undo::Named(slot) => session.layout.mark_named(slot),
                Undo::Style(at, replaced) => session.layout.rollback_style(at, replaced),
                Undo::Demand(id, _) => session.demand.restore(
                    id,
                    self.cells.pop().ok_or(CoreFault::InvalidPlan)?,
                    previous,
                )?,
                Undo::Keyed(old, _) => session.keyed = old,
                Undo::Binding(key, entry) => session.text_bindings.put(key, entry),
                Undo::Heads(h, _) => session.arena.heads = h,
                Undo::MetaPage(slot) => session.arena.rows.discard_page(slot)?,
                Undo::Meta(slot, old, _) => {
                    *session
                        .arena
                        .rows
                        .get_mut(slot)
                        .ok_or(CoreFault::OutOfBounds)? = old;
                    *self
                        .meta_marks
                        .get_mut(slot)
                        .ok_or(CoreFault::OutOfBounds)? = previous;
                }
                Undo::NodePage(slot) => session.nodes.rows.discard_page(slot)?,
                Undo::Node(slot, old, _) => {
                    *session
                        .nodes
                        .rows
                        .get_mut(slot)
                        .ok_or(CoreFault::OutOfBounds)? = old;
                    *self
                        .node_marks
                        .get_mut(slot)
                        .ok_or(CoreFault::OutOfBounds)? = previous;
                }
            }
        }
        #[cfg(debug_assertions)]
        let count = replayed as u64;
        #[cfg(not(debug_assertions))]
        let count = 0;
        let done = core_k::core_journal_work(self.records.len() as u64, start as u64, 1).unwrap() == 0;
        Ok((done, count))
    }
}
