#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    include!(concat!(env!("GM_WORK"), "/abi/memory.rs"));
}

// The object union and the native resource pointer only exist on the host.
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
        let mut live = self.resources.values();
        let mut flights = self.flight.iter();
        let mut retired = self.retired.iter();
        let mut layers = self.layers.values();
        let mut held = None;
        let mut request = k::gm_memory_begin().unwrap();
        loop {
            let item = match request {
                0 => Some((0, self.raw.currentAllocatedSize() as u64)),
                1 => live.next().map(observe),
                2 => Some((0, self.belt.idle_bytes())),
                3 => Some((0, self.indirect.idle_bytes())),
                4 => flights.next().map(|f| (0, f.transfers.held_bytes())),
                5 => {
                    held = retired.next().map(|(_, object)| object);
                    held.map(observe)
                }
                10 | 11 => held.take().map(observe),
                6 => layers.next().map(|layer| match layer.snapshot.as_deref() {
                    Some(texture) => (1, size(texture)),
                    None => (2, 0),
                }),
                7 => Some((0, size(&*self.zeros))),
                8 => break,
                _ => unreachable!("invalid memory completion"),
            };
            let (kind, bytes) = item.unwrap_or_default();
            request = k::gm_memory(&mut totals, request, item.is_some(), kind, bytes).unwrap();
        }
        let [
            device,
            textures,
            buffers,
            belt_idle,
            in_flight,
            retired,
            snapshots,
            zeros,
        ] = totals;
        MetalMemory {
            device,
            textures,
            buffers,
            belt_idle,
            in_flight,
            retired,
            snapshots,
            zeros,
        }
    }
}
