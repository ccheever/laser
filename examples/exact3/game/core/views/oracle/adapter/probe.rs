use exact_game_core::*;
#[derive(Clone, Debug, PartialEq)]
struct Token(u32);
components! {looks:[Token],}
struct Scene;
#[derive(Clone)]
struct Counter(u32);
impl Rig for Counter {
    fn step(&mut self, _: &Read, _: &RigTick) -> Shot {
        self.0 += 1;
        Shot::new(
            Camera::new(math::Pose::IDENTITY, Lens::orthographic(self.0 as f32)),
            false,
            true,
        )
    }
    fn cut(&mut self) {
        self.0 = 0;
    }
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(self.clone())
    }
}
thread_local! { static CALLS:std::cell::Cell<u32>=const{std::cell::Cell::new(0)}; }
impl Game for Scene {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(w: &mut World, _: &()) {
        w.spawn(Transform(math::Pose::IDENTITY));
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(_: &Read, p: &mut Present, s: &Settings) {
        let n = CALLS.with(|c| {
            c.set(c.get() + 1);
            c.get()
        });
        p.global(|out| {
            out.instance("proof")
                .look(Token(if s.dark { n } else { 9 }));
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        assert_eq!(v.anchor("edge").unwrap().x, 3.);
        v.rig(|| Counter(0));
        v.ordered_instance("post").look(Token(1));
    }
}

fn probe() {
    let mut sim = Sim::new::<Scene>((), 1, Identity::default()).unwrap();
    let mut v = View::new(
        ViewId(7),
        Size {
            width: 3.,
            height: 5.,
        },
        2.,
    )
    .lit()
    .with_anchor(
        "edge",
        Rect {
            x: 3.,
            ..Rect::default()
        },
    );
    assert_eq!(v.id(), ViewId(7));
    assert_eq!(v.size_pixels(), [6, 10]);
    v.check_scene(true, || panic!("supported scene rejected"));
    let settings = Settings::default();
    sim.advance_around(
        &mut [&mut v],
        2,
        &settings,
        &mut |s, views| {
            s.view(views[0], &settings);
        },
        &mut |_, _| true,
    );
    assert_eq!(sim.tick(), Tick(2));
    assert!(v.camera().unwrap().1.is_some());
    let saved = v.keep();
    v.put_back(&sim, saved.clone()).unwrap();
    let peer = Sim::load::<Scene>(&sim.save()).unwrap();
    saved.transfer(&sim, &peer).unwrap();
    let _ = sim.copy_audit();
    assert!(sim
        .present_all(&Settings {
            dark: true,
            ..settings
        })
        .is_err());
}
fn main() {
    let names: Vec<_> = include_str!(concat!(env!("TMPDIR"), "/entry-names"))
        .lines()
        .collect();
    let mask: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    kv::start(mask);
    let ok = std::panic::catch_unwind(probe).is_ok();
    let seen = kv::observed_calls();
    for (i, name) in names.iter().enumerate() {
        if seen & (1 << i) == 0 {
            println!("missing {name}");
        }
    }
    if !ok || seen != (1 << names.len()) - 1 {
        std::process::exit(42);
    }
}
