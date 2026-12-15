use exact_game_core::*;

fn camera(x: f32) -> Camera {
    let mut p = math::Pose::IDENTITY;
    p.translation.x = x;
    Camera::new(p, Lens::orthographic(10.))
}
#[derive(Clone, Copy, Data, Default)]
struct Mode {
    rig: bool,
    hand: bool,
    cut: bool,
    offset: u32,
}
components! {resources:[Mode],}
#[derive(Clone, Default)]
struct Counter(u32, u32);
thread_local! {
    static SAFE: std::cell::Cell<Option<[u32;2]>> = const { std::cell::Cell::new(None) };
}
impl Rig for Counter {
    fn step(&mut self, _: &Read, at: &RigTick) -> Shot {
        SAFE.set(Some([at.safe.width.to_bits(), at.safe.height.to_bits()]));
        self.0 += 1;
        Shot::new(
            camera((self.0 + self.1) as f32),
            false,
            !at.settings.reduced_motion,
        )
    }
    fn reframe_shot(&self, _: &Read, at: &RigTick, previous: Shot) -> Shot {
        Shot::new(
            camera((self.0 + self.1) as f32),
            previous.cut,
            !at.settings.reduced_motion,
        )
    }
    fn cut(&mut self) {
        self.0 = 0;
    }
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(self.clone())
    }
}
struct Scene;
impl Game for Scene {
    type Args = Mode;
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(w: &mut World, m: &Mode) {
        w.insert_resource(*m);
    }
    fn tick(_: &mut World, _: &Input, _: &Mode) {}
    fn view(w: &Read, v: &mut ViewTick) {
        let m = w.resource::<Mode>();
        if m.rig {
            v.rig(Counter::default).1 = m.offset;
        } else {
            v.clear_rig();
        }
        if m.hand {
            v.camera(camera(90.));
        }
        if m.cut {
            v.cut_camera();
        }
    }
}
fn size(width: f32) -> Size {
    Size {
        width,
        height: 100.,
    }
}
fn sample(v: &View, reason: u32) {
    let pair = v.camera();
    let x = |c: &Camera| c.pose.translation.x.to_bits();
    let current = pair.map(|p| x(p.0)).unwrap_or(u32::MAX);
    let before = pair.and_then(|p| p.1).map(x).unwrap_or(u32::MAX);
    print!(" {reason} {current} {before} {}", v.rig_moving() as u32);
}
fn mode(bits: u32) -> Mode {
    Mode {
        rig: bits & 1 != 0,
        hand: bits & 2 != 0,
        cut: bits & 4 != 0,
        offset: bits >> 3,
    }
}
fn trace(initial: u32, ops: &[(u32, u32)]) {
    let mut s = Sim::new::<Scene>(mode(initial), 1, Identity::default()).unwrap();
    s.hold_confirmation();
    let mut v = View::new(ViewId(1), size(100.), 1.);
    let mut checkpoint = s.checkpoint();
    let mut kept = v.keep();
    let mut settings = Settings::default();
    print!("rig {initial} {}", ops.len());
    for &(op, n) in ops {
        print!(" {op} {n}");
        let mut reason = 0;
        match op {
            0 => {
                s.view(&mut v, &settings);
            }
            1 => s.prepare_view(&mut v, &settings),
            2 => s.step(n.into()),
            3 => {
                s.edit(|w| *w.resource_mut::<Mode>() = mode(n));
            }
            4 => v.resize(size(n as f32), 1.),
            5 => settings.reduced_motion = n != 0,
            6 => v.cut_rig(),
            7 => checkpoint = s.checkpoint(),
            8 => s.restore(&checkpoint).unwrap(),
            9 => kept = v.keep(),
            10 => {
                let mut other = View::new(ViewId(2), size(100.), 1.);
                let result = match n {
                    0 => v.put_back(&s, kept.clone()),
                    1 => other.put_back(&s, kept.clone()),
                    2 => v.put_back(&Sim::load::<Scene>(&s.save()).unwrap(), kept.clone()),
                    3 => kept
                        .clone()
                        .transfer(&s, &Sim::load::<Scene>(&s.save()).unwrap())
                        .map(drop),
                    4 => kept
                        .clone()
                        .transfer(
                            &s,
                            &Sim::new::<Scene>(mode(0), 99, Identity::default()).unwrap(),
                        )
                        .map(drop),
                    _ => unreachable!(),
                };
                if let Err(e) = result {
                    reason = match e {
                        "view mismatch: use this view's keep" => 1,
                        "history mismatch: use a keep from this simulation's history" => 2,
                        "history mismatch: transfer a keep from the source simulation" => 2,
                        "future keep: use this view's keep at or before the world's tick" => 3,
                        "boundary mismatch: keep the view at the source simulation's current boundary" => 4,
                        "state mismatch: transfer between equal saved boundaries" => 5,
                        _ => panic!("unknown refusal: {e}"),
                    };
                }
            }
            11 => s = Sim::load::<Scene>(&s.save()).unwrap(),
            12 => v.set_safe_area(Insets {
                left: n as f32,
                ..Insets::default()
            }),
            13 => v.resize(size(100.), n as f32),
            _ => unreachable!(),
        }
        sample(&v, reason);
    }
    println!();
}
pub fn record() {
    let sim = Sim::new::<Scene>(mode(1), 1, Identity::default()).unwrap();
    let tiny = f32::from_bits(1);
    let quarter_ulp = f32::from_bits(0x3300_0000);
    for (width, first, last) in [
        (-0.0, 0.0, 0.0),
        (0., 0., 0.),
        (-tiny, 0., 0.),
        (tiny, 0., 0.),
        (1., quarter_ulp, quarter_ulp),
        (1., 2. * quarter_ulp, 0.),
        (1., 0., 2. * quarter_ulp),
        (3., 1., 2.),
        (3., 1., 1.),
        (3., 1., 3.),
        (f32::NAN, 1., 2.),
        (f32::INFINITY, 0., 1.),
        (f32::INFINITY, f32::INFINITY, 0.),
    ] {
        SAFE.set(None);
        let mut v = View::new(
            ViewId(1),
            Size {
                width,
                height: width,
            },
            1.,
        )
        .with_safe_area(Insets {
            left: first,
            right: last,
            top: first,
            bottom: last,
        });
        sim.view(&mut v, &Settings::default());
        let [x, y] = SAFE.get().unwrap();
        assert_eq!(x, y);
        println!(
            "extent {} {} {} {x}",
            width.to_bits(),
            first.to_bits(),
            last.to_bits()
        );
    }
    for m in 0..8 {
        trace(
            m,
            &[
                (1, 0),
                (0, 0),
                (2, 1),
                (0, 0),
                (0, 0),
                (2, 1),
                (0, 0),
                (3, 1),
                (0, 0),
                (2, 1),
                (0, 0),
                (3, 0),
                (0, 0),
            ],
        );
    }
    trace(
        1,
        &[
            (0, 0),
            (2, 100),
            (0, 0),
            (7, 0),
            (9, 0),
            (2, 8),
            (0, 0),
            (8, 0),
            (10, 0),
            (0, 0),
            (2, 8),
            (0, 0),
            (11, 0),
            (0, 0),
        ],
    );
    trace(
        1,
        &[
            (1, 0),
            (9, 0),
            (10, 3),
            (10, 4),
            (2, 100),
            (10, 0),
            (9, 0),
            (8, 0),
            (10, 0),
            (10, 3),
        ],
    );
    trace(
        1,
        &[
            (10, 0),
            (0, 0),
            (9, 0),
            (10, 1),
            (10, 2),
            (10, 3),
            (10, 4),
            (2, 1),
            (10, 3),
            (0, 0),
            (9, 0),
            (8, 0),
            (10, 0),
            (0, 0),
        ],
    );
    trace(
        1,
        &[
            (0, 0),
            (2, 1),
            (0, 0),
            (4, 0),
            (0, 0),
            (2, 1),
            (0, 0),
            (12, 100),
            (4, 100),
            (0, 0),
            (12, 0),
            (0, 0),
            (5, 1),
            (0, 0),
            (5, 0),
            (0, 0),
            (3, 801),
            (0, 0),
            (6, 0),
            (0, 0),
            (13, 2),
            (0, 0),
        ],
    );
    let mut seed = 0x5cbau32;
    for _ in 0..12 {
        let mut ops = vec![(0, 0)];
        for _ in 0..16 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let op = [0, 1, 2, 3, 4, 5, 6, 9, 10, 12, 13][(seed % 11) as usize];
            let n = (seed >> 16) % if op == 10 { 5 } else { 16 };
            ops.extend([(op, n), (0, 0)]);
        }
        trace(seed % 8, &ops);
    }
    // Reject the wrong view before history and history before the future
    // tick. Neither failure may install any part of the sidecar.
    trace(
        1,
        &[
            (7, 0),
            (2, 2),
            (0, 0),
            (9, 0),
            (8, 0),
            (11, 0),
            (10, 1),
            (10, 0),
            (10, 4),
        ],
    );
    // The generation and configuration check precedes unequal save bytes.
    trace(1, &[(0, 0), (9, 0), (2, 1), (10, 4)]);
    machine::record();
}
mod machine {
    include!(concat!(
        env!("RUST_TREE"),
        "/game/core/tests/view_machine.rs"
    ));
    pub fn record() {
        let mut s = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
        let mut v = view().with_anchor("ready", Rect::default());
        print!("machine");
        for (tick, width) in [(0, 50), (0, 200), (0, 200), (1, 200), (1, 300)] {
            if tick == 1 && s.tick().0 == 0 {
                s.step(1);
            }
            v.resize(
                Size {
                    width: width as f32,
                    height: 50.,
                },
                1.,
            );
            s.view(&mut v, &Settings::default());
            print!(" {tick} {width}");
            super::sample(&v, 0);
        }
        println!();
        for route in 0..3 {
            let mut s = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
            let mut v = view();
            let run = |s: &mut Sim, v: &mut View| match route {
                0 => s.prepare_view(v, &Settings::default()),
                1 => {
                    s.advance_views(&mut [v], 0, &Settings::default(), &mut |_, _| {});
                }
                _ => {
                    s.view(v, &Settings::default());
                }
            };
            assert!(catch_unwind(AssertUnwindSafe(|| run(&mut s, &mut v))).is_err());
            v = v.with_anchor("ready", Rect::default());
            run(&mut s, &mut v);
            print!("init {route}");
            super::sample(&v, 0);
            println!();
        }
        let mut s = Sim::new::<OverlayScene>((), 0, Identity::default()).unwrap();
        let mut v = view();
        s.view(&mut v, &Settings::default());
        v.looks()
            .instances::<Overlay>()
            .next()
            .unwrap()
            .1
             .0
            .set(true);
        s.step(1);
        assert!(catch_unwind(AssertUnwindSafe(|| s.view(&mut v, &Settings::default()))).is_err());
        print!("retry");
        super::sample(&v, 1);
        let report = s.view(&mut v, &Settings::default());
        super::sample(&v, 0);
        println!(
            " {} {}",
            report.added,
            v.looks()
                .instances::<Overlay>()
                .next()
                .unwrap()
                .1
                 .1
                .load(std::sync::atomic::Ordering::Relaxed)
        );
    }
}
