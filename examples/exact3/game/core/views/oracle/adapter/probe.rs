use exact_game_core::*;
#[cfg(reference)]
#[path = "token.rs"]
mod views_word;
use views_word::{Token, list};
include!("turns.rs");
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
    fn reframe(&self, _: &Read, _: &RigTick) -> Option<Camera> {
        REFRAMES.set(REFRAMES.get() + 1);
        None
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

struct Paged;
impl Game for Paged {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn view(_: &Read, v: &mut ViewTick) {
        for id in [0, 255, 256, 511, 512] {
            assert_eq!(v.anchor(&format!("entry{id}")).unwrap().x, id as f32);
        }
        let prefix = "a".repeat(65535);
        assert!(v.anchor(&prefix).is_none());
        assert_eq!(v.anchor(&(prefix.clone() + "b")).unwrap().x, 7.);
        assert_eq!(v.anchor(&(prefix.clone() + "bc")).unwrap().x, 8.);
        let long = prefix + "🦕" + &"界".repeat(22000);
        assert!(v.anchor(&(long.clone() + "x")).is_none());
        assert_eq!(v.anchor(&long).unwrap().x, 9.);
        v.instance(long.as_str()).look(Token(9));
        v.instance((long[..long.len()-3].to_owned()+"河").as_str()).look(Token(10));
        let nan = v.anchor("").unwrap();
        assert!(nan.x.is_nan() && nan.y.is_nan());
        assert_eq!(nan.width.to_bits(), (-0.0f32).to_bits());
        assert_eq!(nan.height, f32::INFINITY);
    }
}
fn pages() {
    let sim = Sim::new::<Paged>((), 7, Identity::default()).unwrap();
    let mut view = View::new(
        ViewId(2),
        Size {
            width: 1.,
            height: 1.,
        },
        1.,
    );
    let rect = |x| Rect {
        x,
        ..Rect::default()
    };
    for id in 0..513 {
        view = view.with_anchor(&format!("entry{id}"), rect(id as f32));
    }
    let prefix = "a".repeat(65535);
    let long = prefix.clone() + "🦕" + &"界".repeat(22000);
    view = view
        .with_anchor("entry0", rect(12.))
        .with_anchor(&(prefix.clone() + "b"), rect(7.))
        .with_anchor(&(prefix + "bc"), rect(8.))
        .with_anchor(&long, rect(9.))
        .with_anchor(&long, rect(10.))
        .with_anchor(
            "",
            Rect {
                x: f32::from_bits(0xffffffff),
                y: f32::from_bits(0x7f800001),
                width: -0.,
                height: f32::INFINITY,
            },
        );
    assert_eq!(sim.view(&mut view, &Settings::default()).added,2);
    assert_eq!(sim.view(&mut view, &Settings::default()).kept,2);
    let order:Vec<_>=view.looks().instances::<Token>().map(|(_,x)|x.0).collect();
    assert_eq!(order,[10,9]);
}

thread_local! { static REFRAMES:std::cell::Cell<u32>=const{std::cell::Cell::new(0)}; }
mod resize;
mod style;
mod notifications;
struct Pages;
impl Game for Pages {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
    fn present(_: &Read,p:&mut Present,s:&Settings) {
        p.global(|out| {
            for i in 0..137u32 {
                out.instance(&i).look(Token(i + u32::from(s.dark)));
            }
        });
    }
}
fn proof_pages() {
    let mut sim=Sim::new::<Pages>((),5,Identity::default()).unwrap();
    for dark in [false,true,true,false] {
        let options=Settings{dark,..Settings::default()};
        sim.present_all(&options).unwrap();
        let rows:Vec<_>=sim.looks().instances::<Token>().map(|(_,x)|x.0).collect();
        assert_eq!(rows,(0..137).map(|i|i+u32::from(dark)).collect::<Vec<_>>());
    }
}

fn probe() {
    proof_pages();
    views_word::closed::run();
    resize::run();
    style::run();
    notifications::run();
    pages();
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
    for (owner, token) in v.looks().instances::<Token>() {
        assert_eq!(owner.ordered_ordinal("post"),Some(token.0-1));
        assert_eq!(owner.ordered_ordinal("past"),None);
    }
    tokens.sort_unstable();
    assert_eq!(tokens, [1, 2]);
    #[cfg(not(reference))]
    assert_ne!(kv::presented(&sim), 0);
    assert_eq!(sim.view(&mut v, &settings).kept, 2);
    let n = REFRAMES.get();
    sim.view(&mut v, &settings);
    assert_eq!(REFRAMES.get(), n);
    sim.view(
        &mut v,
        &Settings {
            dark: true,
            ..settings
        },
    );
    assert_eq!(REFRAMES.get(), n + 1);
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
    v.cut_rig();
    assert!(v.camera().is_none());
    assert!(!sim.copy_audit().columns.is_empty());
    sim.present(&settings);
    assert_eq!(sim.looks().instances::<Token>().next().unwrap().1.0,9);
    assert!(sim.present_all(&settings).is_ok());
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
    generated_turns();
}

#[cfg(not(reference))]
fn decisions() {
    // Exercise nonempty advisories even on hosts where the small Scene
    // above has no sparse or copy-amplified column.
    let mut a = kv::GcViewsAdvice::default();
    let rows = [kv::GcViewsColumn {
        rows:512, live:1, allocated:4, width:16, pages:1, copied:2048, writes:16, subpages:1
    }];
    assert_eq!(kv::gc_views_advice(&mut a,&rows).unwrap(),1);
    assert_eq!((a.index,a.projected,a.copied,a.amplification),(0,1024,2048,8f32.to_bits()));
    assert_eq!(kv::gc_views_advice(&mut a,&rows).unwrap(),2);
    assert_eq!((a.index,a.live,a.allocated,a.width,a.occupancy),(0,1,4,16,(1f32 / 2048.).to_bits()));
    assert_eq!(kv::gc_views_advice(&mut a,&rows).unwrap(),0);
    assert!(kv::gc_views_recover(true, false).unwrap());
    assert_eq!(kv::gc_tree_tick(0, 0, 4, 0, 0, 0, 0, 0, 0).unwrap().op, 1);
    assert_eq!(kv::gc_tree_report(0, 0, 0, 0, 0, false, 0).unwrap().op, 1);
}

#[cfg(not(reference))]
fn main() {
    let sites = include_str!(concat!(env!("TMPDIR"), "/call-sites"));
    if std::env::args().nth(1).as_deref()==Some("turns") { return generated_turns(); }
    let mask: u128 = std::env::args().nth(1).unwrap().parse().unwrap();
    kv::start(mask);
    let result = std::panic::catch_unwind(|| {
        probe();
        // This is a separate baseline gate. No coverage flag participates
        // in the outcome of any seeded bypass or counts a direct call.
        if mask == 0 {
            for (i, label) in sites.lines().enumerate() {
                if kv::observed_sites() & (1 << i) == 0 {
                    eprintln!("missing native return from {label}");
                    std::process::exit(43);
                }
                println!("{label}");
            }
        }
        if mask == 0 { decisions(); }
    });
    if result.is_err() {
        println!("behavior failed");
        std::process::exit(42);
    }
}
