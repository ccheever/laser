// The host owns the actual VM resources. K returns the permutation to
// apply before the first reentrant call, including the retained suffix.
struct TuiRoots<T> {
    role: u32,
    keys: Vec<u64>,
    slots: Vec<Option<T>>,
}

impl<T> TuiRoots<T> {
    fn new(role: u32) -> Self {
        Self {
            role,
            keys: Vec::new(),
            slots: Vec::new(),
        }
    }

    fn add(&mut self, key: u64, resource: T) {
        self.keys.push(key);
        self.slots.push(Some(resource));
    }

    fn take(&mut self, key: u64) -> Vec<T> {
        let mut order = vec![0; self.keys.len()];
        let n = ffi::tui_hot_take(&mut self.keys, self.role, key, &mut order).unwrap() as usize;
        let (ready, kept) = order.split_at(n);
        let mut old = std::mem::take(&mut self.slots);
        let ready = ready
            .iter()
            .map(|&i| old[i as usize].take().unwrap())
            .collect();
        self.slots = kept.iter().map(|&i| old[i as usize].take()).collect();
        self.keys.truncate(kept.len());
        ready
    }
}

fn hot_init(enabled: bool) -> [u64; 5] {
    let mut state = [0; 5];
    assert_eq!(
        ffi::tui_hot_step(&mut state, 0, u64::from(enabled)).unwrap(),
        0
    );
    state
}

impl HotReloadCtx {
    fn step(&mut self, op: u32, value: u64) -> u32 {
        let action = ffi::tui_hot_step(&mut self.session, op, value).unwrap();
        assert_ne!(action, u32::MAX);
        action
    }
}

fn request(op: u16) -> (u32, u64) {
    let code = match op {
        OP_HOT_APPLY => 7,
        OP_HOT_ROLLBACK => 8,
        OP_HOT_RESET_KERNEL => 9,
        _ => unreachable!(),
    };
    HOT_CTX.with(|c| {
        let mut b = c.borrow_mut();
        let ctx = b.as_mut().expect("HOT_CTX");
        (ctx.step(code, 0), ctx.session[4])
    })
}
