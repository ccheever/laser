    pub(crate) fn clean(&mut self, id: u32) -> Option<u32> {
        let count = self.chunks.0.len().try_into().unwrap();
        let chunk = &mut self.chunks.0[id as usize];
        let result = k::rc_spatial_mark(&mut chunk.head, id, count, 0, true, &mut [], 0).unwrap();
        assert_ne!(result, 0);
        (result as u32 != u32::MAX).then_some(result as u32)
    }

    pub fn touch(&mut self, id: u32, row: Option<u32>) {
        if id as usize == self.chunks.0.len() {
            self.chunks.0.push(SpatialChunk::default());
        }
        let count = self.chunks.0.len().try_into().unwrap();
        let used = self.dirty.len().try_into().unwrap();
        self.dirty.push(0);
        let result = k::rc_spatial_mark(&mut self.chunks.0[id as usize].head,
            id, count, row.unwrap_or(u32::MAX), false, &mut self.dirty, used).unwrap();
        assert_ne!(result, 0);
        self.dirty.truncate(result as u32 as usize);
    }

    pub(crate) fn refit(
        &mut self,
        id: u32,
        entries: &[Entry],
        mut bound: impl FnMut(u32) -> Option<Box3>,
    ) {
        let mut input = [k::RcSpatialBand::default(); CHUNK as usize];
        let rows = &mut input[..entries.len()];
        for (dst, entry) in rows.iter_mut().zip(entries) {
            *dst = spatial_sample(k::rc_band_key(entry.0 .0).unwrap(), 0, bound(entry.1));
        }
        let count = k::rc_spatial_compact(rows, entries.len() as u32, cfg!(target_arch = "aarch64")).unwrap();
        assert_ne!(count, 0);
        let table = &mut self.chunks.0[id as usize].bands;
        table.clear();
        table.extend_from_slice(&rows[..count as usize]);
        #[cfg(debug_assertions)]
        {
            let [tests, fits, scans] = self.work.get();
            self.work.set([tests, fits + 1, scans + entries.len() as u64]);
        }
    }
