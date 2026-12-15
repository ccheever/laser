// The adapter lends contiguous storage for signed layout distances.
// K chooses the key, growth, initialization and merge policy.
#[derive(Default)]
struct Distances(Vec<i64>);
impl Distances {
    fn get(&self, key: &usize) -> Option<i64> {
        let n = k::gd_frame_shared(&self.0, *key as u64).unwrap();
        (n != i64::MAX).then_some(n)
    }
    fn insert(&mut self, key: usize, value: i64) {
        let old = self.0.len() as u32;
        let r = k::gd_frame_store(&mut self.0, old, key as u64, value).unwrap();
        assert_ne!(r, 0);
        if r != 1 {
            self.0.resize((r - 1) as usize, 0);
            assert_eq!(
                k::gd_frame_store(&mut self.0, old, key as u64, value).unwrap(),
                1
            );
        }
    }
    fn clear(&mut self) {
        self.0 = Vec::new();
    }
}

// Each entry is an opaque layout object. K lends one slot for each
// append or removal. A consumed slot can never be read twice.
#[derive(Default)]
struct Forwarded {
    range: [u64; 2],
    slots: Vec<Option<OutOfFlow>>,
}
impl Forwarded {
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn len(&self) -> usize {
        (self.range[1] - self.range[0]) as usize
    }
    fn capacity(&self) -> usize {
        self.slots.capacity()
    }
    fn clear(&mut self) {
        self.range = [0; 2];
        self.slots.clear();
    }
    fn shrink_to(&mut self, n: usize) {
        self.slots.shrink_to(n);
    }
    #[allow(dead_code)]
    fn reserve_exact(&mut self, n: usize) {
        self.slots.reserve_exact(n);
    }
    fn push_back(&mut self, value: OutOfFlow) {
        let pos = k::gd_frame_queue(&mut self.range, 1, self.slots.len() as u64).unwrap();
        assert_ne!(pos, 0);
        let len = k::gd_frame_capacity(self.slots.len() as u64, pos).unwrap();
        self.slots.resize_with(len as usize, || None);
        assert!(self.slots[pos as usize - 1].replace(value).is_none());
    }
    fn pop_front(&mut self) -> Option<OutOfFlow> {
        let pos = k::gd_frame_queue(&mut self.range, 0, self.slots.len() as u64).unwrap();
        pos.checked_sub(1)
            .map(|i| self.slots[i as usize].take().unwrap())
    }
}
fn transition(
    phase: &mut Phase,
    index: &mut usize,
    event: u32,
    arg: usize,
    count: usize,
    flow: bool,
) {
    let mut state = [0, 0, 0, *index as u64];
    assert_eq!(
        k::gd_frame_transition(event, arg as u64, count as u64, flow as u32, &mut state).unwrap(),
        1
    );
    *index = state[3] as usize;
    *phase = match state[0] {
        0 => return,
        1 => Phase::PrepareRepeat(state[1] as usize),
        2 => Phase::Place,
        3 => Phase::Size(state[1] as usize),
        4 => Phase::ReviewInline,
        5 => Phase::Layout,
        6 => Phase::Position,
        7 => Phase::Forward(state[1] as usize, state[2] != 0),
        8 => Phase::OutOfFlow,
        9 => Phase::Publish,
        10 => Phase::Release,
        _ => unreachable!(),
    };
}
fn repeat_flags(cs: &BoxStyle) -> u32 {
    let [col, row] = cs
        .grid_container
        .auto_repeat
        .each_ref()
        .map(|r| r.as_ref().map_or(0, |r| 1 + r.fit as u32));
    k::gd_frame_start(cs.is_scroll_container() as u32, col, row).unwrap()
}

fn request_slot<T>(
    op: u32,
    i: usize,
    total: usize,
    items: &mut Vec<T>,
    held: bool,
) -> (usize, bool) {
    let mut plan = [0; 2];
    let code = k::gd_frame_slot(
        op,
        i as u64,
        total as u64,
        items.len() as u64,
        items.capacity() as u64,
        held as u32,
        &mut plan,
    )
    .unwrap();
    assert_ne!(code, 0);
    if plan[0] != 0 {
        items.reserve_exact(plan[0] as usize);
    }
    (plan[1] as usize, code == 2)
}
fn scroll_flags(w: Writing) -> [bool; 2] {
    let flags = k::gd_frame_scroll_axes(w.mode as u32, w.direction as u32).unwrap();
    [flags & 1 != 0, flags & 2 != 0]
}
