// Rigs the vector programs build around: a fixed shot that may carry an
// invalid lens, and a rig that counts its own steps.
use super::*;

// A caller can supply a Camera without ever calling Camera::new on this lens.
#[derive(Clone, Copy)]
pub(crate) struct FixedRig(pub(crate) Shot);
impl Rig for FixedRig {
    fn step(&mut self, _: &Read, _: &RigTick) -> Shot {
        self.0
    }
    fn reframe(&self, _: &Read, _: &RigTick) -> Option<Camera> {
        Some(self.0.camera)
    }
    fn cut(&mut self) {}
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(*self)
    }
}
pub(crate) fn at_x(x: f32) -> Shot {
    let pose = Pose {
        translation: Vec3::new(x, 0., 0.),
        ..Pose::IDENTITY
    };
    Shot::new(Camera::new(pose, Lens::orthographic(10.)), false, false)
}
#[derive(Clone)]
pub(crate) struct CountRig(pub(crate) f32, pub(crate) u32);
impl Rig for CountRig {
    fn step(&mut self, _: &Read, _: &RigTick) -> Shot {
        self.1 += 1;
        at_x(self.0 + self.1 as f32)
    }
    fn cut(&mut self) {}
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(self.clone())
    }
}
