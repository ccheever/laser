use exact_game_core::*;

struct Jumps;
impl Game for Jumps {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(w: &mut World, _: &()) {
        w.spawn(());
        w.spawn(());
    }
    fn tick(w: &mut World, _: &Input, _: &()) {
        let e = Entity { index: 1, generation: 0 };
        w.teleport(e);
        w.teleport(e);
    }
}
pub fn run() {
    let mut sim = Sim::new::<Jumps>((), 42, Identity::default()).unwrap();
    let s = Settings::default();
    let e = Entity { index: 1, generation: 0 };
    sim.present_all(&s).unwrap();
    assert_eq!(sim.looks().breaks(), &[Entity {index: 0, generation: 0}, e]);
    sim.step(3);
    sim.present_all(&s).unwrap();
    assert_eq!(sim.looks().breaks(), &[e]);
    sim.present_all(&s).unwrap();
    assert!(sim.looks().breaks().is_empty());
    sim.step(1);
    sim.present(&s);
    assert_eq!(sim.looks().breaks(), &[e]);
}

// A second session shares no input or presentation state with Palette.
// Vary the loan, the number of unpresented ticks and the operation
// consuming the list. Include both published and per-view values.
pub struct Stream(Sim, View);
use super::views_word::{Style, Token};
struct Reader;
impl Game for Reader {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(super::views_word::list())
    }
    fn setup(w: &mut World, _: &()) {
        Jumps::setup(w, &());
    }
    fn tick(w: &mut World, input: &Input, _: &()) {
        Jumps::tick(w, input, &());
        if w.tick().0 % 3 == 0 {
            w.teleport(Entity { index: 0, generation: 0 });
        }
    }
    fn present(_: &Read, p: &mut Present, _: &Settings) {
        p.global(|out| {
            let style = out.look_row::<Style>("clear");
            out.instance("slot").look(Token(style.value));
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        let style = v.look_row::<Style>("dark");
        v.instance("slot").look(Token(style.value));
    }
}
impl Stream {
    pub fn new() -> Self {
        Self(Sim::new::<Reader>((), 12, Identity::default()).unwrap(), View::default())
    }
    pub fn frame(&mut self, seed: u32, first: bool) {
        let Self(sim, view) = self;
        if first || seed & 3 != 0 {
            let mut rows = LookRows::default();
            rows.set("clear", Style { value: seed & 7 });
            rows.set("dark", Style { value: seed.rotate_left(13) });
            sim.lend_look_rows(std::rc::Rc::new(rows));
        }
        sim.step(u64::from((seed >> 5) & 3));
        let s = Settings::default();
        let r = if seed & 16 == 0 {
            sim.present_all(&s).unwrap()
        } else {
            sim.present(&s)
        };
        sim.view(view, &s);
        let value = |looks: &Looks| looks.instances::<Token>().next().unwrap().1.0;
        print!(" held {} {} {} {} {:?}", value(sim.looks()), value(view.looks()),
               r.scopes_rerun, r.changed, sim.looks().breaks());
    }
}
