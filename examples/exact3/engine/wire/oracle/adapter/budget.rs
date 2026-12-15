use crate::ffi::*;
type Check = Result<(), BudgetError>;
pub(crate) fn status(r: WireResult) -> Check {
    if r.code == 0 {
        return Ok(());
    }
    Err(BudgetError {
        field: [
            "",
            "max_bytes",
            "max_text",
            "max_alloc_bytes",
            "max_items",
            "max_depth",
            "max_strings_bytes",
        ][r.code as usize],
        value: r.value as _,
        limit: r.limit as _,
    })
}
impl Default for DecodeBudget {
    fn default() -> Self {
        Self::preset(0)
    }
}
impl DecodeBudget {
    pub(crate) fn raw(&self) -> WireLimits {
        WireLimits {
            bytes: self.max_bytes as _,
            text: self.max_text as _,
            alloc: self.max_alloc_bytes as _,
            items: self.max_items as _,
            depth: self.max_depth as _,
        }
    }
    fn preset(id: u32) -> Self {
        let b = wire_defaults(id).unwrap();
        Self {
            max_bytes: b.bytes as _,
            max_text: b.text as _,
            max_alloc_bytes: b.alloc as _,
            max_items: b.items as _,
            max_depth: b.depth as _,
        }
    }
    pub fn sandboxed_widget() -> Self {
        Self::preset(1)
    }
    pub fn first_party_remote() -> Self {
        Self::preset(2)
    }
    pub fn check_bytes(&self, n: usize) -> Check {
        status(wire_check(1, n as _, 0, self.max_bytes as _).unwrap())
    }
    pub fn check_text(&self, n: usize) -> Check {
        status(wire_check(2, n as _, 0, self.max_text as _).unwrap())
    }
    pub fn check_alloc(&self, n: usize, m: usize) -> Check {
        status(wire_check(3, n as _, m as _, self.max_alloc_bytes as _).unwrap())
    }
    pub fn check_items(&self, n: usize, m: usize) -> Check {
        status(wire_check(4, n as _, m as _, self.max_items as _).unwrap())
    }
    pub fn check_depth(&self, n: usize) -> Check {
        status(wire_check(5, n as _, 0, self.max_depth as _).unwrap())
    }
    pub const fn track(self) -> CumulativeBudget {
        self.track_with_strings(self.max_alloc_bytes)
    }
    pub const fn track_with_strings(self, max: usize) -> CumulativeBudget {
        CumulativeBudget {
            limits: self,
            max: max as u64,
            counters: [0; 5],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CumulativeBudget {
    limits: DecodeBudget,
    max: u64,
    counters: [u64; 5],
}
impl CumulativeBudget {
    pub fn sandboxed_widget() -> Self {
        DecodeBudget::sandboxed_widget().track_with_strings(wire_string_limit(1).unwrap() as _)
    }
    pub fn first_party_remote() -> Self {
        DecodeBudget::first_party_remote().track_with_strings(wire_string_limit(2).unwrap() as _)
    }
    fn step(&mut self, f: u32, n: usize, m: usize) -> Check {
        status(
            wire_step(
                &self.limits.raw(),
                self.max,
                &mut self.counters,
                f,
                n as _,
                m as _,
            )
            .unwrap(),
        )
    }
    pub fn charge_bytes(&mut self, n: usize) -> Check {
        self.step(1, n, 0)
    }
    pub fn charge_string(&mut self, n: usize, m: usize) -> Check {
        self.step(6, n, m)
    }
    pub fn charge_alloc(&mut self, n: usize, m: usize) -> Check {
        self.step(3, n, m)
    }
    pub fn charge_items(&mut self, n: usize, m: usize) -> Check {
        self.step(4, n, m)
    }
    pub fn enter_depth(&mut self) -> Check {
        self.step(5, 0, 0)
    }
    pub fn exit_depth(&mut self) {
        self.step(7, 0, 0).unwrap()
    }
    pub const fn alloc_used(&self) -> usize {
        self.counters[1] as _
    }
    pub const fn items_used(&self) -> usize {
        self.counters[2] as _
    }
    pub const fn strings_used(&self) -> usize {
        self.counters[3] as _
    }
}
