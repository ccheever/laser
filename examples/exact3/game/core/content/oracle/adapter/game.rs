// A typed release game. The listing has no runtime bake in delivery.
// The row type supplies its own constants to all three presentation scopes.
use exact_game_core::*;
use std::sync::atomic::{AtomicU32, Ordering};
static OBSERVED: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, Data)]
struct Style {
    value: u32,
}
impl authoring::Row for Style {
    type Kind = authoring::LookKind;
    const KEYS: &'static [&'static str] = &["clear"];
}
impl authoring::LookRow for Style {
    const BAKE: Option<authoring::LookBake> = Some(authoring::LookBake::new(
        9,
        &[(data::fnv1a(b"Style"), data::fnv1a(b"clear"), &[17, 0, 0, 0])],
    ));
}
#[derive(Clone, Copy, Data)]
struct Body {
    id: u32,
}
components! {saved:[Body]}
struct Picture;
impl Game for Picture {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(w: &mut World, _: &()) {
        w.spawn(Body { id: 1 });
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        p.each::<Body>(w, |_, _, out| {
            OBSERVED.fetch_or(out.look_row::<Style>("clear").value << 8, Ordering::Relaxed);
        });
        p.global(|out| {
            OBSERVED.fetch_or(out.look_row::<Style>("clear").value, Ordering::Relaxed);
        });
    }
    fn view(_: &Read, view: &mut ViewTick) {
        OBSERVED.fetch_or(
            view.look_row::<Style>("clear").value << 16,
            Ordering::Relaxed,
        );
    }
}
#[no_mangle]
pub fn presentation() -> u32 {
    OBSERVED.store(0, Ordering::Relaxed);
    let mut sim = Sim::new::<Picture>((), 1, Identity::default()).unwrap();
    let settings = Settings::default();
    sim.present(&settings);
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 80.,
            height: 60.,
        },
        1.,
    );
    sim.view(&mut view, &settings);
    OBSERVED.load(Ordering::Relaxed)
}
