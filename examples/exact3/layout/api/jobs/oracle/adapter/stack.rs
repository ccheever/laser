// The driver keeps a directory of opaque solver payloads. Select a
// position through the same K stack for normal, cold and TX frames.
#[derive(Default)]
pub(crate) struct FrameStack {
    depth: [u64; 1],
    payload: Vec<Option<ActiveFrame>>,
    records: Vec<[u64; 10]>,
}
impl FrameStack {
    pub(crate) fn is_empty(&self) -> bool {
        self.depth[0] == 0
    }
    pub(crate) fn top(&self) -> Option<usize> {
        jobs_k::ffi::la_jobs_top(self.records.last().unwrap_or(&[0; 10]), self.depth[0])
            .unwrap()
            .checked_sub(1)
            .map(|n| n as usize)
    }
    pub(crate) fn last(&self) -> Option<&ActiveFrame> {
        self.payload[self.top()?].as_ref()
    }
    pub(crate) fn last_mut(&mut self) -> Option<&mut ActiveFrame> {
        let slot = self.top()?;
        self.payload[slot].as_mut()
    }
    pub(crate) fn pop(&mut self) -> Option<ActiveFrame> {
        let slot =
            jobs_k::ffi::la_jobs_pop(self.records.last().unwrap_or(&[0; 10]), &mut self.depth)
                .unwrap()
                .checked_sub(1)?;
        self.records.pop().unwrap();
        self.payload[slot as usize].take()
    }
    pub(crate) fn push(&mut self, frame: ActiveFrame) {
        let (kind, space, epoch) = match frame.input {
            CacheInput::Box(kind, id, e) => (kind as u32, id.0, e.0),
            CacheInput::Intrinsic(i) => (2, 0, i.epoch.0),
        };
        let fixed = [
            frame.node.index,
            frame.node.generation,
            frame.solver_id as u32,
            kind,
            space,
        ];
        let mut record = [0u64; 10];
        let slot = loop {
            let token = jobs_k::ffi::la_jobs_push(
                &mut record,
                self.payload.len() as u64,
                crate::job::job_count(frame.shaping.len()),
                &mut self.depth,
                &fixed,
                epoch,
                frame.run_serial,
                frame.provisional.is_some(),
                frame.provisional.map_or(0, |p| p.0),
            )
            .unwrap();
            if let Some(i) = token.checked_sub(1) {
                break i as usize;
            }
            let size = jobs_k::ffi::la_jobs_stack_room(self.depth[0]).unwrap();
            assert_ne!(size, 0, "frame directory exhausted");
            self.payload.resize_with(size as usize, || None);
        };
        self.records.push(record);
        assert!(self.payload[slot].replace(frame).is_none());
    }
}
