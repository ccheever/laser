struct Cache {
    state: [u64; 7],
    slots: Vec<[u64; 3]>,
    pins: Vec<Page>,
}

impl Cache {
    fn new(limit: usize) -> Self {
        let mut state = [0; 7];
        assert!(k::sw_cache_limit(&mut state, limit as u64).unwrap());
        Self {
            state,
            slots: Vec::new(),
            pins: Vec::new(),
        }
    }

    fn get(&mut self, offset: u64) -> Option<Page> {
        #[cfg(test)]
        let _part = crate::checks::span(crate::checks::Part::Cache);
        let i = k::sw_cache_get(&self.state, self.slots.as_flattened_mut(), offset).unwrap();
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

    fn drive(&mut self, page: Option<Page>, unlimited: bool, mut scan: bool) {
        let (offset, n) = page
            .as_ref()
            .map_or((0, 0), |p| (p.offset, p.entries.len()));
        loop {
            let op = k::sw_cache_offer(
                &mut self.state,
                self.slots.as_flattened_mut(),
                offset,
                n as u32,
                page.is_some(),
                unlimited,
                scan,
            )
            .unwrap();
            scan = false;
            let index = self.state[5] as usize;
            match op {
                0 => return,
                1 => {
                    self.pins.remove(index);
                }
                2 => {
                    self.pins.insert(index, page.unwrap());
                    return;
                }
                3 => self.slots.resize(self.state[6] as usize, [0; 3]),
                _ => unreachable!(),
            }
        }
    }
}
