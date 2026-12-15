#[derive(Default)]
pub(crate) struct JobPages {
    state: [u32; 3],
    pending: Vec<[u64; 4]>,
    addresses: Vec<[u64; 4]>,
    pages: Vec<Rc<Decoded>>,
}
impl JobPages {
    pub(crate) fn clear(&mut self) {
        assert!(k::sw_job_reset(&mut self.state, false).unwrap());
        self.pending = Vec::new();
        self.addresses = Vec::new();
        self.pages = Vec::new();
    }
    fn push(&mut self, at: Ref, expected: Option<u8>) {
        let size = k::sw_job_storage(self.state[2], self.pending.len() as u32).unwrap();
        assert_ne!(size, u32::MAX);
        self.pending.resize(size as usize, [0; 4]);
        assert!(k::sw_job_push(
            &mut self.state,
            self.pending.as_flattened_mut(),
            at.file,
            at.offset,
            at.checksum,
            expected.map_or(u32::MAX, u32::from)
        )
        .unwrap());
    }
    pub(crate) fn get(&self, at: Ref) -> Result<Option<Rc<Decoded>>, Refusal> {
        let id = k::sw_job_lookup(
            &self.state,
            self.addresses.as_flattened(),
            at.file,
            at.offset,
        )
        .unwrap();
        if id == u32::MAX {
            return Ok(None);
        }
        let page = &self.pages[id as usize];
        page.matches(at)?;
        Ok(Some(page.clone()))
    }
    pub(crate) fn insert(&mut self, at: (u32, u64), page: Rc<Decoded>) {
        if self.state[0] == 0 {
            return;
        }
        let size = k::sw_job_storage(self.state[1], self.addresses.len() as u32).unwrap();
        assert_ne!(size, u32::MAX);
        if self.addresses.len() != size as usize {
            self.addresses.resize(size as usize, [0; 4]);
            assert!(k::sw_job_grow(&self.state, self.addresses.as_flattened_mut()).unwrap());
        }
        let id = k::sw_job_pin(
            &mut self.state,
            self.addresses.as_flattened_mut(),
            at.0,
            at.1,
        )
        .unwrap() as usize;
        if id == self.pages.len() {
            self.pages.push(page)
        } else {
            self.pages[id] = page
        }
    }
}

impl Parts {
    fn finish_read(&self, count: u64, complete: bool) -> bool {
        let mut meter = [
            self.read.get(),
            self.call_from,
            self.read_stalled.get() as u64,
        ];
        let done = k::sw_read_complete(&mut meter, count, complete).unwrap();
        self.read.set(meter[0]);
        self.read_stalled.set(meter[2] != 0);
        done
    }
}
