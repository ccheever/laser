// Borrowed ABI storage. K computes every world and joint matrix in one call.
#[derive(Default)]
struct Scratch {
    ids: Vec<u64>,
    report: Vec<f32>,
    words: Vec<u32>,
    poses: Vec<f32>,
    world: Vec<f32>,
    palette: Vec<f32>,
}
impl Scratch {
    fn sample(
        &mut self,
        record: &OwnedAnimatedModel,
        spans: &[u32],
        clocks: &[u64],
        rows: &mut [Matrix],
    ) -> Result<(), Refused> {
        let n = record.view().node_count() as usize;
        self.words.resize(n * 10, 0);
        self.poses.resize(n * 10, 0.);
        self.world.resize(n * 12, 0.);
        self.palette.resize((rows.len() - n) * 12, 0.);
        let code = g3_native::g3_animation_pose(
            record.bytes(),
            spans,
            clocks,
            &mut self.words,
            &mut self.poses,
            &mut self.world,
            &mut self.palette,
        )
        .unwrap();
        if code != 0 {
            return Err(Refused::Field);
        }
        for (row, src) in rows.iter_mut().zip(
            self.world
                .chunks_exact(12)
                .chain(self.palette.chunks_exact(12)),
        ) {
            for (dest, v) in row.0.iter_mut().zip(src.chunks_exact(4)) {
                dest.copy_from_slice(v);
            }
        }
        Ok(())
    }
}
