// The two mirrors and sparse directories are separate Rust loans so the
// encoder and upload callback can keep their original borrowing contract.
impl Generations {
    pub fn now(&self) -> usize {
        self.now
    }
    pub fn moving(&self) -> bool {
        self.extent() >> 32 != 0
    }
    fn extent(&self) -> u64 {
        let g = &self.range.generations;
        k::rc_pose_extent(g[0].len(), g[1].len(), self.unsettled.len as u64).unwrap()
    }
    fn len(&self) -> u32 {
        self.extent() as u32
    }
    pub fn turn(&mut self) {
        let action =
            k::rc_poses_turn(self.now as u32, cfg!(debug_assertions) && self.reallocate).unwrap();
        assert!(action < 4);
        self.now = (action & 1) as usize;
        if action & 2 == 0 {
            std::mem::swap(&mut self.pending, &mut self.unsettled);
        } else {
            self.pending = std::mem::take(&mut self.unsettled);
        }
    }

    fn write_plan(&self, start: u32, count: u32, first: bool, breaks: bool) -> [u32; 6] {
        let mut plan = [0; 6];
        assert!(k::rc_poses_set(&mut plan, self.now as u32, start, count, first, breaks).unwrap());
        plan
    }
    fn publish(&mut self, start: u32, count: u32, p: [u32; 6]) {
        self.unsettled.update_run(start, count, p[3] != 0);
        #[cfg(debug_assertions)]
        {
            self.set_visits += u64::from(p[4]);
            self.mirror_writes += u64::from(p[5]);
        }
    }
    pub fn write_entity_run(
        &mut self,
        start: u32,
        count: u32,
        breaks: bool,
        encode_run: impl FnOnce(&mut [u8]),
    ) -> u64 {
        let p = self.write_plan(start, count, false, breaks);
        self.pending.update_run(start, count, false);
        #[cfg(debug_assertions)]
        if self.extra_lookup {
            self.fresh.probe_run(start, count);
        }
        let mut n = self.range.generations[p[1] as usize].write_run(p[0], count, encode_run);
        if p[2] != 2 {
            n += self.range.copy_between(p[2] as usize, p[0], count);
        }
        self.publish(start, count, p);
        n
    }
    pub fn write(&mut self, slot: u32, pose: &Pose, breaks: bool) -> u64 {
        self.pending.update_run(slot, 1, false);
        let first = self.fresh.update_run(slot, 1, false) != 0;
        let p = self.write_plan(slot, 1, first, breaks);
        let bytes = encode(pose);
        let mut n = self.range.generations[p[1] as usize].set(p[0], &bytes);
        if p[2] != 2 {
            n += self.range.generations[p[2] as usize].set(p[0], &bytes);
        }
        self.publish(slot, 1, p);
        n
    }
    pub fn finish(&mut self, stale: bool, slot_by_slot: bool) -> u64 {
        let mut marked = 0;
        #[cfg(debug_assertions)]
        let mut dense = self.dense_sets && (self.pending.len != 0 || self.unsettled.len != 0);
        loop {
            let op =
                k::rc_poses_finish(self.pending.len as u64, self.fresh.len as u64, stale).unwrap();
            #[cfg(debug_assertions)]
            if dense && (op == 0 || op == 3) {
                let slots = self.len() as usize;
                for entry in &vec![false; slots] {
                    std::hint::black_box(entry);
                    self.set_visits += 1;
                }
                dense = false;
            }
            match op {
                0 => return marked,
                1 | 2 => {
                    let (start, count) = self
                        .pending
                        .pop(cfg!(debug_assertions) && slot_by_slot)
                        .unwrap();
                    if op == 1 {
                        let addr =
                            k::rc_pose_read(self.now as u32, start, false, false, false).unwrap();
                        marked +=
                            self.range
                                .copy_between((addr >> 32) as usize, addr as u32, count);
                    }
                    #[cfg(debug_assertions)]
                    {
                        self.set_visits += 1;
                        self.mirror_writes += u64::from(op == 1);
                    }
                }
                3 => {
                    let (slot, _) = self.fresh.pop(true).unwrap();
                    #[cfg(debug_assertions)]
                    {
                        self.set_visits += 1;
                    }
                    marked += self.write(slot, &Pose::IDENTITY, true);
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn holds(&self, index: u32) -> bool {
        let g = &self.range.generations;
        k::rc_pose_holds(g[0].get(index), g[1].get(index), &encode(&Pose::IDENTITY)).unwrap()
    }
    fn resolve(&self, slot: u32, before: bool, pending: bool, fresh: bool) -> Pose {
        let addr = k::rc_pose_read(self.now as u32, slot, before, pending, fresh).unwrap();
        if addr == u64::MAX {
            return Pose::IDENTITY;
        }
        decode(self.range.generations[(addr >> 32) as usize].get(addr as u32))
    }
    pub fn latest(&self, slot: u32) -> Pose {
        self.resolve(slot, false, self.pending.contains(slot), false)
    }
    pub fn pair(&self, slot: u32) -> (Pose, Pose) {
        (
            self.resolve(slot, true, false, false),
            self.resolve(slot, false, false, false),
        )
    }
    fn dropped(&mut self, slots: std::ops::Range<u32>) {
        for set in [&mut self.unsettled, &mut self.pending, &mut self.fresh] {
            set.update_run(slots.start, slots.end - slots.start, false);
        }
    }
    pub fn cover(&mut self, slots: u32) {
        let g = &mut self.range.generations;
        let mask = k::rc_pose_cover(g[0].len(), g[1].len(), slots).unwrap();
        for (i, m) in g.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                m.set(slots - 1, &encode(&Pose::IDENTITY));
            }
        }
    }
}
