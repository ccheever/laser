//! The K row table: the layout of a K row's words, the conversions at the
//! boundary, the journal's record of each first touch, and the seam's reads and
//! calls of the table (layout/tree.lsrk).
use super::*;

/// Words of a K row's state, of a row with its touch stamp, and of a log entry.
pub(crate) const K_STATE: usize = 18;
pub(super) const K_ROW: usize = 20;
pub(super) const K_LOG: usize = 21;
/// The state words of a K row (layout/tree.lsrk).
pub(super) mod kw {
    pub const KIND: usize = 1;
    pub const PARENT: usize = 2;
    pub const FIRST: usize = 3;
    pub const LAST: usize = 4;
    pub const PREV: usize = 5;
    pub const NEXT: usize = 6;
    pub const INEXT: usize = 8;
    pub const SPACE: usize = 9;
    pub const RECT: usize = 11;
    pub const BASELINE: usize = 15;
    pub const PART: usize = 16;
    pub const CONTENT: usize = 17;
}
pub(crate) fn pack(id: SlotId) -> u64 {
    id.bits() + 1
}
pub(crate) fn unpack(p: u64) -> Option<SlotId> {
    (p != 0).then(|| SlotId {
        slot: ((p - 1) & 0xffff_ffff) as u32,
        generation: ((p - 1) >> 32) as u32,
    })
}
pub(super) fn word(v: i32) -> u64 {
    u64::from(v as u32)
}
pub(super) fn k_rect(k: &[u64; K_STATE]) -> Rect {
    Rect {
        x: k[kw::RECT] as u32 as i32,
        y: k[kw::RECT + 1] as u32 as i32,
        width: k[kw::RECT + 2] as u32 as i32,
        height: k[kw::RECT + 3] as u32 as i32,
    }
}
pub(crate) fn fault(code: u32) -> CoreFault {
    use CoreFault::*;
    match code {
        1 => DivByZero,
        2 => CycleDetected,
        3 => InvalidPhase,
        4 => StepBudgetExceeded,
        5 => DepthBudgetExceeded,
        6 => InvalidOpcode,
        7 => UnsupportedOpcode,
        8 => TypeMismatch,
        9 => StackUnderflow,
        10 => OutOfBounds,
        11 => AllocationRefused,
        12 => ResourceExhausted,
        14 => MalformedRecord,
        15 => MalformedStyle,
        16 => IntegerOverflow,
        17 => StaleSlot,
        18 => StaleBase,
        19 => BudgetExceeded,
        20 => StaleScope,
        _ => InvalidPlan,
    }
}
pub(super) fn check(code: u32) -> Result<(), CoreFault> {
    if code == 0 {
        Ok(())
    } else {
        Err(fault(code))
    }
}
/// Hand each row state K logged to the journal, and mark the row touched as an
/// edit of it marks it (the turn settles the geometry of the rows it touched).
/// Where the journal refuses one, put back the states it did not take, newest
/// first, so the table is what it holds.
pub(super) fn forward(
    k: &mut [u64],
    log: &mut [u64],
    j: &mut TxnJournal,
    rows: &mut PagedColumn<LayoutRow>,
) -> Result<(), CoreFault> {
    let n = core::mem::take(&mut log[0]) as usize;
    for i in 0..n {
        let at = 1 + i * K_LOG;
        let mut image = [0u64; K_STATE];
        image.copy_from_slice(&log[at + 3..at + 3 + K_STATE]);
        let previous = crate::journal::TouchStamp::from_k(log[at + 1], log[at + 2]);
        let slot = log[at] as u32;
        let mut refused = j.before_layout_k(slot, image, previous).err().map(|f| (i, f));
        if refused.is_none() {
            let tag = match k[slot as usize * K_ROW] {
                0 => image[0],
                tag => tag,
            };
            if tag != 0 {
                let id = SlotId { slot, generation: (tag - 1) as u32 };
                refused = j.before_layout(id, rows).err().map(|f| (i + 1, f));
            }
        }
        if let Some((i, f)) = refused {
            for e in (i..n).rev() {
                let at = 1 + e * K_LOG;
                let (slot, turn, wm) = (log[at], log[at + 1], log[at + 2]);
                core_k::core_layout_restore(k, slot, &log[at + 3..at + 3 + K_STATE], turn, wm)
                    .unwrap();
            }
            return Err(f);
        }
    }
    Ok(())
}
impl LayoutSeam {
    /// A live row's K state.
    pub(super) fn k_row(&self, id: SlotId) -> Option<[u64; K_STATE]> {
        let mut row = [0u64; K_STATE];
        core_k::core_layout_read(&self.k, pack(id), &mut row)
            .unwrap()
            .then_some(row)
    }
    pub(super) fn k_word(&self, id: SlotId, word: usize) -> u64 {
        core_k::core_layout_get(&self.k, pack(id), word as u32, 0).unwrap()
    }
    pub(crate) fn kind(&self, id: SlotId) -> Option<LayoutKind> {
        self.rows.get(id)?;
        LayoutKind::wire(self.k_word(id, kw::KIND) as u32)
    }
    pub(super) fn k_link(&self, id: SlotId, word: usize) -> Option<SlotId> {
        unpack(self.k_word(id, word))
    }
    pub(crate) fn space(&self, id: SlotId) -> Option<Constraints> {
        let k = self.k_row(id)?;
        Some(Constraints::new(
            k[kw::SPACE] as u32 as i32,
            k[kw::SPACE + 1] as u32 as i32,
        ))
    }
    /// The K table has a row for `slot`: it grows by doubling, zeroed.
    pub(super) fn k_room(&mut self, slot: u32) -> Result<(), CoreFault> {
        let need = (slot as usize + 1) * K_ROW;
        if self.k.len() < need {
            let limit = core_k::core_layout_table_words(u64::from(crate::slot::SLOT_LIMIT)).unwrap() as usize;
            let want = need.max(self.k.len() * 2).min(limit).max(need);
            self.k.try_reserve_exact(want - self.k.len())?;
            self.k.resize(want, 0);
        }
        Ok(())
    }
    pub(super) fn k_log(&mut self) -> Result<(), CoreFault> {
        if self.klog.is_empty() {
            let words = core_k::core_layout_log_words().unwrap() as usize;
            self.klog.try_reserve_exact(words)?;
            self.klog.resize(words, 0);
        }
        Ok(())
    }
    /// One mutating K call under the journal's stamp, then its log.
    pub(super) fn kcall(
        &mut self,
        j: &mut TxnJournal,
        call: impl FnOnce(&mut [u64], &mut [u64], u64, u64) -> u64,
    ) -> Result<u64, CoreFault> {
        self.k_log()?;
        let [turn, wm] = j.stamp().k_words();
        let result = call(&mut self.k, &mut self.klog, turn, wm);
        forward(&mut self.k, &mut self.klog, j, &mut self.rows)?;
        Ok(result)
    }
    /// Put back a K row as a refused turn found it.
    pub(crate) fn restore_k(
        &mut self,
        slot: u32,
        image: [u64; K_STATE],
        previous: crate::journal::TouchStamp,
    ) -> Result<(), CoreFault> {
        let [turn, wm] = previous.k_words();
        check(core_k::core_layout_restore(&mut self.k, u64::from(slot), &image, turn, wm).unwrap())
    }
}
