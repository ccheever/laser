pub(crate) struct Replay<'a>(pub &'a crate::bake::BakedSession, pub Vec<(u32, f32, f32)>);
impl std::ops::Deref for Replay<'_> {
    type Target = crate::bake::BakedSession;
    fn deref(&self) -> &Self::Target {
        self.0
    }
}
impl Replay<'_> {
    fn compute_layout(&mut self, root: u32, w: f32, h: f32) -> Result<(), String> {
        self.1.push((root, w, h));
        Ok(())
    }
}
