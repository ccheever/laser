struct Cache {
    head: k::SwPins,
    rows: Vec<u64>,
    pins: Vec<Page>,
}

impl Cache {
    fn new(limit: usize) -> Self {
        Self {
            head: k::sw_cache_new(limit as u64).unwrap(),
            rows: Vec::new(),
            pins: Vec::new(),
        }
    }

    fn get(&mut self, offset: u64) -> Option<Page> {
        #[cfg(test)]
        let _part = crate::checks::span(crate::checks::Part::Cache);
        let i = k::sw_cache_get(&self.head, &mut self.rows, offset).unwrap();
        self.pins.get(i as usize).cloned()
    }

    fn put(&mut self, page: Page, #[cfg(test)] defect: Defect) {
        #[cfg(test)]
        let _part = crate::checks::span(crate::checks::Part::Cache);
        #[cfg(test)]
        let (unlimited, scan) = (
            defect == Defect::UnboundedCache,
            defect == Defect::VictimByScan,
        );
        #[cfg(not(test))]
        let (unlimited, scan) = (false, false);
        self.drive(Some(page), unlimited, scan);
    }

    fn drive(&mut self, mut page: Option<Page>, unlimited: bool, mut scan: bool) {
        let (offset, n) = page
            .as_ref()
            .map_or((0, 0), |p| (p.offset, p.entries.len()));
        loop {
            let op = k::sw_cache_offer(
                &mut self.head,
                &mut self.rows,
                offset,
                n as u32,
                page.is_some(),
                unlimited,
                scan,
            )
            .unwrap();
            scan = false;
            let index = (op & 0xffff_ffff) as usize;
            match op >> 32 {
                0 | 3 => return,
                5 => {}
                1 => {
                    self.pins.remove(index);
                }
                2 => {
                    self.pins.insert(index, page.take().unwrap());
                    return;
                }
                4 => {
                    let slots = (self.head.count as usize + 1).max(2 * self.head.slots as usize);
                    self.rows.resize(slots * 4, 0);
                    assert!(k::sw_cache_room(&mut self.head, &self.rows, slots as u32).unwrap());
                }
                _ => unreachable!(),
            }
        }
    }
}
