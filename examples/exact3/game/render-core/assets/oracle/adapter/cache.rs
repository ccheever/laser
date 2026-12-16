    pub fn remember(&mut self, which: usize, first: u32, count: u32) {
        let run = k::rc_assets_arrival(self.arrival.is_some(), which.try_into().unwrap(), first, count).unwrap();
        assert_ne!(run, u64::MAX);
        if run != 0 {
            self.arrival.as_mut().unwrap()[(run >> 32) as usize - 1].mark(first, run as u32);
        }
    }

    pub fn reach(&self, first: u32, count: u32) -> (u32, u32) {
        let pair = if let Some(indices) = &self.indices {
            self.reaches.borrow_mut().query(self.elements, first, count, || {
                let bytes = indices.bytes(first, first + count);
                k::rc_geometry_reach(bytes, first, count, u32::try_from(indices.stride()).unwrap()).unwrap()
            })
        } else {
            k::rc_geometry_reach(&[], first, count, 0).unwrap()
        };
        ((pair >> 32) as u32, pair as u32)
    }

