impl Bucket {
    fn apply(&mut self, event: u32, used: usize) -> bool {
        let mut b = [self.free.len() as u64, self.quota as u64];
        let keep = gm_transfers::gm_transfers_budget(&mut b, event, used as u64).unwrap();
        self.quota = b[1] as usize;
        self.free.truncate(b[0] as usize);
        keep
    }
}
impl Belt {
    pub fn submitted(&mut self, transfers: &mut Transfers) {
        if transfers.chunks.is_empty() {
            return;
        }
        for (size, b) in &mut self.0 {
            b.apply(0, transfers.borrowed.get(size).copied().unwrap_or_default());
        }
        transfers.borrowed.clear();
        for c in &transfers.chunks {
            self.0.entry(c.requested).or_default().apply(1, 0);
        }
        self.0.retain(|_, b| b.apply(2, 0));
    }
    pub fn recycle(&mut self, chunks: Vec<Chunk>) {
        for chunk in chunks {
            if let Some(b) = self.0.get_mut(&chunk.requested)
                && b.apply(3, 0)
            {
                b.free.push(chunk);
            }
        }
    }
}
impl Transfers {
    fn reserve(
        &mut self,
        device: &mut MetalDevice,
        len: usize,
        alignment: usize,
    ) -> Result<(Obj<dyn MTLBuffer>, usize), String> {
        let last = self.chunks.last();
        let mut p = [0; 5];
        let plan = |p: &mut [u64], bucket: bool, free: usize, used: usize| {
            gm_transfers::gm_transfers_reserve(
                len as u64,
                alignment as u64,
                self.cursor as u64,
                last.map_or(0, |b| b.buffer.length() as u64),
                last.is_some(),
                bucket,
                free as u64,
                used as u64,
                p,
            )
            .unwrap()
        };
        if plan(&mut p, false, 0, 0) == 0 {
            self.cursor = p[2] as usize;
            return Ok((last.unwrap().buffer.clone(), p[1] as usize));
        }
        let requested = p[0] as usize;
        let pool = device.belt.0.get(&requested);
        let used = self.borrowed.entry(requested).or_default();
        let choice = plan(&mut p, true, pool.map_or(0, |b| b.free.len()), *used);
        let chunk = match choice {
            2 => pool.unwrap().free[p[4] as usize].clone(),
            3 => {
                device.count.staging_allocations(1);
                Chunk {
                    buffer: shared(&device.raw, requested)?,
                    requested,
                }
            }
            _ => unreachable!(),
        };
        *used = p[3] as usize;
        self.cursor = p[2] as usize;
        let buffer = chunk.buffer.clone();
        self.chunks.push(chunk);
        Ok((buffer, p[1] as usize))
    }
}
