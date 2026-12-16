    pub fn touch(&mut self, id: u32, row: Option<u32>) {
        if id as usize == self.chunks.len() {
            self.chunks.push(ChunkBox::default());
        }
        let count = self.chunks.len().try_into().unwrap();
        let chunk = &mut self.chunks[id as usize];
        let result = k::rc_spatial_touch(id, count, row.unwrap_or(u32::MAX), chunk.dirty).unwrap();
        assert_ne!(result, 0);
        chunk.representative = (result as u32 != u32::MAX).then_some(result as u32);
        if result >> 33 != 0 {
            self.dirty.push(id);
            chunk.dirty = true;
        }
    }

    pub(crate) fn refit(
        &mut self,
        id: u32,
        entries: &[Entry],
        mut bound: impl FnMut(u32) -> Option<Box3>,
    ) {
        let chunk = &mut self.chunks[id as usize];
        chunk.rest.clear();
        let mut current = &mut chunk.first;
        for (i, entry) in entries.iter().enumerate() {
            let key = k::rc_band_key(entry.0 .0).unwrap();
            let bounds = bound(entry.1);
            let action = k::rc_spatial_refit(
                i as u32, current.key, key, current.bounds.is_some(), bounds.is_some(),
            ).unwrap();
            match action >> 32 {
                1 => *current = Band { key, bounds, end: 0 },
                2 => {
                    chunk.rest.push(Band { key, bounds, end: 0 });
                    current = chunk.rest.last_mut().unwrap();
                }
                3 => current.bounds.as_mut().unwrap().union(bounds.unwrap()),
                4 => current.bounds = None,
                _ => unreachable!(),
            }
            current.end = action as u32;
        }
        #[cfg(debug_assertions)]
        {
            let [tests, fits, scans] = self.work.get();
            self.work.set([tests, fits + 1, scans + entries.len() as u64]);
        }
    }
