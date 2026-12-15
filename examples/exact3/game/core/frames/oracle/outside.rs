fn route<const R: u8>() {
    let mut sim = Sim::new::<Outside<R>>((), 1, Identity::default()).unwrap();
    for n in [0,1,0,1] {
        sim.edit(|w| match R {
            0 | 5 | 6 => w.resource_mut::<Amount>().0 = n,
            3 => w.set_parent(entity(1), (n == 1).then_some(entity(0))).unwrap(),
            _ => w.require_mut::<Value>(entity(0)).0 = n,
        });
        let r = sim.present(&Settings::default());
        let shown = sim.looks().get::<Seen>(entity(0)).map_or(255, |s| s.0);
        println!("outside {R} {n} {} {} {} {} {} {} {shown}", u8::from(r.outside_changed),
            r.scopes_rerun, r.added, r.changed, r.removed, r.kept);
    }
}
pub fn trace() {
    route::<0>();
    route::<1>();
    route::<2>();
    route::<3>();
    route::<4>();
    route::<5>();
    route::<6>();
}
