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
        self.locate(e, 0)
    }
    #[cfg(debug_assertions)]
    pub fn at_seeded(self, e: Entity, seed: Fault) -> Self {
        self.locate(e, seed as u32 + 1)
    }
    fn locate(mut self, e: Entity, seed: u32) -> Self {
        use exact_game_core::Transform;
        let mut request = k::ga_shot_begin(&mut self.row, rows::pack(e), seed).unwrap();
        loop {
            let target = rows::entity(self.row[27]);
            request = match request {
                0 => return self,
                1 => {
                    let pose = self
                        .world
                        .pose_now(target)
                        .map(|p| p.translation)
                        .map(|v| [v.x, v.y, v.z].map(rows::bits));
                    k::ga_shot_reply(
                        &mut self.row,
                        pose.is_some(),
                        0,
                        pose.as_ref().map_or(&[][..], |v| v.as_slice()),
                    )
                }
                2 | 4 => {
                    let pose = self.world.get::<Transform>(target).map(|t| {
                        let (v, q, s) = (t.0.translation, t.0.rotation, t.0.scale);
                        [v.x, v.y, v.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(rows::bits)
                    });
                    k::ga_shot_reply(
                        &mut self.row,
                        pose.is_some(),
                        0,
                        pose.as_ref().map_or(&[][..], |v| v.as_slice()),
                    )
                }
                3 => {
                    let parent = self.world.parent(target);
                    k::ga_shot_reply(
                        &mut self.row,
                        parent.is_some(),
                        parent.map_or(0, rows::pack),
                        &[],
                    )
                }
                _ => unreachable!(),
            }
            .unwrap()
        }
    }
}
impl Drop for Shot<'_> {
    fn drop(&mut self) {
        if k::ga_shot_end(&mut self.row, std::thread::panicking()).unwrap() == 1 {
            let AudioKind::Play { key, play } = rows::command(&self.row).kind else {
                unreachable!()
            };
            self.world.cue(PLAY, key.source, play);
        }
    }
}
