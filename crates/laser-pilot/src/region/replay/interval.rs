//! @ref LLP 0047.001#compose-a-validated-interval-with-a-field-loan
//! A separate concrete check of visit order. Read endpoints directly
//! from the table. Never trust a sampled upper bound or a previous call.
use super::{Machine, Result, load};
use crate::region::proof::interval::Watch;

#[derive(Default)]
pub(super) struct Visits {
    next: Option<usize>,
    current: Option<(usize, usize, usize)>,
}
impl Visits {
    pub(super) fn observe(&mut self, w: &Watch, m: &Machine, pc: usize) -> Result<()> {
        let rows = &m.data[w.table];
        let size = rows.len() / 4;
        let extent = m.data[w.source].len() / 4;
        let word = |i: usize| load(&rows[i * 4..i * 4 + 4]) as usize;
        let value = |r: usize| m.bits[r] as usize;
        if pc == w.seed {
            self.complete(w, size)?;
            if size % w.width != 0
                || extent % 2 != 0
                || m.versions[w.table] != 0
                || m.versions[w.source] != 0
            {
                return Err("invalid interval storage".into());
            }
            let mut last = 0;
            for end in (w.width..=size).step_by(w.width) {
                let hi = word(end - 1);
                if word(end - 2) != last || hi < last || hi > extent || hi % 2 != 0 {
                    return Err("invalid interval partition".into());
                }
                last = hi;
            }
            if w.full && last != extent {
                return Err("incomplete interval partition".into());
            }
            self.next = Some(if w.reverse { size } else { 0 });
        } else if pc == w.row {
            let n = self.next.ok_or("missing outer traversal")?;
            if self.current.is_some() || value(w.position) != n {
                return Err("unexpected row cursor".into());
            }
            let i = if w.reverse {
                n.checked_sub(w.width).ok_or("row underflow")?
            } else {
                n
            };
            if i + w.width > size {
                return Err("row overflow".into());
            }
            self.next = Some(if w.reverse { i } else { i + w.width });
            self.current = Some((i, word(i + w.width - 2), word(i + w.width - 1)));
        } else if pc == w.read {
            let (i, ..) = self.current.ok_or("missing row")?;
            if m.origin[w.address] != Some(w.table)
                || value(w.address) != 4 * (i + w.width - 2)
                || value(w.position) != i
            {
                return Err("wrong pair of endpoints".into());
            }
        } else if pc == w.enter || pc == w.reload || pc == w.commit {
            let (i, pos, end) = self.current.ok_or("missing active interval")?;
            // The endpoint registers die on the exit edge. Check the
            // completed visit count even if their values were reused.
            if value(w.position) != i
                || pc != w.commit && (value(w.first) != pos || value(w.limit) != end)
            {
                return Err("changed interval endpoints or row".into());
            }
            if pc == w.reload {
                if pos + 2 > end
                    || m.origin[w.cursor] != Some(w.source)
                    || value(w.cursor) != 4 * pos
                    || m.versions[w.table] != 0
                    || m.versions[w.source] != 0
                {
                    return Err("wrong source pair for this interval".into());
                }
                self.current = Some((i, pos + 2, end));
            }
            if pc == w.commit {
                if pos != end {
                    return Err("skipped interval elements".into());
                }
                self.current = None;
            }
        }
        Ok(())
    }
    pub(super) fn complete(&self, w: &Watch, size: usize) -> Result<()> {
        if self.current.is_some()
            || self
                .next
                .is_some_and(|i| i != if w.reverse { 0 } else { size })
        {
            return Err("incomplete interval traversal".into());
        }
        Ok(())
    }
}
