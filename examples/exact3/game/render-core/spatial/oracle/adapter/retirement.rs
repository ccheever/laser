use exact_game_core::math::{Pose, Vec3};
use exact_game_core::*;
use exact_game_render_core::{BoundId, Changes, Draw, Pass, Pipeline, Producer, Records,
    Registrar, Renderer, Reported, Role, ViewMath};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
struct Mark;
components! { saved: [], looks: [Mark] }
struct Scene;
impl Game for Scene {
    type Args = ();
    fn registration() -> Registration { Registration::new().list(list()) }
    fn setup(w: &mut World, _: &()) { w.spawn(Transform(Pose::IDENTITY)); }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        p.each::<Transform>(w, |_, _, out| { out.look(Mark); });
    }
    fn view(_: &Read, _: &mut ViewTick) {}
}

struct Probe(Rc<Cell<Option<BoundId>>>);
impl Producer for Probe {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("bound replacement");
        r.look::<Mark>();
        r.pipeline(Pipeline::new(Role::DepthOnly, "unused", &[]));
        r.spatial_cull(16.);
    }
    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        for (owner, _) in changes.of::<Mark>() {
            let id = out.bound(-Vec3::ONE, Vec3::ONE);
            self.0.set(Some(id));
            for i in 0..3 {
                out.set(owner, i, Draw::new(0));
                out.bound_part(owner, i, Some(id));
            }
            out.remove(owner, 2).unwrap();
            out.set_bound(id, -Vec3::ONE * 2., Vec3::ONE * 2.);
            let before = out.spatial_key(id, Pose::IDENTITY, 7 << 32);
            out.remove(owner, 1).unwrap();
            out.set_bound(id, -Vec3::ONE * 32., Vec3::ONE * 32.);
            let after = out.spatial_key(id, Pose::IDENTITY, 7 << 32);
            assert_ne!(before, after);
            println!("keys {before} {after}");
        }
    }
    fn draw(&self, _: Role, _: &mut Pass<'_>) {}
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

fn setup(identity: u64) -> (Renderer, BoundId) {
    let id = Rc::new(Cell::new(None));
    let mut renderer = Renderer::new(Default::default(), 1, identity);
    renderer.add(Probe(id.clone()));
    let mut sim = Sim::new::<Scene>((), 1, Identity::default()).unwrap();
    renderer.advance(&mut sim, &mut [], 0, &Settings::default());
    (renderer, id.get().unwrap())
}
fn main() {
    let (mut r, id) = setup(1);
    let (_other, foreign) = setup(2);
    let local = (id, -Vec3::ONE, Vec3::ONE);
    let wrong = (foreign, -Vec3::ONE, Vec3::ONE);
    for invalid in [vec![wrong], vec![local, wrong]] {
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| r.set_bounds(&invalid)))
            .expect_err("foreign bound accepted");
        let reason = panic.downcast_ref::<String>().map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied()).unwrap();
        println!("{}", reason.lines().next().unwrap());
    }
    r.set_bounds(&[]);
    r.set_bounds(&[local, local]);
    let mut batch = [local; 65];
    batch[64] = (id, -Vec3::ONE * 2., Vec3::ONE * 2.);
    r.set_bounds(&batch);
    r.keep_all(true);
    r.keep_all(true);
    r.keep_all(false);
    println!("retry ok");
}
