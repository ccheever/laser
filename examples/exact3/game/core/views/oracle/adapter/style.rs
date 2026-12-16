use exact_game_core::*;
use super::views_word::Style;
use std::rc::Rc;

struct Picture;
impl Game for Picture {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(super::views_word::list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(_: &Read, p: &mut Present, _: &Settings) {
        p.global(|out| {
            let style = out.look_row::<Style>("clear");
            out.instance("clear").look(super::views_word::Token(style.value));
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        let n = v.look_row::<Style>("clear").value;
        assert_eq!(n, if v.size_points().width > 1.0 { 29 } else { u32::MAX });
        assert_eq!(v.look_row::<Style>("dark").value, 0);
    }
}

pub fn run() {
    let mut sim = Sim::new::<Picture>((), 42, Identity::default()).unwrap();
    let mut rows = LookRows::default();
    rows.set("clear", Style { value: u32::MAX });
    rows.set("dark", Style { value: 0 });
    let old = Rc::new(rows);
    let mut v = View::new(ViewId(1), Size {width: 1., height: 1.}, 1.);
    let s = Settings::default();
    sim.lend_look_rows(old.clone());
    sim.prepare_view(&mut v, &s);
    sim.view(&mut v, &s);
    #[cfg(not(reference))]
    assert_eq!(old.work(), (8, 0));
    sim.present_all(&s).unwrap();
    assert_eq!(sim.looks().instances::<super::views_word::Token>().next().unwrap().1.0, u32::MAX);
    let mut next = (*old).clone();
    next.set("clear", Style {value: 29});
    sim.lend_look_rows(Rc::new(next));
    v.resize(Size {width: 2., height: 1.}, 1.);
    sim.view(&mut v, &s);
    assert_eq!(sim.present_all(&s).unwrap().changed, 1);
    assert_eq!(sim.looks().instances::<super::views_word::Token>().next().unwrap().1.0, 29);
    sim.lend_look_rows(old);
    v.resize(Size {width: 1., height: 1.}, 1.);
    sim.view(&mut v, &s);
}
