impl Spatial {
    fn append(pending: &mut [u32], queue: &mut Vec<u32>, i: u32, slot: u32) {
        let used = queue.len().try_into().unwrap();
        queue.push(0);
        let result = k::rc_spatial_queue(pending, queue, used, i, slot).unwrap();
        assert_ne!(result, 0);
        queue.truncate(result as u32 as usize);
    }

    pub fn queue(&mut self, i: u32) {
        Self::append(&mut self.pending, &mut self.changed, i, 0);
    }

    pub fn dequeue(&mut self, index: u32) {
        let p = &mut self.pending[index as usize];
        *p = k::rc_pending(*p, 0, false).unwrap();
    }

    pub fn settled(&mut self, now: usize) {
        let due = &mut self.settle[now];
        let used = self.changed.len();
        self.changed.resize(used + due.len(), 0);
        let result = k::rc_spatial_settle(
            &mut self.pending,
            due,
            now as u32,
            &mut self.changed,
            used.try_into().unwrap(),
        )
        .unwrap();
        assert_ne!(result, 0);
        self.changed.truncate(result as u32 as usize);
        due.clear();
    }
}
