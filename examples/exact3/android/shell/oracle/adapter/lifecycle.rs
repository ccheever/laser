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
    refused_losses: u8,
    pub(super) thermal_revision: u64,
    pub(super) thermal: [u64; 3],
    pub(super) closed: bool,
}
impl Default for LifecycleInbox {
    fn default() -> Self {
        Self {
            words: Arc::new([0; 270]),
            refused_losses: 0,
            thermal_revision: 0,
            thermal: [0; 3],
            closed: false,
        }
    }
}
impl LifecycleInbox {
    pub(super) fn thermal_callback(&self) -> Option<i32> {
        (self.thermal[1] != 0).then_some(self.thermal[2] as i32)
    }
    pub(super) fn post(&mut self, edge: Lifecycle, at_ns: u64, input_ns: u64) -> (bool, bool) {
        let (tag, payload) = pack(edge);
        let q = Arc::make_mut(&mut self.words);
        q[2] = self.refused_losses as u64;
        q[4] = self.closed as u64;
        let result = ash::ash_lifecycle(q, tag, payload, at_ns, input_ns).unwrap();
        self.closed = q[4] != 0;
        self.refused_losses = u8::try_from(q[2]).unwrap();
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
        let overflow = ash::ash_take_lifecycle(q, &mut batch).unwrap();
        self.refused_losses = u8::try_from(q[2]).unwrap();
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
