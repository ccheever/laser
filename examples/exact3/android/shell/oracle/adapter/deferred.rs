#[derive(Clone)]
struct Deferred([u64; 193]);
impl Default for Deferred {
    fn default() -> Self {
        Self([0; 193])
    }
}
impl Deferred {
    fn is_empty(&self) -> bool {
        self.0[0] == 0
    }
    fn len(&self) -> usize {
        self.0[0] as usize
    }
    fn push_back(&mut self, (focused, input, wall): (bool, u64, u64)) {
        assert!(ash::ash_deferred(&mut self.0, focused, input, wall).unwrap());
    }
    fn iter(&self) -> impl Iterator<Item = (bool, u64, u64)> + '_ {
        (0..u32::try_from(self.0[0]).unwrap()).map(|i| {
            let at = ash::ash_focus_slot(&self.0, i).unwrap() as usize;
            (self.0[at] != 0, self.0[at + 1], self.0[at + 2])
        })
    }
}
