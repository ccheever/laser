#[derive(Clone)]
struct Keys([i32; 193]);
impl Default for Keys {
    fn default() -> Self {
        Self([0; 193])
    }
}
impl Keys {
    fn len(&self) -> usize {
        self.0[0] as usize
    }
}
