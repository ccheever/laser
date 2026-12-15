//! The box tree's edits: a mount, a move among siblings, an unmount and a text
//! change, each through K's links and the journal.
use super::*;

impl LayoutSeam {
    pub(super) fn mount(
        &mut self,
        id: SlotId,
        new: Unstyled,
        text_str: &str,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        let Unstyled {
            kind,
            text,
            site,
            parent,
            space,
        } = new;
        let (mut state, mut prev) = (SelectorState::default(), None);
        if let Some(p) = parent {
            self.row(p)?;
            let mut res = [0u64; 1];
            let code = self.kcall(j, |t, log, turn, wm| {
                u64::from(
                    core_k::core_layout_attach(t, log, pack(id), pack(p), kind as u64, turn, wm, &mut res)
                        .unwrap(),
                )
            })?;
            check(code as u32)?;
            prev = unpack(res[0]);
            if let Some(prev) = prev {
                let row = self.edit(prev, j)?;
                if row.site.last(&mut row.state, false)? {
                    self.restyle(prev, j, driver)?;
                }
            }
            site.last(&mut state, true)?;
        }
        #[cfg(debug_assertions)]
        {
            self.counters.restyle_visits += 1;
        }
        let inline = InlineStyle::default();
        let mount_key = self.insets.is_none().then(|| MountKey {
            site: site.ptr_key(),
            parent_style: parent
                .and_then(|p| self.rows.get(p))
                .map_or(0, |r| r.style.ptr_key()),
            kind,
            is_last: parent.is_some(),
        });
        let memo_hit = mount_key.and_then(|key| {
            let mut at = usize::from(self.last);
            for _ in 0..self.styles.len() {
                if at >= self.styles.len() {
                    at = 0;
                }
                if self.styles[at].memo == Some(key) {
                    self.last = at as u8;
                    return Some(self.styles[at].style.clone());
                }
                at += 1;
            }
            None
        });
        let (style, named, inherits) = if let Some(hit) = memo_hit {
            let (named, inherits) = {
                let s = hit.get();
                (s.named, s.inherits)
            };
            (hit, named, inherits)
        } else {
            let parent_style = parent.and_then(|p| self.style(p));
            let style = site.compute(
                &state,
                &inline,
                parent_style.as_deref(),
                self.column(),
                kind,
                self.body,
                &self.token_work,
                self.insets.as_deref(),
                self.border_grid,
            )?;
            let cacheable = mount_key.filter(|_| {
                !style.has_tokens() && parent_style.as_deref().is_none_or(|p| !p.has_tokens())
            });
            drop(parent_style);
            let (named, inherits) = (style.named, style.inherits);
            if let Some(insets) = &mut self.insets {
                insets.mark(id, None, Some(&style), j)?;
            }
            let style = self.shared(style, cacheable, j)?;
            (style, named, inherits)
        };
        let root_space = parent.is_none().then_some(space);
        if let Some(d) = driver.as_mut() {
            let style = style.get();
            while !d.mount(id, parent, kind, &style, text_str, root_space)? {}
        }
        self.log(id, j)?;
        self.depends(id, false, named, j)?;
        let row = LayoutRow {
            text,
            site,
            state,
            style,
            inline,
            subscribers: Default::default(),
            interior: None,
        };
        self.k_room(id.slot)?;
        let code = self.kcall(j, |t, log, turn, wm| {
            u64::from(
                core_k::core_layout_insert(
                    t,
                    log,
                    pack(id),
                    kind as u64,
                    parent.map_or(0, pack),
                    prev.map_or(0, pack),
                    word(space.width),
                    word(space.height),
                    turn,
                    wm,
                )
                .unwrap(),
            )
        })?;
        check(code as u32)?;
        self.rows.insert(id, row)?;
        self.subscribe(id, 0, inherits, j)?;
        self.sync_paragraph_runs(id, parent, driver)?;
        self.needs_flush = true;
        Ok(())
    }
    pub(crate) fn place_before(
        &mut self,
        id: SlotId,
        parent: SlotId,
        before: Option<SlotId>,
        _forward: Option<bool>,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        self.row(id)?;
        let mut res = [0u64; 4];
        let code = self.kcall(j, |t, log, turn, wm| {
            u64::from(
                core_k::core_layout_place(t, log, pack(id), pack(parent), before.map_or(0, pack), turn, wm, &mut res)
                    .unwrap(),
            )
        })?;
        check(code as u32)?;
        if res[0] == 0 {
            return Ok(());
        }
        let (was_last, last) = (unpack(res[1]), unpack(res[2]));
        if was_last != last {
            if let Some(l) = was_last {
                self.last(l, false, j, driver)?;
            }
            if let Some(l) = last {
                self.last(l, true, j, driver)?;
            }
        }
        if let Some(d) = driver.as_mut() {
            d.place_before(id, parent, unpack(res[3]))?;
        }
        self.sync_paragraph_runs(id, Some(parent), driver)?;
        self.needs_flush = true;
        Ok(())
    }
    /// The child-list half of an unmount, in K. The parent, the first child, and
    /// whether the previous sibling became the last.
    pub(super) fn detach(
        &mut self,
        id: SlotId,
        j: &mut TxnJournal,
    ) -> Result<(Option<SlotId>, Option<SlotId>, Option<SlotId>), CoreFault> {
        let mut res = [0u64; 6];
        let code = self.kcall(j, |t, log, turn, wm| {
            u64::from(core_k::core_layout_detach(t, log, pack(id), turn, wm, &mut res).unwrap())
        })?;
        check(code as u32)?;
        let last = if res[5] != 0 { unpack(res[2]) } else { None };
        Ok((unpack(res[1]), unpack(res[4]), last))
    }
    /// An unmounted box's child becomes a root. Its next sibling and its space.
    pub(super) fn orphan(
        &mut self,
        child: SlotId,
        j: &mut TxnJournal,
    ) -> Result<(Option<SlotId>, Constraints), CoreFault> {
        let mut res = [0u64; 3];
        let code = self.kcall(j, |t, log, turn, wm| {
            u64::from(core_k::core_layout_orphan(t, log, pack(child), turn, wm, &mut res).unwrap())
        })?;
        check(code as u32)?;
        Ok((
            unpack(res[0]),
            Constraints::new(res[1] as u32 as i32, res[2] as u32 as i32),
        ))
    }
    pub(super) fn k_remove(&mut self, id: SlotId, j: &mut TxnJournal) -> Result<(), CoreFault> {
        let code = self.kcall(j, |t, log, turn, wm| {
            u64::from(core_k::core_layout_remove(t, log, pack(id), turn, wm).unwrap())
        })?;
        check(code as u32)
    }
    pub(crate) fn unmount(
        &mut self,
        id: SlotId,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        let Some(row) = self.rows.get(id) else {
            return Ok(());
        };
        let (named, inherits) = {
            let style = row.style.get();
            if let Some(insets) = &mut self.insets {
                insets.mark(id, Some(&style), None, j)?;
            }
            (style.named, style.inherits)
        };
        self.clear_mount_memo();
        self.subscribe(id, inherits, 0, j)?;
        self.depends(id, named, false, j)?;
        let (parent, mut child, last) = self.detach(id, j)?;
        if let Some(prev) = last {
            self.last(prev, true, j, driver)?;
        }
        if let Some(d) = driver.as_mut() {
            while !d.unmount(id)? {}
        }
        while let Some(c) = child {
            let (next, space) = self.orphan(c, j)?;
            child = next;
            let row = self.edit(c, j)?;
            row.site.last(&mut row.state, false)?;
            if let Some(d) = driver.as_mut() {
                d.constrain_root(c, space)?;
            }
            self.restyle(c, j, driver)?;
        }
        self.log(id, j)?;
        self.k_remove(id, j)?;
        self.rows.remove(id);
        self.sync_paragraph_runs(id, parent, driver)?;
        self.needs_flush = true;
        Ok(())
    }
    pub(crate) fn current_text(&self, id: SlotId) -> Option<&Text> {
        let row = self.rows.get(id)?;
        self.kind(id)?.is_text().then_some(&row.text)
    }
    pub(crate) async fn unmount_async(
        &mut self,
        id: SlotId,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        let Some(row) = self.rows.get(id) else {
            return Ok(());
        };
        let (named, inherits) = {
            let style = row.style.get();
            (style.named, style.inherits)
        };
        self.clear_mount_memo();
        self.subscribe(id, inherits, 0, j)?;
        self.depends(id, named, false, j)?;
        let (parent, mut child, last) = self.detach(id, j)?;
        if let Some(prev) = last {
            self.last(prev, true, j, driver)?;
        }
        if let Some(d) = driver.as_mut() {
            while !d.unmount(id)? {
                crate::stepped::yield_checkpoint().await;
            }
        }
        let mut promoted = 0usize;
        while let Some(c) = child {
            if promoted != 0 && promoted % 4 == 0 {
                crate::stepped::yield_checkpoint().await;
            }
            promoted += 1;
            let (next, space) = self.orphan(c, j)?;
            child = next;
            let row = self.edit(c, j)?;
            row.site.last(&mut row.state, false)?;
            if let Some(d) = driver.as_mut() {
                d.constrain_root(c, space)?;
            }
            self.restyle(c, j, driver)?;
        }
        self.log(id, j)?;
        self.k_remove(id, j)?;
        self.rows.remove(id);
        self.sync_paragraph_runs(id, parent, driver)?;
        self.needs_flush = true;
        Ok(())
    }
    pub(crate) fn set_text(
        &mut self,
        id: SlotId,
        text: &Text,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        if self
            .rows
            .get(id)
            .is_some_and(|r| self.kind(id).is_some_and(LayoutKind::is_text) && r.text != *text)
        {
            self.edit(id, j)?.text = text.clone();
            if let Some(d) = driver.as_mut() {
                text.with_str(|s| {
                    while !d.set_text(id, s)? {}
                    Ok::<_, CoreFault>(())
                })?;
            }
            self.sync_paragraph_runs(id, None, driver)?;
            self.needs_flush = true;
        }
        Ok(())
    }
    pub(super) fn last(
        &mut self,
        id: SlotId,
        on: bool,
        j: &mut TxnJournal,
        driver: &mut Option<Box<dyn LayoutDriver>>,
    ) -> Result<(), CoreFault> {
        let row = self.edit(id, j)?;
        if row.site.last(&mut row.state, on)? {
            self.restyle(id, j, driver)?;
        }
        Ok(())
    }
}
