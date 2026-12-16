// Expose fields only for these three registered concrete types.
// The method receivers and clone observer are the game's original ones.
// The reference driver uses only run(), which calls the original Rig methods.
pub(crate) fn project(
    value: &mut dyn std::any::Any,
) -> Option<(u32, &mut f32, Option<&AtomicU32>)> {
    if value.is::<Counter>() {
        let c = value.downcast_mut::<Counter>().unwrap();
        Some((1, &mut c.position, Some(&c.counts[0])))
    } else if value.is::<InsetRig<false>>() {
        Some((
            2,
            &mut value.downcast_mut::<InsetRig<false>>().unwrap().0,
            None,
        ))
    } else {
        value
            .downcast_mut::<InsetRig<true>>()
            .map(|r| (3, &mut r.0, None))
    }
}

struct Motion;
impl Game for Motion {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn view(_: &Read, v: &mut ViewTick) {
        let width = v.size_points().width;
        let x = v.anchor("wallet").map_or(0.0, |rect| rect.x);
        if width == 3.0 {
            v.rig(|| InsetRig::<true>(x)).0 = x;
        } else if width == 2.0 {
            v.rig(|| InsetRig::<false>(x)).0 = x;
        } else if width == 4.0 {
            v.clear_rig();
        } else {
            v.rig(Counter::default);
        }
    }
}

pub fn run() {
    let mut sim = Sim::new::<Motion>((), 4, Identity::default()).unwrap();
    let s = Settings::default();
    let size = |width| Size { width, height: 12. };
    let make = |width, x| {
        View::new(ViewId(1), size(width), 1.).with_anchor(
            "wallet",
            Rect {
                x,
                ..Rect::default()
            },
        )
    };
    let mut a = make(1., 0.);
    sim.view(&mut a, &s);
    assert_eq!(*a.camera().unwrap().0, camera(1.));
    let kept = a.keep();
    sim.step(1);
    sim.view(&mut a, &s);
    assert_eq!(*a.camera().unwrap().0, camera(2.));
    a.cut_rig();
    sim.view(&mut a, &s);
    assert_eq!(*a.camera().unwrap().0, camera(1.));
    a.put_back(&sim, kept).unwrap();
    sim.view(&mut a, &s);
    assert_eq!(*a.camera().unwrap().0, camera(2.));
    let mut b = make(2., 12.);
    sim.view(&mut b, &s);
    assert_eq!(*b.camera().unwrap().0, camera(12.));
    let mut c = make(2., 24.);
    c.put_back(&sim, b.keep()).unwrap();
    sim.view(&mut c, &s);
    assert_eq!(*c.camera().unwrap().0, camera(24.));
    c.resize(size(3.), 1.);
    sim.view(&mut c, &s);
    assert_eq!(*c.camera().unwrap().0, camera(24.));
    c.resize(size(3.), 2.);
    sim.view(&mut c, &s);
    assert_eq!(*c.camera().unwrap().0, camera(0.));
    c.resize(size(4.), 1.);
    sim.view(&mut c, &s);
    assert!(c.camera().is_none());
}
