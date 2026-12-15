// A complete hostless render with a fitted camera, tiled shadow target,
// linear scene and screen pass. The immutable game submits no vertex work.
use exact_game_core::{
    math::Pose, Camera, Game, Identity, Input, Lens, Read, Registration, Settings, Sim, Size, View,
    ViewId, ViewTick, World,
};
use exact_game_render_core::*;
use exact_gpu_device::{encode, Capabilities, Handle, PresentTarget, SurfaceId};
use std::hint::black_box;
use std::time::Instant;

struct Stage;
impl Game for Stage {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
    fn view(_: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(Pose::IDENTITY, Lens::orthographic(64.0)));
    }
}
struct Shadow;
impl Producer for Shadow {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("shadowed");
        r.shader(
            "@vertex fn shadow_v() -> @builtin(position) vec4f { return vec4f(0.0,0.0,0.5,1.0); }",
        );
        r.pipeline(Pipeline::new(Role::DepthOnly, "shadow_v", &[]).procedural());
        r.depth_targets(&["shadow", "atlas"], &[([32, 32], false), ([64, 64], true)]);
        r.passes(&["shadow", "atlas"]);
    }
    fn fit(&mut self, at: &FrameAt, out: &mut Fitted<'_>) {
        let m = *ViewMath::of(&at.camera, at.pixels).matrix();
        out.camera(0, m);
        for x in 0..4 {
            out.push_tile(1, m, [16 * x, 0, 16, 64]);
        }
    }
    fn sync(&mut self, _: &Changes<'_>, _: &mut Records<'_>) {}
    fn draw(&self, _: Role, _: &mut Pass<'_>) {}
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

fn main() {
    let mut sim = Sim::new::<Stage>(0, 1, Identity::default()).unwrap();
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 64.0,
            height: 64.0,
        },
        1.0,
    );
    let mut renderer = Renderer::new(Capabilities::default(), 1, 1);
    renderer.add(Shadow);
    renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
    let mut render = || {
        let passes = [
            ScheduledPass::color()
                .named("linear")
                .target(PassTarget::Linear("scene", [64, 64])),
            ScheduledPass::color()
                .named("view")
                .screen()
                .target(PassTarget::View),
        ];
        let target = PresentTarget::Surface {
            surface: SurfaceId(0),
            texture: Handle::new(0, 1),
        };
        renderer.frame_lit_scheduled(&sim, &view, 1.0, target, &passes)
    };
    let mut bytes = encode(&render());
    for _ in 0..10 {
        bytes.extend(encode(&render()));
    }
    let hash = bytes.iter().fold(14695981039346656037u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(1099511628211)
    });
    let start = Instant::now();
    let mut sum = 0;
    for _ in 0..1000 {
        let frame = black_box(render());
        sum += frame.commands.len() + frame.bytes.len();
    }
    println!(
        "{} {hash} {sum} {}",
        start.elapsed().as_nanos(),
        bytes.len()
    );
}
