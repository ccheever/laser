use exact_game_core::*;
#[derive(Clone, Debug, PartialEq)]
struct A(u32);
#[derive(Clone, Debug, PartialEq)]
struct B(u32);
components! {looks:[A,B],}
struct Scene;
impl Game for Scene {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn view(_: &Read, v: &mut ViewTick) {
        match v.size_points().width as u32 {
            0 => (),
            1 => {
                v.ordered_instance("post").look(A(1));
                v.ordered_instance("post").look(A(2));
            }
            2 => {
                v.ordered_instance("post").look(B(2));
                v.ordered_instance("post").look(A(1));
            }
            3 => {
                v.look(
                    Entity {
                        index: 1024,
                        generation: 2,
                    },
                    A(1),
                );
            }
            _ => {
                v.instance(&0u32).look(A(7));
            }
        }
    }
}

pub fn record() {
    let s = Sim::new::<Scene>((), 1, Identity::default()).unwrap();
    let mut v = View::default();
    for n in [1, 2, 2, 3, 3, 4, 0, 0, 4, 4, 1, 0] {
        v.resize(
            Size {
                width: n as f32,
                height: 80.,
            },
            1.,
        );
        let r = s.view(&mut v, &Settings::default());
        println!(
            "overlay {n} {} {} {} {} {} {}",
            r.added,
            r.changed,
            r.removed,
            r.kept,
            v.looks().len(),
            v.looks().serial()
        );
    }
    resize::record();
}

mod resize {
    include!(concat!(
        env!("RUST_TREE"),
        "/game/core/tests/view_resize.rs"
    ));
    pub fn record() {
        for rebuild in [false, true] {
            let refused = std::panic::catch_unwind(|| check(rebuild)).is_err();
            let sim = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
            let mut view = View::new(
                ViewId(7),
                Size {
                    width: 100.,
                    height: 80.,
                },
                1.,
            )
            .with_anchor(
                "edge",
                Rect {
                    x: 3.,
                    ..Rect::default()
                },
            )
            .with_safe_area(Insets {
                top: 4.,
                ..Insets::default()
            });
            sim.view(&mut view, &Settings::default());
            let size = Size {
                width: 200.,
                height: 120.,
            };
            if rebuild {
                view = View::new(view.id(), size, 2.);
            } else {
                view.resize(size, 2.);
            }
            let [x, y] = view.size_pixels();
            println!(
                "resize {} {} {} {x} {y} {} {} {}",
                rebuild as u32,
                refused as u32,
                view.id().0,
                view.camera().is_some() as u32,
                view.safe_area().top.to_bits(),
                view.looks().len()
            );
        }
    }
}

thread_local! {static CALLS:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};}
struct Proof;
impl Game for Proof {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(_: &Read, p: &mut Present, settings: &Settings) {
        let n = CALLS.with(|c| {
            c.set(c.get() + 1);
            c.get()
        });
        if settings.increased_contrast {
            panic!("interrupted");
        }
        p.global(|out| {
            out.instance("proof")
                .look(A(if settings.dark { n } else { 9 }));
        });
    }
}
pub fn proof() {
    let mut s = Sim::new::<Proof>((), 1, Identity::default()).unwrap();
    for (prove, dark, interrupt) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, false, true),
        (true, false, false),
        (false, false, true),
        (false, false, false),
    ] {
        CALLS.with(|c| c.set(0));
        let settings = Settings {
            dark,
            increased_contrast: interrupt,
            ..Settings::default()
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if prove {
                s.present_all(&settings).is_err()
            } else {
                s.present(&settings);
                false
            }
        }));
        let calls = CALLS.with(|c| c.get());
        let code = match result {
            Err(_) => 9,
            Ok(true) => 7,
            Ok(false) => 6,
        };
        println!(
            "proof {} {} {} {calls} {code} {}",
            prove as u32,
            dark as u32,
            interrupt as u32,
            s.looks().serial()
        );
    }
}
