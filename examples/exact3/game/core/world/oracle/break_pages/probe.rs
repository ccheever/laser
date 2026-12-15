// Expose the queue before hierarchy filtering in private test copies.
impl World {
    pub fn queued_breaks(&mut self, count: usize) -> Vec<Entity> {
        self.hier.breaks.get_mut().drain(..).take(count).collect()
    }
}
