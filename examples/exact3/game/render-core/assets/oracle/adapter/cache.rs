    pub fn remember(&mut self, which: usize, first: u32, count: u32) {
        let run = k::rc_assets_arrival(self.arrival.is_some(), which.try_into().unwrap(), first, count).unwrap();
        assert_ne!(run, u64::MAX);
        if run != 0 {
            self.arrival.as_mut().unwrap()[(run >> 32) as usize - 1].mark(first, run as u32);
        }
    }

    pub fn reach(&self, first: u32, count: u32) -> (u32, u32) {
        let pair = if let Some(indices) = &self.indices {
            let mut rows = self.reaches.borrow_mut();
            let used = rows.len().try_into().unwrap();
            let at = k::rc_assets_cache(&mut rows, used, self.elements, first, count, 0, false).unwrap();
            assert_ne!(at, u32::MAX);
            if at == used {
                let bytes = indices.bytes(first, first + count);
                let pair = k::rc_geometry_reach(bytes, first, count, indices.stride() as u32).unwrap();
                rows.push(k::RcAssetsReach { key: 0, value: 0 });
                let placed = k::rc_assets_cache(&mut rows, used, self.elements, first, count, pair, true).unwrap();
                assert_ne!(placed, u32::MAX);
                pair
            } else {
                rows[at as usize].value
            }
        } else {
            k::rc_geometry_reach(&[], first, count, 0).unwrap()
        };
        ((pair >> 32) as u32, pair as u32)
    }

