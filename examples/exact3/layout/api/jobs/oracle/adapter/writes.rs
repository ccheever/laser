pub(crate) struct JobWrites<T> {
    header: [u32; 2],
    fifo: Vec<u32>,
    payload: Vec<Option<Write<T>>>,
}
impl<T> JobWrites<T> {
    fn new() -> Self {
        Self {
            header: [0; 2],
            fifo: vec![],
            payload: vec![],
        }
    }
    pub(crate) fn len(&self) -> usize {
        self.header[1] as usize
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn push_back(&mut self, edit: Write<T>) {
        use jobs_k::ffi as k;
        let slot = loop {
            let next = k::la_jobs_queue(&mut self.header, &mut self.fifo, true).unwrap();
            if let Some(slot) = next.checked_sub(1) {
                break slot as usize;
            }
            let mut moved = vec![0; self.fifo.len() * 2 + 1];
            assert!(k::la_jobs_queue_grow(&mut self.header, &self.fifo, &mut moved).unwrap());
            let mut values = Vec::with_capacity(moved.len());
            for (i, p) in moved.iter_mut().take(self.len()).enumerate() {
                values.push(self.payload[*p as usize].take());
                *p = i.try_into().unwrap();
            }
            values.resize_with(moved.len(), || None);
            self.fifo = moved;
            self.payload = values;
        };
        assert!(self.payload[slot].replace(edit).is_none());
    }
    pub(crate) fn pop_front(&mut self) -> Option<Write<T>> {
        let slot = jobs_k::ffi::la_jobs_queue(&mut self.header, &mut self.fifo, false)
            .unwrap()
            .checked_sub(1)?;
        Some(self.payload[slot as usize].take().unwrap())
    }
}

fn merge_revision(
    old: Option<EstimateRevision>,
    child: Option<EstimateRevision>,
) -> Option<EstimateRevision> {
    let mut out = [0];
    let present = jobs_k::ffi::la_jobs_revision(
        old.is_some(),
        old.map_or(0, |r| r.0),
        child.is_some(),
        child.map_or(0, |r| r.0),
        &mut out,
    )
    .unwrap();
    present.then_some(EstimateRevision(out[0]))
}
