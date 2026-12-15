impl ScrollContent {
    pub fn fx_bounds(&self) -> [i64; 4] {
        self.bounds
    }
    pub fn fx_update(&mut self, bounds: [i64; 4], _extra: u32) {
        self.bounds = bounds;
        #[cfg(debug_assertions)]
        {
            self.visits += _extra;
        }
    }
}
