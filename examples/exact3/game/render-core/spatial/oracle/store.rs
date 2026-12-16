    pub(crate) fn replace_bound(&mut self, id: u32, b: Box3) {
        self.spatial_mut().unwrap().replace_mesh(id,b);
        self.reclassify(Some(id));
    }

    pub(crate) fn arriving_bounds(
        &mut self,
        bounds: &[(crate::BoundId, exact_game_core::math::Vec3, exact_game_core::math::Vec3)],
    ) {
        self.spatial_mut().unwrap().publish_mesh(bounds);
        self.reclassify(None);
    }

    fn reclassify(&mut self, id: Option<u32>) {
        const PAGE: usize = 64;
        let mut live = [0u8; PAGE];
        let mut hits = [0u32; PAGE];
        for start in (0..self.rows.len()).step_by(PAGE) {
            let n = PAGE.min(self.rows.len() - start);
            for (byte, row) in live.iter_mut().zip(&self.rows[start..start+n]) {
                *byte = u8::from(row.is_some());
            }
            let table = self.spatial().unwrap();
            let count = table.subscribers(&table.ids[start..start+n], &live[..n], id, &mut hits);
            for offset in &hits[..count] {
                let i = (start + *offset as usize).try_into().unwrap();
                self.invalidate_bound(i);
                self.spatial_mut().unwrap().queue(i);
            }
        }
    }

    pub(crate) fn sync_spatial(&mut self, poses: &Poses) -> (u64, u64) {
        let current_only = self.seeded(RenderFault::CullCurrentCellOnly);
        let table = self.seams.as_mut().and_then(|s| s.spatial_mut()).unwrap();
        table.settled(poses.now());
        let mut work = std::mem::take(&mut table.changed);
        let mut cursor = [0; 7];
        let mut action = k::rc_spatial_sync(&mut cursor, &work, false, self.revision, 0).unwrap();
        let mut representative = None;
        loop {
            let index = cursor[2] as u32;
            let (mut live, mut old, mut result) = (false, 0, 0);
            match action {
                0 => break,
                1 => {
                    table.dequeue(index);
                    if let Some(row) = self.rows.get(index as usize).and_then(Option::as_ref) {
                        live = true;
                        old = row.record.sort;
                        let code = table.evaluate(index, row.record.pose, poses, current_only);
                        result = k::rc_spatial_sort(old, code).unwrap();
                    }
                }
                2 => {
                    let row = self.rows[index as usize].as_mut().unwrap();
                    let before = row.entry(index);
                    row.record.sort = cursor[6];
                    let list = self.lists.get_mut(ScopeKey(row.scope)).unwrap();
                    result = list.rekey(before, cursor[6], &mut self.chunks, table, &mut self.order, false);
                }
                3 => {
                    let row = self.rows[index as usize].as_ref().unwrap();
                    let list = self.lists.get(ScopeKey(row.scope)).unwrap();
                    let (id, entries) = list.bucket(&row.entry(index));
                    table.boxes.touch(id, Some(entries[0].1));
                }
                4 => {
                    work.clear();
                    table.changed = work;
                    work = table.boxes.drain();
                }
                5 => {
                    representative = table.boxes.clean(index);
                    live = representative.is_some();
                }
                6 => {
                    let first = representative.take().unwrap();
                    let row = self.rows[first as usize].as_ref().unwrap();
                    let list = self.lists.get(ScopeKey(row.scope)).unwrap();
                    let (actual, entries) = list.bucket(&row.entry(first));
                    debug_assert_eq!(actual, index);
                    table.boxes.refit(index, entries, |i| table.fitted[i as usize]);
                }
                _ => unreachable!("invalid spatial request"),
            }
            action = k::rc_spatial_sync(&mut cursor, &work, live, old, result).unwrap();
        }
        work.clear();
        table.boxes.reuse(work);
        self.revision = cursor[3];
        (cursor[4], cursor[5])
    }
