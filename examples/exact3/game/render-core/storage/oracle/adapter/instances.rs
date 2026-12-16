fn token(r: PoseRange) -> k::RcPoseRange {
    k::RcPoseRange {
        first: r.first,
        len: r.len,
        generation: r.generation,
        owner: r.owner,
        renderer: r.renderer,
    }
}
impl Instances {
    pub fn acquire(&mut self, key: &(Scope, Owner)) -> u32 {
        let (digest, at, id) = self.slots.locate(key);
        if id != 0 {
            return self.slots.change(at, id, true) as u32;
        }
        let slot = k::rc_instance_slot(self.runs.single(), self.collide).unwrap();
        assert_ne!(slot, u32::MAX);
        self.slots.bind(digest, at, key, slot);
        self.data.fresh.update_run(slot, 1, true);
        slot
    }
    pub fn slot(&self, key: &(Scope, Owner)) -> Option<u32> {
        let (_, _, id) = self.slots.locate(key);
        (id != 0).then(|| self.slots.rows[id as usize - 1].slot)
    }
    pub fn taken(&mut self) -> Vec<(Scope, Owner)> {
        self.slots.taken()
    }
    pub fn release(&mut self, key: &(Scope, Owner)) {
        let (_, at, id) = self.slots.locate(key);
        if id == 0 {
            return;
        }
        let result = self.slots.change(at, id, false);
        if result >> 32 != 0 {
            let slot = result as u32;
            self.runs.give(slot & !INSTANCE, 1);
            self.data.dropped(slot..slot + 1);
        }
    }
    pub fn take_run(&mut self, len: u32, owner: u32, renderer: u64) -> PoseRange {
        let generation = self.generation;
        let next = k::rc_pose_next(generation).unwrap();
        if next == 0 {
            crate::refusal::pose_generations();
        }
        self.generation = next;
        let grant = k::rc_pose_issue(self.runs.run(len), len, next, owner, renderer).unwrap();
        assert_ne!(grant.len, 0);
        self.data.fresh.update_run(grant.first, grant.len, true);
        let range = PoseRange {
            first: grant.first,
            len: grant.len,
            generation: grant.generation,
            owner: grant.owner,
            renderer: grant.renderer,
        };
        self.held.change(&grant, true);
        range
    }
    pub fn named(&mut self, range: PoseRange) -> Option<&mut Users> {
        self.held.named(&token(range))
    }
    pub fn give_run(&mut self, range: PoseRange) {
        self.held.change(&token(range), false);
        self.runs.give(range.first & !INSTANCE, range.len);
        self.data.dropped(range.first..range.first + range.len);
    }
    pub fn write(&mut self, slot: u32, pose: &Pose, breaks: bool) -> u64 {
        self.data.write(slot, pose, breaks)
    }
}
