impl KernelMetricsEntry {
    fn update(&self, action: u32, value: u64, mut error: Option<String>) {
        let mut cell = [0];
        for step in 0.. {
            match ffi::tui_metric(action, step, value, &mut cell).unwrap() {
                0 => return,
                1 => self.is_vm.store(cell[0] != 0, Ordering::Release),
                2 => self.generation.store(cell[0], Ordering::Release),
                6 => self.last_us.store(cell[0], Ordering::Relaxed),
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
        let mut cursor = [0; 4];
        let size = g.names.len().try_into().unwrap();
        let mut out = Vec::new();
        let (mut name, mut is_vm, mut generation, mut last_ms, mut last_error) =
            (String::new(), false, 0, 0.0, None);
        loop {
            let cmd = ffi::tui_snapshot(&g.ends, size, &mut cursor).unwrap();
            let entry = || &g.entries[cursor[0] as usize];
            match cmd {
                0 => return out,
                1 => {
                    name = std::str::from_utf8(&g.names[cursor[2] as usize..cursor[3] as usize])
                        .unwrap()
                        .to_owned();
                    cursor[3] = 0;
                }
                2 => is_vm = entry().is_vm.load(Ordering::Acquire),
                3 => generation = entry().generation.load(Ordering::Acquire),
                4 => last_ms = ffi::tui_metric_ms(entry().last_us.load(Ordering::Relaxed)).unwrap(),
                5 => last_error = entry().last_error(),
                6 => out.push(KernelOverrideSnapshot {
                    name: std::mem::take(&mut name),
                    is_vm,
                    generation,
                    last_ms,
                    last_error: last_error.take(),
                }),
                7 => continue,
                _ => unreachable!(),
            }
        }
    }
}
