use crate::rc_native as k;
impl SparseSlots {
    fn contains(&self, slot: u32) -> bool {
        #[cfg(debug_assertions)]
        if !self.omit_reads {
            self.count_op(false);
        }
        self.pages
            .get(slot >> 12)
            .is_some_and(|p| k::rc_page_has(&p.0, slot).unwrap())
    }

    fn update_run(&mut self, mut at: u32, mut len: u32, set: bool) -> usize {
        let mut changed = 0;
        let initial = self.len as u64;
        loop {
            let span = k::rc_page_span(at, len, initial, set).unwrap();
            if span == 0 {
                return changed;
            }
            assert_ne!(span, u64::MAX);
            let (page, lo, hi) = (
                (span >> 32) as u32,
                span as u16 as u32,
                (span >> 16) as u16 as u32,
            );
            self.count_op(false);
            let mut empty = ([0u64; 64], 0u16);
            let loan = self.pages.get_mut(page);
            if set || loan.is_some() {
                let p = loan.unwrap_or(&mut empty);
                let result = k::rc_page_edit(&mut p.0, u32::from(p.1), lo, hi, set).unwrap();
                assert_ne!(result, u64::MAX);
                p.1 = (result >> 16) as u16;
                let delta = result as u16 as usize;
                match result >> 32 {
                    0 => {}
                    1 => {
                        self.count_op(true);
                        self.pages.set(page, empty);
                    }
                    2 => {
                        self.count_op(true);
                        self.pages.erase(page);
                    }
                    _ => unreachable!(),
                }
                changed += delta;
                if set {
                    self.len += delta;
                } else {
                    self.len -= delta;
                }
            }
            at += hi - lo;
            len -= hi - lo;
        }
    }

    fn pop(&mut self, single: bool) -> Option<(u32, u32)> {
        if self.len == 0 {
            return None;
        }
        self.count_op(false);
        let (key, page) = self.pages.first_key_value()?;
        let value = k::rc_page_first(&page.0, key, single).unwrap();
        let (start, run) = ((value >> 32) as u32, value as u32);
        assert_ne!(run, 0);
        self.update_run(start, run, false);
        Some((start, run))
    }
}
