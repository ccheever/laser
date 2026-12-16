pub(super) fn pack(edge: Lifecycle) -> (u32, u64) {
    match edge {
        Lifecycle::Start => (0, 0),
        Lifecycle::Stop => (1, 0),
        Lifecycle::Pause => (2, 0),
        Lifecycle::Resume => (3, 0),
        Lifecycle::Destroy => (4, 0),
        Lifecycle::WindowFocus(false) => (5, 0),
        Lifecycle::WindowFocus(true) => (6, 0),
        Lifecycle::TrimMemory(v) => (7, v as u64),
        Lifecycle::Thermal(v) => (8, v as u64),
    }
}
fn unpack(tag: u64, v: u64) -> Lifecycle {
    match tag {
        0 => Lifecycle::Start,
        1 => Lifecycle::Stop,
        2 => Lifecycle::Pause,
        3 => Lifecycle::Resume,
        4 => Lifecycle::Destroy,
        5 => Lifecycle::WindowFocus(false),
        6 => Lifecycle::WindowFocus(true),
        7 => Lifecycle::TrimMemory(v as i32),
        8 => Lifecycle::Thermal(v as i32),
        _ => unreachable!(),
    }
}
#[derive(Clone)]
pub(super) struct LifecycleInbox {
    words: Arc<[u64; 270]>,
    pub(super) state: ash::AshInbox,
}
impl std::ops::Deref for LifecycleInbox {
    type Target = ash::AshInbox;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}
impl std::ops::DerefMut for LifecycleInbox {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}
impl Default for LifecycleInbox {
    fn default() -> Self {
        Self {
            words: Arc::new([0; 270]),
            state: ash::AshInbox {
                refused_losses: 0,
                thermal_revision: 0,
                closed: false,
                has_reading: false,
                reading: 0,
            },
        }
    }
}
impl LifecycleInbox {
    pub(super) fn thermal_callback(&self) -> Option<i32> {
        self.has_reading.then_some(self.reading as i32)
    }
    pub(super) fn post(&mut self, edge: Lifecycle, at_ns: u64, input_ns: u64) -> (bool, bool) {
        let (tag, payload) = pack(edge);
        let q = Arc::make_mut(&mut self.words);
        let result = ash::ash_enqueue(&mut self.state, q, tag, payload, at_ns, input_ns).unwrap();
        (result == 2, result != 0)
    }
    pub(super) fn pending(&self) -> bool {
        self.words[1] != 0 || self.words[5] != 0
    }
    pub(super) fn revokes_hold(&self) -> bool {
        self.closed || self.words[3] != 0
    }
    pub(super) fn take(&mut self, mut apply: impl FnMut(&Edge)) -> usize {
        let mut batch = [0; 265];
        let q = Arc::make_mut(&mut self.words);
        let overflow = ash::ash_drain_edges(&mut self.state, q, &mut batch).unwrap();
        for r in batch[1..].chunks_exact(4).take(batch[0] as usize) {
            apply(&Edge {
                stamp: StampedLifecycle {
                    edge: unpack(r[0] & 15, r[1]),
                    at_ns: r[2],
                    input_ns: r[3],
                },
                accepted: r[0] & 16 != 0,
            });
        }
        overflow as usize
    }
    pub(super) fn delivered(&mut self, count: usize) {
        let q = Arc::make_mut(&mut self.words);
        assert!(ash::ash_delivered(q, u32::try_from(count).unwrap()).unwrap());
    }
}
