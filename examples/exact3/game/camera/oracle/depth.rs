// Interrupted blends nest: each blend_to during a blend keeps the running
// one inside the new. Each depth runs on its own 8 MiB thread, and stock
// and adapter must answer alike; a stack overflow aborts the program.
use exact_game_camera::*;
use exact_game_core::math::{Pose, Vec3};
use exact_game_core::*;
#[path = "script.rs"]
mod script;
use script::*;

#[derive(Clone, Copy)]
struct Fixed(Shot);
impl Rig for Fixed {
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
fn at_x(x: f32) -> Shot {
    let pose = Pose {
        translation: Vec3::new(x, 0., 0.),
        ..Pose::IDENTITY
    };
    Shot::new(Camera::new(pose, Lens::orthographic(2.)), false, false)
}

fn main() {
    let depths: Vec<usize> = std::env::var("CAM_DEPTHS")
        .unwrap_or_else(|_| "32,256,1024,2048".into())
        .split(',')
        .map(|d| d.parse().unwrap())
        .collect();
    for depth in depths {
        let line = std::thread::Builder::new()
            .stack_size(8 << 20)
            .spawn(move || {
                let sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
                let size = Size { width: 3., height: 2. };
                let safe = Rect { x: 0., y: 0., width: 3., height: 2. };
                let at = RigTick::new(Tick(u64::MAX), size, safe, Settings::default());
                let mut r = Blend::of(Fixed(at_x(-4.)));
                for i in 0..depth {
                    r.blend_to(Fixed(at_x(i as f32)), 5, Curve::Linear);
                }
                let s = r.step(&sim.world(), &at);
                let c = s.camera;
                format!(
                    "{depth} {:x} {:x} {} {}",
                    c.pose.translation.x.to_bits(),
                    c.lens.shift().x.to_bits(),
                    s.cut as u8,
                    s.moving as u8
                )
            })
            .unwrap()
            .join()
            .unwrap();
        println!("{line}");
    }
}
