#[cfg(feature = "dev-reload")]
pub struct GenerationRing {
    state: [u32; 3],
    slots: Vec<Option<GenerationEntry>>,
}

#[cfg(feature = "dev-reload")]
pub type GenerationTuple = (u64, Arc<[u8]>, Arc<[u8]>);

#[cfg(feature = "dev-reload")]
impl GenerationRing {
    pub fn new(cap: usize) -> Self {
        let mut state = [0; 3];
        let size = ffi::tui_ring(&mut state, 0, cap.try_into().unwrap()).unwrap();
        Self {
            state,
            slots: std::iter::repeat_with(|| None)
                .take(size as usize)
                .collect(),
        }
    }

    pub fn push(&mut self, generation: u64, plan_bytes: Arc<[u8]>, ibc_bytes: Arc<[u8]>) {
        let slot = ffi::tui_ring(&mut self.state, 2, 0).unwrap() as u32;
        self.slots[slot as usize] = Some(GenerationEntry {
            generation,
            plan_bytes,
            ibc_bytes,
        });
    }

    pub fn current(&self) -> Option<&GenerationEntry> {
        let slot = ffi::tui_ring(&mut self.state.clone(), 1, 0).unwrap() as u32;
        self.slots.get(slot as usize)?.as_ref()
    }

    pub fn can_rollback(&self) -> bool {
        ffi::tui_ring(&mut self.state.clone(), 4, 0).unwrap() == 1
    }

    pub fn pop_to_previous(&mut self) -> Option<GenerationTuple> {
        let r = ffi::tui_ring(&mut self.state, 3, 0).unwrap();
        self.slots.get_mut((r >> 32) as usize)?.take();
        let prev = self.slots[r as u32 as usize].as_ref()?;
        Some((
            prev.generation,
            prev.plan_bytes.clone(),
            prev.ibc_bytes.clone(),
        ))
    }
}
