use crate::{driver::*, pack::*};
use exact_game_core::*;
use exact_game_math::Quat;
#[cfg(test)]
use exact_game_math::Vec3;

fn query<C: Stored>(w: &Read, dst: &mut Vec<u32>) {
    let mut batch = Batch::default();
    w.query::<(&WorldPose, &C)>()
        .for_each_entity(|e, (p, _)| batch.append(&v(w.admit_world_pose(e, p).translation)));
    *dst = batch.finish();
}

#[cfg(test)]
fn collect<C: Stored>(w: &Read, dst: &mut Vec<Vec3>) -> u64 {
    let mut words = Vec::new();
    query::<C>(w, &mut words);
    *dst = words.chunks_exact(3).map(vec3).collect();
    dst.len() as u64
}
#[derive(Clone)]
pub struct Frame {
    m: Machine,
    collect: fn(&Read, &mut Vec<u32>),
}
impl Frame {
    pub fn new<C: Stored>(l: Lens) -> Self {
        Self {
            m: Machine::lens(3, l),
            collect: query::<C>,
        }
    }
    pub fn rotation(mut self, r: Quat) -> Self {
        self.m.set(12, &q(r));
        self
    }
    pub fn half_life(mut self, x: f32) -> Self {
        self.m.set(14, &[x.to_bits()]);
        self
    }
    pub fn margin(mut self, x: f32) -> Self {
        self.m.set(21, &[x.to_bits()]);
        self
    }
    pub fn limits(mut self, x: f32, y: f32) -> Self {
        self.m.set(22, &[x, y].map(f32::to_bits));
        self
    }
    pub fn outside_count(&self) -> usize {
        self.m.words.get()[55] as usize
    }
    #[cfg(debug_assertions)]
    pub fn targets_read(&self) -> u64 {
        let s = self.m.words.get();
        u64::from(s[53]) | (u64::from(s[54]) << 32)
    }
    #[cfg(debug_assertions)]
    pub fn reset_work(&mut self) {
        self.m.set(23, &[]);
    }
    #[cfg(debug_assertions)]
    pub fn seeded(mut self, f: crate::CameraFault) -> Self {
        self.m.set(8, &[f as u32 + 1]);
        self
    }
    fn run(&self, op: u32, w: &Read, t: &RigTick, p: Option<Shot>) -> Option<Shot> {
        self.m.run(op, Some((w, t)), p, |req, _, _, values| {
            assert_eq!(req, 13);
            (self.collect)(w, values);
        })
    }
}
crate::rigs::leaf!(Frame);
