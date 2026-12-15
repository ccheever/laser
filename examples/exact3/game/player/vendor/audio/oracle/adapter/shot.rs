pub struct Shot<'w> {
    world: &'w World,
    row: [u64; 32],
}
pub fn play(w: &World, sound: SoundId) -> Shot<'_> {
    Shot {
        world: w,
        row: [0; 32],
    }
    .bind(0, sound.0, &[])
}
impl Shot<'_> {
    fn bind(mut self, op: u32, x: u64, values: &[u64]) -> Self {
        k::ga_builder(&mut self.row, false, op, x, values).unwrap();
        self
    }
    pub fn bus(self, bus: BusId) -> Self {
        self.bind(1, bus.0, &[])
    }
    pub fn gain(self, gain: Gain) -> Self {
        self.bind(2, gain.0 as _, &[])
    }
    pub fn pitch(self, pitch: Pitch) -> Self {
        self.bind(3, pitch.0 as _, &[])
    }
    pub fn at(self, e: Entity) -> Self {
        let p = self
            .world
            .pose_now(e)
            .map(|p| p.translation)
            .map(|t| [t.x, t.y, t.z].map(rows::bits));
        self.bind(
            6,
            rows::pack(e),
            p.as_ref().map_or(&[][..], |a| a.as_slice()),
        )
    }
    #[cfg(debug_assertions)]
    pub fn at_seeded(self, e: Entity, seed: Fault) -> Self {
        use exact_game_core::Transform;
        let Some(t) = self.world.get::<Transform>(e) else {
            return self.bind(6, rows::pack(e), &[]);
        };
        let v = t.0.translation;
        let mut point = [v.x, v.y, v.z].map(rows::bits);
        let mut parents = Vec::new();
        let mut above = self.world.parent(e);
        while let Some(parent) = above {
            if let Some(t) = self.world.get::<Transform>(parent) {
                let (v, q, s) = (t.0.translation, t.0.rotation, t.0.scale);
                parents.extend([v.x, v.y, v.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(rows::bits));
            }
            above = self.world.parent(parent);
        }
        if k::ga_seed_point(seed as u32 + 1, &mut point, &parents).unwrap() {
            self.bind(6, rows::pack(e), &point)
        } else {
            self.at(e)
        }
    }
}
impl Drop for Shot<'_> {
    fn drop(&mut self) {
        if k::ga_publish(std::thread::panicking()).unwrap() {
            let AudioKind::Play { key, play } = rows::command(&self.row).kind else {
                unreachable!()
            };
            self.world.cue(PLAY, key.source, play);
        }
    }
}
