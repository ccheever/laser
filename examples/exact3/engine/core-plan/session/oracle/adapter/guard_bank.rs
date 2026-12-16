// The state owns the registered Port. Views only identify which
// bank the route evaluator should borrow during this synchronous call.
pub(super) struct GuardView<'a> {
    port: &'a Port,
    pending: bool,
}

impl Port {
    fn guard_call(&self, op: u32, a: u64, b: u64) -> Result<u64, exact_core::CoreFault> {
        let mut msg = [0; 10];
        msg[0] = a;
        msg[1] = b;
        match self.call(op, &mut msg) {
            0 => Ok(msg[0]),
            6 => Err(exact_core::CoreFault::AllocationRefused),
            _ => Err(exact_core::CoreFault::InvalidPlan),
        }
    }

    pub(super) fn guard_view(&self) -> GuardView<'_> {
        GuardView { port: self, pending: false }
    }
}

impl GuardView<'_> {
    pub(super) fn contains(&self, id: &usize) -> bool {
        self.port.guard_call(163, *id as u64, u64::from(self.pending)).unwrap() != 0
    }

    pub(super) fn insert(&self, id: usize) -> Result<(), exact_core::CoreFault> {
        self.port.guard_call(if self.pending { 162 } else { 160 }, id as u64, 0).map(drop)
    }

    pub(super) fn clear(&self) {
        self.port.guard_call(165, 0, 0).unwrap();
    }
}

pub(super) struct GuardTurn {
    port: Port,
    open: bool,
}

impl GuardTurn {
    pub(super) fn new(port: &Port) -> Self {
        Self { port: port.clone(), open: false }
    }

    pub(super) fn begin(&mut self, reset: bool, guarded: bool) -> Result<GuardView<'_>, exact_core::CoreFault> {
        self.port.guard_call(161, u64::from(reset), u64::from(guarded))?;
        self.open = true;
        Ok(GuardView { port: &self.port, pending: true })
    }

    pub(super) fn commit(&mut self) {
        self.port.guard_call(164, 1, 0).unwrap();
        self.open = false;
    }
}

impl Drop for GuardTurn {
    fn drop(&mut self) {
        if self.open {
            self.port.guard_call(164, 0, 0).unwrap();
        }
    }
}
