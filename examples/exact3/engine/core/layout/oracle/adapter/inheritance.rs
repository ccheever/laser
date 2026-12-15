//! A child subscribes once, under the exact set of inputs it inherits. Every
//! member of a selected list consumes the change, even if several inputs changed.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Subscribers(Vec<(u16, SlotId)>);
impl Subscribers {
    pub(super) fn try_copy(&self) -> Result<Self, CoreFault> {
        let mut heads = Vec::new();
        heads.try_reserve_exact(self.0.len())?;
        heads.extend_from_slice(&self.0);
        Ok(Self(heads))
    }
    fn head(&self, mask: u16) -> Option<SlotId> {
        self.0
            .binary_search_by_key(&mask, |r| r.0)
            .ok()
            .map(|i| self.0[i].1)
    }
    fn set(&mut self, mask: u16, head: Option<SlotId>) -> Result<(), CoreFault> {
        match (self.0.binary_search_by_key(&mask, |r| r.0), head) {
            (Ok(i), Some(id)) => self.0[i].1 = id,
            (Ok(i), None) => {
                self.0.remove(i);
            }
            (Err(i), Some(id)) => {
                self.0.try_reserve(1)?;
                self.0.insert(i, (mask, id));
            }
            (Err(_), None) => {}
        }
        Ok(())
    }
}
impl LayoutSeam {
    pub(super) fn subscribe(
        &mut self,
        id: SlotId,
        old: u16,
        new: u16,
        j: &mut TxnJournal,
    ) -> Result<(), CoreFault> {
        if old == new {
            return Ok(());
        }
        self.row(id)?;
        let Some(parent) = self.k_link(id, kw::PARENT) else {
            return Ok(());
        };
        if old != 0 {
            let mut res = [0u64; 2];
            let code = self.kcall(j, |t, log, turn, wm| {
                u64::from(core_k::core_layout_unchain(t, log, pack(id), turn, wm, &mut res).unwrap())
            })?;
            check(code as u32)?;
            if res[0] != 0 {
                self.edit(parent, j)?.subscribers.set(old, unpack(res[1]))?;
            }
        }
        let head = if new == 0 {
            None
        } else {
            let head = self.row(parent)?.subscribers.head(new);
            self.edit(parent, j)?.subscribers.set(new, Some(id))?;
            head
        };
        let code = self.kcall(j, |t, log, turn, wm| {
            u64::from(core_k::core_layout_chain(t, log, pack(id), head.map_or(0, pack), turn, wm).unwrap())
        })?;
        check(code as u32)
    }

    pub(super) fn enqueue_readers(
        &self,
        heads: &Subscribers,
        changes: u16,
        todo: &mut Vec<SlotId>,
    ) -> Result<(), CoreFault> {
        if changes == 0 {
            return Ok(());
        }
        for &(mask, head) in &heads.0 {
            if mask & changes == 0 {
                continue;
            }
            // The chain in K, a batch at a time.
            let mut start = pack(head);
            let mut batch = [0u64; 32];
            loop {
                let walked = core_k::core_layout_walk(&self.k, start, &mut batch).unwrap();
                let n = (walked & 0xffff_ffff) as usize;
                todo.try_reserve(n)?;
                todo.extend(batch[..n].iter().filter_map(|&p| unpack(p)));
                if walked & (1 << 33) != 0 {
                    return Err(CoreFault::StaleSlot);
                }
                if walked & (1 << 32) == 0 {
                    break;
                }
                start = core_k::core_layout_get(&self.k, batch[n - 1], kw::INEXT as u32, 0).unwrap();
            }
        }
        Ok(())
    }
}
