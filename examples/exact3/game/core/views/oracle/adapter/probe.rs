use exact_game_core::*;
#[derive(Clone, Debug, PartialEq)]
struct Token(u32);
components! {looks:[Token],}
struct Scene;
#[derive(Clone)]
struct Counter(u32);
impl Rig for Counter {
    fn step(&mut self, _: &Read, at: &RigTick) -> Shot {
        if at.size.width.to_bits() == (-0.0f32).to_bits() {
            assert_eq!([at.safe.width.to_bits(), at.safe.height.to_bits()], [0, 0]);
        } else {
            assert_eq!([at.safe.width, at.safe.height], [3., 5.]);
        }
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
        assert!(v.anchor("absent").is_none());
        assert_eq!(v.anchor("edge").unwrap().x, 3.);
        v.rig(|| Counter(0));
        v.ordered_instance("post").look(Token(1));
        v.ordered_instance("post").look(Token(2));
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
    .with_anchor("other", Rect::default())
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
    let mut tokens = v
        .looks()
        .instances::<Token>()
        .map(|(_, x)| x.0)
        .collect::<Vec<_>>();
    tokens.sort_unstable();
    assert_eq!(tokens, [1, 2]);
    let saved = v.keep();
    let mut other = View::new(
        ViewId(1),
        Size {
            width: -0.,
            height: -0.,
        },
        1.,
    )
    .with_anchor(
        "edge",
        Rect {
            x: 3.,
            ..Rect::default()
        },
    );
    assert_eq!(
        other.put_back(&sim, saved.clone()).unwrap_err(),
        "view mismatch: use this view's keep"
    );
    sim.view(&mut other, &settings);
    assert!(other.camera().is_some());
    let refused = std::panic::catch_unwind(|| Lens::orthographic(0.).validate()).unwrap_err();
    assert_eq!(
        refused.downcast_ref::<String>().unwrap(),
        "lens height=0: use a finite height > 0"
    );
    v.put_back(&sim, saved.clone()).unwrap();
    let peer = Sim::load::<Scene>(&sim.save()).unwrap();
    assert_eq!(
        saved.clone().transfer(&peer, &sim).err(),
        Some("history mismatch: transfer a keep from the source simulation")
    );
    saved.transfer(&sim, &peer).unwrap();
    assert!(!sim.copy_audit().columns.is_empty());
    let error = sim
        .present_all(&Settings {
            dark: true,
            ..settings
        })
        .err()
        .unwrap();
    assert_eq!(error.look, "Token");
    retry::run();
}

#[allow(dead_code)]
mod retry {
    include!(concat!(
        env!("RUST_TREE"),
        "/game/core/tests/view_machine.rs"
    ));
    pub fn run() {
        overlay_retry(|_| {});
    }
}

// The same behavioral assertions run against the unmodified crate first.
#[cfg(reference)]
fn main() {
    probe();
}

#[cfg(not(reference))]
fn decisions() {
    // Exercise nonempty advisories even on hosts where the small Scene
    // above has no sparse or copy-amplified column.
    let mut rows = [0u64; 8];
    let count = kv::gc_views_findings(&[512, 1, 4, 16, 1, 2048, 16, 1], &mut rows).unwrap();
    assert_eq!(count, 2);
    assert_eq!(
        rows,
        [
            0,
            1,
            1024,
            8f32.to_bits() as u64,
            0,
            2,
            0,
            (1f32 / 2048.).to_bits() as u64
        ]
    );
    assert!(kv::gc_views_recover(true, false).unwrap());
    assert_eq!(kv::gc_tree_tick(0, 0, 4, 0, 0, 0, 0, 0, 0).unwrap().op, 1);
    assert_eq!(kv::gc_tree_report(0, 0, 0, 0, 0, 0, 0).unwrap().op, 1);
}

#[cfg(not(reference))]
fn main() {
    let count = include_str!(concat!(env!("TMPDIR"), "/entry-names"))
        .lines()
        .count();
    let mask: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    kv::start(mask);
    let result = std::panic::catch_unwind(|| {
        probe();
        // This is a separate baseline gate. No coverage flag participates
        // in the outcome of any seeded bypass or counts a direct call.
        if mask == 0 && kv::observed_calls() != (1 << count) - 1 {
            eprintln!("incomplete integrated call coverage");
            std::process::exit(43);
        }
        decisions();
    });
    if result.is_err() {
        println!("behavior failed");
        std::process::exit(42);
    }
}
