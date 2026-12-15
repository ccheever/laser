// Accessors for synchronous loans of already checked data.
impl<'a> AnimationClip<'a> {
    pub fn k_slices(self) -> (&'a [u8], &'a [u8]) {
        (self.curves, self.keys)
    }
}
impl<'a> AnimatedModel<'a> {
    pub fn k_slices(self) -> (&'a [u8], &'a [u8]) {
        (self.sections[0], self.sections[1])
    }
}
