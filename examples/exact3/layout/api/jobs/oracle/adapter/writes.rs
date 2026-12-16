pub(crate) struct JobQueue<T> {
    header: [u64; 2],
    payload: Vec<Option<T>>,
}
impl<T> JobQueue<T> {
    fn new() -> Self {
        Self {
            header: [0; 2],
            payload: vec![],
        }
    }
    pub(crate) fn len(&self) -> usize {
        self.header[1] as usize
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn front_mut(&mut self) -> Option<&mut T> {
        self.payload.get_mut(self.header[0] as usize)?.as_mut()
    }
    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
        self.payload
            .iter()
            .cycle()
            .skip(self.header[0] as usize)
            .take(self.len())
            .flatten()
    }
    fn push_back(&mut self, edit: T) {
        use jobs_k::ffi as k;
        let slot = loop {
            let next = k::la_jobs_queue(&mut self.header, self.payload.len() as u64, true).unwrap();
            if let Some(slot) = next.checked_sub(1) {
                break slot as usize;
            }
            let old = self.payload.len() as u64;
            let capacity = usize::try_from(k::la_jobs_grow(old).unwrap()).unwrap();
            let mut values = Vec::with_capacity(capacity);
            for i in 0..self.len() {
                let slot = k::la_jobs_queue_grow(self.header[0], i as u64, old).unwrap();
                values.push(self.payload[slot as usize].take());
            }
            values.resize_with(capacity, || None);
            self.header[0] = 0;
            self.payload = values;
        };
        assert!(self.payload[slot].replace(edit).is_none());
    }
    pub(crate) fn pop_front(&mut self) -> Option<T> {
        let slot = jobs_k::ffi::la_jobs_queue(&mut self.header, self.payload.len() as u64, false)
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

impl<T> Iterator for JobQueue<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.pop_front()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}

pub(crate) fn job_count(n: usize) -> u64 {
    u64::try_from(n).unwrap()
}

// Only Rust can own the arbitrary T and FnOnce. The queue stores K's
// transferable tokens. Vacant host slots can be reused immediately.
pub(crate) struct JobWrites<T> {
    session: u64,
    generation: u64,
    queue: JobQueue<[u64; 3]>,
    values: Vec<Option<Write<T>>>,
    vacant: Vec<u64>,
}

impl<T> JobWrites<T> {
    fn new(session: u64, generation: u64) -> Self {
        Self {
            session, generation, queue: JobQueue::new(), values: vec![], vacant: vec![],
        }
    }
    pub(crate) fn len(&self) -> usize { self.queue.len() }
    pub(crate) fn is_empty(&self) -> bool { self.queue.is_empty() }

    fn enqueue(&mut self, writable: bool, edit: Write<T>) -> bool {
        let mut token = [0; 3];
        let capture = jobs_k::ffi::la_jobs_capture(
            self.session, self.generation, self.vacant.last().copied().unwrap_or(0),
            self.values.len() as u64, writable, &mut token,
        ).unwrap();
        let Some(slot) = capture.checked_sub(1) else { return false };
        if slot as usize == self.values.len() {
            self.values.push(None);
        } else {
            assert_eq!(self.vacant.pop(), Some(capture));
        }
        assert!(self.values[slot as usize].replace(edit).is_none());
        self.queue.push_back(token);
        true
    }
    fn take(&mut self, apply: bool) -> Option<Option<Write<T>>> {
        let mut token = self.queue.pop_front()?;
        let capture = jobs_k::ffi::la_jobs_take_capture(
            self.session, self.generation, apply, &mut token,
        ).unwrap();
        let slot = capture.checked_sub(1).expect("missing queued capture");
        let edit = self.values[slot as usize].take().unwrap();
        self.vacant.push(capture);
        match token[0] {
            0 => Some(None),
            1 => Some(Some(edit)),
            _ => panic!("unknown write operation"),
        }
    }
    fn pop_front(&mut self) -> Option<Write<T>> { self.take(true).flatten() }
    pub(crate) fn discard_front(&mut self) -> bool { self.take(false).is_some() }
    #[cfg(test)]
    fn push_back(&mut self, edit: Write<T>) {
        assert!(self.enqueue(true, edit));
    }
}
