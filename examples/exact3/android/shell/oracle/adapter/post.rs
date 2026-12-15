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
        let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let count = ash::ash_haptic(
            &mut guard.ring,
            false,
            cues.len() as u64,
            packet.as_flattened_mut(),
        )
        .unwrap();
        let notify = guard.on_available.clone();
        drop(guard);
        if count != 0 {
            if let Some(wake) = notify {
                wake();
            }
        }
        count as usize
    }
    pub fn drain_into(&self, out: &mut Vec<HapticCue>, limit: usize) -> usize {
        let mut packet = [[0u32; 3]; MAX_PENDING_HAPTICS];
        let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let count = ash::ash_haptic(
            &mut guard.ring,
            true,
            limit as u64,
            packet.as_flattened_mut(),
        )
        .unwrap();
        drop(guard);
        out.clear();
        out.extend(packet[..count as usize].iter().map(|v| HapticCue {
            kind: v[0] as u8,
            intensity: f32::from_bits(v[1]),
            sharpness: f32::from_bits(v[2]),
        }));
        out.len()
    }
    pub fn len(&self) -> usize {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).ring[1] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
struct State {
    q: [u64; 136],
    slots: [Option<Box<str>>; MAX_POSTS],
    wake: Option<Arc<dyn Fn() + Send + Sync>>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            q: [0; 136],
            slots: std::array::from_fn(|_| None),
            wake: None,
        }
    }
}
impl State {
    fn slot(&self, i: u32) -> usize {
        ash::ash_slot(self.q[7], i).unwrap() as usize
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
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        match ash::ash_post(&mut g.q, 0, text.len() as u64, at_ns, false).unwrap() {
            0 => {}
            1 => return PostStatus::Full,
            2 => return PostStatus::Oversized,
            3 => return PostStatus::Closed,
            _ => unreachable!(),
        }
        let slot = g.slot(0);
        g.slots[slot] = Some(text);
        let wake = g.notify();
        drop(g);
        if let Some(wake) = wake {
            wake()
        }
        PostStatus::Accepted
    }
    pub fn push(&self, at_ns: u64, text: Box<str>) -> bool {
        self.try_push(at_ns, text) == PostStatus::Accepted
    }
    pub fn close(&self) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(ash::ash_post(&mut g.q, 1, 0, 0, false).unwrap(), 0);
        for i in 0..g.q[6] as u32 {
            let slot = g.slot(i);
            g.slots[slot] = None;
        }
        g.wake = None;
    }
    pub fn set_wake(&self, wake: Arc<dyn Fn() + Send + Sync>) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if ash::ash_post(&mut g.q, 2, 0, 0, false).unwrap() != 0 {
            return;
        }
        g.wake = Some(wake);
        let wake = g.notify();
        drop(g);
        if let Some(wake) = wake {
            wake()
        }
    }
    pub fn take_batch(&self, out: &mut Vec<(u64, Box<str>)>) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(ash::ash_post(&mut g.q, 3, 0, 0, false).unwrap(), 0);
        for i in 0..g.q[6] as u32 {
            let slot = g.slot(i);
            out.push((g.q[8 + slot], g.slots[slot].take().unwrap()));
        }
    }
    pub fn finish_batch(&self, unsent: Vec<(u64, Box<str>)>, rearm_wake: bool) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(
            ash::ash_post(&mut g.q, 4, unsent.len() as u64, 0, rearm_wake).unwrap(),
            0
        );
        for (i, (stamp, text)) in (0..g.q[6] as u32).zip(unsent) {
            let slot = g.slot(i);
            g.q[8 + slot] = stamp;
            g.slots[slot] = Some(text);
        }
        let wake = g.notify();
        drop(g);
        if let Some(wake) = wake {
            wake()
        }
    }
    pub fn occupied(&self) -> usize {
        ash::ash_occupied(&self.state.lock().unwrap_or_else(|e| e.into_inner()).q).unwrap() as usize
    }
}
