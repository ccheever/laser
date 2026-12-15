impl KernelMetricsEntry {
    fn update(&self, action: u32, value: u64, mut error: Option<String>) {
        let mut cell = [0];
        for step in 0.. {
            match ffi::tui_metric(action, step, value, &mut cell).unwrap() {
                0 => return,
                1 => self.is_vm.store(cell[0] != 0, Ordering::Release),
                2 => self.generation.store(cell[0], Ordering::Release),
                3 if action == 2 => self.last_us.store(cell[0], Ordering::Relaxed),
                3 => self.last_us.store(cell[0], Ordering::Release),
                4 => {
                    *self.last_error.lock().unwrap() = [None, error.take()][cell[0] as usize].take()
                }
                _ => unreachable!(),
            }
        }
    }

    pub fn set_vm_active(&self, generation: u64) {
        self.update(1, generation, None);
    }
    pub fn record_call_us(&self, us: u64) {
        self.update(2, us, None);
    }
    pub fn set_fault(&self, err: String) {
        self.update(3, 1, Some(err));
    }
    pub fn set_aot_active(&self) {
        self.update(4, 0, None);
    }
    pub fn last_error(&self) -> Option<String> {
        self.last_error.lock().unwrap().clone()
    }
}

#[derive(Default)]
struct Slots {
    names: Vec<u8>,
    ends: Vec<u32>,
    entries: Vec<Arc<KernelMetricsEntry>>,
}

#[derive(Default)]
pub struct KernelMetricsRegistry {
    slots: Mutex<Slots>,
}

impl KernelMetricsRegistry {
    pub fn entry(&self, name: &str) -> Arc<KernelMetricsEntry> {
        let mut guard = self.slots.lock().unwrap();
        let Slots {
            names,
            ends,
            entries,
        } = &mut *guard;
        let found = ffi::tui_metric_index(names, ends, name.as_bytes()).unwrap();
        let at = found as u32;
        if found >> 32 == 0 {
            let item = Arc::new(KernelMetricsEntry::default());
            entries.reserve(1);
            names.resize(names.len() + name.len(), 0);
            ends.push(0);
            assert!(ffi::tui_metric_insert(names, ends, name.as_bytes(), at).unwrap());
            entries.insert(at as usize, item);
        }
        entries[at as usize].clone()
    }

    pub fn snapshot(&self) -> Vec<KernelOverrideSnapshot> {
        let g = self.slots.lock().unwrap();
        let mut start = 0;
        g.entries
            .iter()
            .zip(&g.ends)
            .map(|(e, &end)| {
                let name = std::str::from_utf8(&g.names[start..end as usize])
                    .unwrap()
                    .to_string();
                start = end as usize;
                KernelOverrideSnapshot {
                    name,
                    is_vm: e.is_vm.load(Ordering::Acquire),
                    generation: e.generation.load(Ordering::Acquire),
                    last_ms: ffi::tui_metric_ms(e.last_us.load(Ordering::Relaxed)).unwrap(),
                    last_error: e.last_error(),
                }
            })
            .collect()
    }
}
