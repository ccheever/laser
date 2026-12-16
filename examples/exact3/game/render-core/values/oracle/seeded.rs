// This second reference is compiled with the same cfg as the renderer's test
// binary. The ordinary release reference cannot activate these private faults.
include!(concat!(env!("OUT_DIR"), "/seeded_modules.rs"));
use actual as refusal;
use exact_game_core::{math::Vec3, Camera, Lens};
use producer::PixelView;
use view::ViewMath;
include!("wire.rs");

mod schedule {
    pub fn screen_matrix(_: [u32; 2], _: f32) -> [f32; 16] { unreachable!() }
}

fn sample<const FAULT: u8>(pose: RawPose, lens: Lens) {
    let camera = Camera::new(pose, lens);
    let pixels = [100, 100];
    let call = |fault| request(&camera, None, pixels, 1., false, None, fault);
    let normal = view_words(&ViewMath::new::<0>(&camera, None, pixels, 1.));
    let changed = view_words(&ViewMath::new::<FAULT>(&camera, None, pixels, 1.));
    assert_ne!(normal, changed, "fault {FAULT} did not affect the Rust result");
    for (fault, words) in [(0, normal), (FAULT, changed)] {
        print!("seeded");
        for word in call(fault).into_iter().chain(words) {
            print!(" {word}");
        }
        println!();
    }
}

fn main() {
    assert!(cfg!(all(test, debug_assertions)));
    sample::<1>(RawPose::IDENTITY, Lens::perspective(1., 0.1).with_shift(RawVec2::new(0.2, -0.3)));
    // The first pose in view::zero_shift_tests::check makes a signed zero.
    let rotation = RawQuat { x: 1., y: 0., z: -1e-20, w: 1e-20 };
    sample::<2>(RawPose { rotation, ..RawPose::IDENTITY }, Lens::perspective(3.1415925, 0.1));
    sample::<3>(RawPose::IDENTITY, Lens::orthographic(10.).with_shift(RawVec2::new(-0., -0.)));
}
