    pub(crate) fn replace_bound(&mut self, id: u32, b: Box3) {
        self.spatial_mut().unwrap().bounds[id as usize] = b;
        self.reclassify(id, &[], 3);
    }

    pub(crate) fn arriving_bounds(
        &mut self,
        bounds: &[(crate::BoundId, exact_game_core::math::Vec3, exact_game_core::math::Vec3)],
    ) {
        let table = self.spatial_mut().unwrap();
        let mut arrived = vec![0; table.bounds.len()];
        for &(id, lo, hi) in bounds {
            table.bounds[id.index()] = Box3 { lo, hi };
            arrived[id.index()] = 1;
        }
        self.reclassify(0, &arrived, 4);
    }

    fn reclassify(&mut self, id: u32, flags: &[u8], kind: u32) {
        let mut at = 0;
        loop {
            let ids = &self.spatial().unwrap().ids[..self.rows.len()];
            let next = k::rc_spatial_observe(ids, at, id, kind, flags, false).unwrap();
            assert_ne!(next, 0);
            let i = next as u32;
            if i as usize == ids.len() { break; }
            if self.rows[i as usize].is_some() {
                self.invalidate_bound(i);
                self.spatial_mut().unwrap().queue(i);
            }
            at = i + 1;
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
