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
        let mut record = |source, (kind, bytes)| {
            assert!(k::gm_memory(&mut totals, source, kind, bytes).unwrap());
        };
        for object in self.resources.values() {
            record(1, observe(object));
        }
        record(0, (0, self.raw.currentAllocatedSize() as u64));
        record(2, (0, self.belt.idle_bytes()));
        record(3, (0, self.indirect.idle_bytes()));
        for f in &self.flight {
            record(4, (0, f.transfers.held_bytes()));
        }
        for (_, object) in &self.retired {
            record(5, observe(object));
        }
        for layer in self.layers.values() {
            if let Some(snapshot) = layer.snapshot.as_deref() {
                record(6, (0, size(snapshot)));
            }
        }
        record(7, (0, size(&*self.zeros)));
        let [device, textures, buffers, belt_idle, in_flight, retired, snapshots, zeros] = totals;
        MetalMemory {device, textures, buffers, belt_idle, in_flight, retired, snapshots, zeros}
    }
}
