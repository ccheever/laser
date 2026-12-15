//! The style cascade: the body font and the named styles' link, the marks of the
//! boxes a body change visits, and a restyle from a box down what inherits.
use super::*;

impl LayoutSeam {
    /// A new body font restyles each root and what inherits from it, and each box whose
    /// size starts from a named style wherever it is mounted: below a container that
    /// inherits nothing from the body, its size is still the style's at that body. The
    /// boxes visited are the roots, the named boxes and what inherits a changed size from
    /// either, each a restyle visit: a tree of any size with one named box is one more
    /// visit than the tree without it.
    pub(crate) fn set_body(
        &mut self,
        roots: &[SlotId],
        body: BodyFont,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        if body == self.body {
            return Ok(());
        }
        j.before_body(self.body)?;
        self.body = body;
        if let Some(driver) = driver.as_deref_mut() {
            self.needs_flush |= driver.set_root_font(body)?;
        }
        self.clear_mount_memo();
        for &root in roots {
            self.restyle(root, j, driver)?;
        }
        if let Some(held) = &self.insets {
            for id in held.root_font_readers()? {
                if !roots.contains(&id) {
                    self.restyle(id, j, driver)?;
                }
            }
        }
        // The marked boxes are the link's to visit: a session without it has none.
        if let Some(visit) = self.named.as_deref().map(named::Held::restyle) {
            visit(self, roots, j, driver)?;
        }
        Ok(())
    }
    /// The session's column with the named styles' link it holds.
    pub(super) fn column(&self) -> named::FontColumn {
        named::FontColumn::held(self.column, self.named.as_deref())
    }
    /// Take the session's column and hold the named styles' link its links select: a
    /// session is linked once, as it is made.
    pub(crate) fn link(&mut self, column: named::FontColumn, styles: Option<named::NamedStyles>) {
        self.column = column.index() as u8;
        self.clear_mount_memo();
        if let Some(styles) = styles {
            self.named.get_or_insert_with(|| styles.hold());
        }
    }
    /// The named styles' link the session holds, which the literal parser asks.
    pub(crate) fn names(&self) -> Option<named::NamedStyles> {
        self.named.as_deref().map(named::Held::link)
    }
    /// Count a word of the set of named boxes read to find them.
    #[inline]
    pub(crate) fn count_named_read(&mut self) {
        #[cfg(debug_assertions)]
        {
            self.counters.named_reads += 1;
        }
    }
    /// Count a root-mask check while skipping roots already restyled on a body change.
    #[inline]
    pub(crate) fn count_named_root_check(&mut self) {
        #[cfg(debug_assertions)]
        {
            self.counters.named_root_checks += 1;
        }
    }
    /// Mark a box whose style starts from a named style, or no longer does, as a dependent
    /// of the body. The set is made and grows through the named styles' link, which a
    /// session that can mount such a box holds.
    pub(super) fn depends(
        &mut self,
        id: SlotId,
        was: bool,
        is: bool,
        j: &mut TxnJournal,
    ) -> Result<(), CoreFault> {
        if was == is {
            return Ok(());
        }
        let held = self.named.as_deref_mut();
        held.ok_or(CoreFault::InvalidPlan)?.mark(id.slot, is, j)
    }
    /// Mark a slot's box as named where it is not, and unmark it where it is: a mark and
    /// its undo are the one step.
    pub(crate) fn mark_named(&mut self, slot: u32) {
        if let Some(held) = self.named.as_deref_mut() {
            held.toggle(slot);
        }
    }
    pub(crate) fn restyle(
        &mut self,
        id: SlotId,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        self.restyle_from(id, None, j, driver)
    }
    pub(super) fn restyle_from(
        &mut self,
        id: SlotId,
        mut ready: Option<Shared>,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        self.clear_mount_memo();
        let mut next = Some(id);
        let mut todo: Vec<SlotId> = Vec::new();
        while let Some(id) = next.take().or_else(|| todo.pop()) {
            #[cfg(debug_assertions)]
            {
                self.counters.restyle_visits += 1;
            }
            let shared = ready.take();
            #[cfg(test)]
            if shared.is_none() {
                self.recomputed += 1;
            }
            let row = self.row(id)?;
            let kind = self.kind(id).ok_or(CoreFault::StaleSlot)?;
            let borrowed = shared.as_ref().map(Shared::get);
            let mut fresh = None;
            let new = match borrowed.as_deref() {
                Some(style) => style,
                None => fresh.insert(row.site.compute(
                    &row.state,
                    &row.inline,
                    self.k_link(id, kw::PARENT).and_then(|p| self.style(p)).as_deref(),
                    self.column(),
                    kind,
                    self.body,
                    &self.token_work,
                    self.insets.as_deref(),
                    self.border_grid,
                )?),
            };
            let (changes, was, relayout) = {
                let old = row.style.get();
                if new == &*old {
                    continue;
                }
                let relayout = !new.layout_equal(&old);
                (
                    new.inherited_changes(&old),
                    (old.inherits, old.named),
                    relayout,
                )
            };
            if changes != 0 {
                self.enqueue_readers(&row.subscribers, changes, &mut todo)?;
            }
            if let Some(insets) = &mut self.insets {
                let old = self.rows.get(id).ok_or(CoreFault::StaleSlot)?.style.get();
                insets.mark(id, Some(&old), Some(new), j)?;
            }
            self.subscribe(id, was.0, new.inherits, j)?;
            self.depends(id, was.1, new.named, j)?;
            drop(borrowed);
            let new = match shared {
                Some(style) => style,
                None => self.shared(fresh.unwrap(), None, j)?,
            };
            self.edit(id, j)?.style = new;
            if relayout {
                if let Some(d) = driver.as_mut() {
                    d.set_style(id, &self.row(id)?.style.get())?;
                }
                self.needs_flush = true;
            }
            self.sync_paragraph_runs(id, None, driver)?;
        }
        Ok(())
    }
    pub(super) fn apply_delta(
        k: &mut [u64],
        klog: &mut [u64],
        rows: &mut PagedColumn<LayoutRow>,
        j: &mut TxnJournal,
        delta: LayoutDelta,
    ) -> Result<(), CoreFault> {
        let Some(cur) = rows.get(delta.id) else {
            return Ok(());
        };
        let same = cur.interior == delta.interior;
        // A text's first line is published beside its box: a baseline that moves
        // inside a box whose own baseline is held at its height is a change.
        #[cfg(exact_typography)]
        let (typography, content) = (true, u64::from(points(delta.first_line).to_bits()));
        #[cfg(not(exact_typography))]
        let (typography, content) = (false, 0);
        let [turn, wm] = j.stamp().k_words();
        let r = delta.rect;
        let changed = core_k::core_layout_settle(
            k,
            klog,
            pack(delta.id),
            word(r.x),
            word(r.y),
            word(r.width),
            word(r.height),
            word(delta.baseline),
            delta.participates,
            same,
            typography,
            content,
            turn,
            wm,
        )
        .unwrap();
        forward(k, klog, j, rows)?;
        if changed != 0 && !same {
            j.before_layout(delta.id, rows)?;
            let r = rows
                .rows
                .get_mut(delta.id.slot)
                .and_then(Option::as_mut)
                .filter(|(g, _)| *g == delta.id.generation)
                .map(|(_, r)| r)
                .ok_or(CoreFault::StaleSlot)?;
            r.interior = delta.interior;
        }
        Ok(())
    }
}
