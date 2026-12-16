#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    include!(concat!(env!("GM_WORK"), "/abi/gm_accounting.rs"));
}

// These are raw observations. K selects the slot and the projection to
// charge, including whether to observe the same retired object again.
fn observe(o: &Object) -> (u32, u64) {
    match o {
        Object::Buffer(b) => (0, size(&**b)),
        Object::Texture(t) => (1, size(&*t.raw)),
        _ => (2, 0),
    }
}
impl MetalDevice {
    pub fn memory(&self) -> MetalMemory {
        let mut totals = [0; 8];
        let mut walk = k::GmMemoryWalk::default();
        let marks = &self.resources.marks;
        let mut buckets = self.belt.0.values();
        let mut bucket = None;
        let mut layers = self.layers.values();
        let mut request = k::gm_account_open(&mut walk, marks).unwrap();
        loop {
            let i = walk.item as usize;
            let flight = || &self.flight[walk.flight as usize].transfers;
            let item = match request {
                0 => Some((0, self.raw.currentAllocatedSize() as u64)),
                1 => self.resources.handles[walk.slot as usize].as_ref().map(observe),
                2 => {
                    bucket = buckets.next();
                    bucket.map(|_| (0, 0))
                }
                12 => bucket.unwrap().free.get(i).map(|c| (0, size(&*c.buffer))),
                3 => self.indirect.free.get(i).map(|b| (0, size(&**b))),
                4 => self.flight.get(walk.flight as usize).map(|_| (0, 0)),
                13 => flight().chunks.get(i).map(|c| (0, size(&*c.buffer))),
                14 => flight().indirect_scratch.get(i).map(|b| (0, size(&**b))),
                15 => flight().reads.get(i).map(|r| (0, size(&**r.buffer()))),
                5 | 10 | 11 => self.retired.get(i).map(|(_, o)| observe(o)),
                6 => layers.next().map(|layer| match layer.snapshot.as_deref() {
                    Some(texture) => (1, size(texture)),
                    None => (2, 0),
                }),
                7 => Some((0, size(&*self.zeros))),
                8 => break,
                _ => unreachable!("invalid memory completion"),
            };
            let (kind, bytes) = item.unwrap_or_default();
            request = k::gm_account_reply(&mut walk, &mut totals, marks, item.is_some(), kind, bytes)
                .unwrap();
        }
        let [device, textures, buffers, belt_idle, in_flight, retired, snapshots, zeros] = totals;
        MetalMemory { device, textures, buffers, belt_idle, in_flight, retired, snapshots, zeros }
    }
}
