type Wake = Arc<dyn Fn() + Send + Sync>;
fn acquire<T>(mutex: &Mutex<T>, cues: Option<usize>) -> Option<std::sync::MutexGuard<'_, T>> {
    match ash::ash_inbox_io(0, cues.is_some(), cues.unwrap_or(0) as u64, false).unwrap() {
        0 => None,
        1 => Some(mutex.lock().unwrap_or_else(|e| e.into_inner())),
        _ => unreachable!(),
    }
}
fn release<T>(guard: std::sync::MutexGuard<'_, T>, count: Option<u32>, wake: Option<Wake>) {
    let step = |i| {
        ash::ash_inbox_io(
            i,
            count.is_some(),
            count.unwrap_or(0) as u64,
            wake.is_some(),
        )
        .unwrap()
    };
    assert_eq!(step(1), 2);
    drop(guard);
    if step(2) == 3 {
        wake.unwrap()();
    }
}
struct HapticState {
    ring: [u32; 98],
    on_available: Option<Arc<dyn Fn() + Send + Sync>>,
}
#[derive(Clone)]
pub struct HapticInbox(Arc<Mutex<HapticState>>);
impl Default for HapticInbox {
    fn default() -> Self {
        Self::new()
    }
}
impl HapticInbox {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(HapticState {
            ring: [0; 98],
            on_available: None,
        })))
    }
    pub fn with_notify(notify: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self(Arc::new(Mutex::new(HapticState {
            ring: [0; 98],
            on_available: Some(notify),
        })))
    }
    pub fn push_batch(&self, cues: &[HapticCue]) -> usize {
        let mut packet = [[0u32; 3]; MAX_PENDING_HAPTICS];
        for (dst, cue) in packet.iter_mut().zip(cues) {
            *dst = [
                cue.kind.into(),
                cue.intensity.to_bits(),
                cue.sharpness.to_bits(),
            ];
        }
        let Some(mut guard) = acquire(&self.0, Some(cues.len())) else {
            return 0;
        };
        let count = ash::ash_haptic(
            &mut guard.ring,
            false,
            cues.len() as u64,
            packet.as_flattened_mut(),
        )
        .unwrap();
        let notify = guard.on_available.clone();
        release(guard, Some(count), notify);
        count as usize
    }
    pub fn drain_into(&self, out: &mut Vec<HapticCue>, limit: usize) -> usize {
        let mut packet = [[0u32; 3]; MAX_PENDING_HAPTICS];
        out.clear();
        let mut guard = acquire(&self.0, None).unwrap();
        let count = ash::ash_haptic(
            &mut guard.ring,
            true,
            limit as u64,
            packet.as_flattened_mut(),
        )
        .unwrap();
        release(guard, None, None);
        out.extend(packet[..count as usize].iter().map(|v| HapticCue {
            kind: v[0] as u8,
            intensity: f32::from_bits(v[1]),
            sharpness: f32::from_bits(v[2]),
        }));
        out.len()
    }
    pub fn len(&self) -> usize {
        acquire(&self.0, None).unwrap().ring[1] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
struct State {
    q: Vec<u64>,
    slots: Vec<Vec<u8>>,
    wake: Option<Arc<dyn Fn() + Send + Sync>>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            q: vec![0; MAX_POSTS + 8],
            slots: vec![Vec::new(); MAX_POSTS],
            wake: None,
        }
    }
}
impl State {
    fn store(&mut self, slot: usize, text: &str) {
        let page = &mut self.slots[slot];
        page.clear();
        let mut transfer = ash::AshTransfer::default();
        let mut copied = 0;
        loop {
            match ash::ash_chunk(&mut transfer, text.len() as u64, copied).unwrap() {
                0 => return,
                1 => {
                    let range = transfer.start as usize..transfer.end as usize;
                    page.resize(range.end, 0);
                    copied = ash::ash_text_store(&text.as_bytes()[range.clone()], &mut page[range])
                        .unwrap();
                }
                _ => unreachable!("incomplete post transfer"),
            }
        }
    }
    fn slot(&self, i: u32) -> usize {
        ash::ash_slot(self.q[7], i, u32::try_from(self.slots.len()).unwrap()).unwrap() as usize
    }
    fn notify(&self) -> Option<Arc<dyn Fn() + Send + Sync>> {
        self.wake.clone().filter(|_| self.q[5] != 0)
    }
}
#[derive(Clone, Default)]
pub struct PostInbox {
    state: Arc<Mutex<State>>,
}
impl PostInbox {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn try_push(&self, at_ns: u64, text: Box<str>) -> PostStatus {
        let mut g = acquire(&self.state, None).unwrap();
        match ash::ash_post(&mut g.q, 0, text.len() as u64, at_ns, false).unwrap() {
            0 => {}
            1 => return PostStatus::Full,
            2 => return PostStatus::Oversized,
            3 => return PostStatus::Closed,
            _ => unreachable!(),
        }
        let slot = g.slot(0);
        g.store(slot, &text);
        let wake = g.notify();
        release(g, None, wake);
        PostStatus::Accepted
    }
    pub fn push(&self, at_ns: u64, text: Box<str>) -> bool {
        self.try_push(at_ns, text) == PostStatus::Accepted
    }
    pub fn close(&self) {
        let mut g = acquire(&self.state, None).unwrap();
        assert_eq!(ash::ash_post(&mut g.q, 1, 0, 0, false).unwrap(), 0);
        for i in 0..u32::try_from(g.q[6]).unwrap() {
            let slot = g.slot(i);
            g.slots[slot] = Vec::new();
        }
        g.wake = None;
    }
    pub fn set_wake(&self, wake: Arc<dyn Fn() + Send + Sync>) {
        let mut g = acquire(&self.state, None).unwrap();
        if ash::ash_post(&mut g.q, 2, 0, 0, false).unwrap() != 0 {
            return;
        }
        g.wake = Some(wake);
        let wake = g.notify();
        release(g, None, wake);
    }
    pub fn take_batch(&self, out: &mut Vec<(u64, Box<str>)>) {
        let mut g = acquire(&self.state, None).unwrap();
        let op = if cfg!(debug_assertions) { 3 } else { 6 };
        let status = ash::ash_post(&mut g.q, op, 0, 0, false).unwrap();
        if status == 4 {
            debug_assert_eq!(
                g.q[2], 0,
                "finish_batch must complete before next take_batch"
            );
        }
        for i in 0..u32::try_from(g.q[6]).unwrap() {
            let slot = g.slot(i);
            out.push((
                g.q[8 + slot],
                String::from_utf8(std::mem::take(&mut g.slots[slot]))
                    .unwrap()
                    .into_boxed_str(),
            ));
        }
    }
    pub fn finish_batch(&self, unsent: Vec<(u64, Box<str>)>, rearm_wake: bool) {
        let mut g = acquire(&self.state, None).unwrap();
        let n = unsent.len() as u64;
        let growth = ash::ash_post_grow(&g.q, n).unwrap();
        assert_ne!(growth, u64::MAX, "returned posts exceed the K slice length");
        let growth = usize::try_from(growth).unwrap();
        if growth != 0 {
            let mut words = vec![0; growth + 8];
            let mut slots = vec![Vec::new(); growth];
            for i in 0.. {
                let index = ash::ash_rehome(&g.q, &mut words, i).unwrap();
                if index == u32::MAX {
                    break;
                }
                slots[i as usize] = std::mem::take(&mut g.slots[index as usize]);
            }
            g.slots = slots;
            g.q = words;
        }
        let status = ash::ash_post(&mut g.q, 4, n, 0, rearm_wake).unwrap();
        for (i, (stamp, text)) in (0..u32::try_from(g.q[6]).unwrap()).zip(unsent) {
            let slot = ash::ash_return_stamp(&mut g.q, i, stamp).unwrap() as usize;
            g.store(slot, &text);
        }
        debug_assert!(
            status != 5,
            "assertion failed: guard.queue.len() <= MAX_POSTS"
        );
        let wake = g.notify();
        release(g, None, wake);
    }
    pub fn occupied(&self) -> usize {
        ash::ash_occupied(&acquire(&self.state, None).unwrap().q).unwrap() as usize
    }
}
