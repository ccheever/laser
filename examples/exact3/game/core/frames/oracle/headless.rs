fn route<const R:u8>(ticks:u32) {
    let mut sim=Sim::new::<Headless<R>>((),0,Identity::default()).unwrap();
    for _ in 0..ticks { sim.step(1); }
    for drain in 0..2 {
        if drain!=0 { sim.step(1); }
        sim.present(&Settings::default());
        let marks=sim.looks().breaks();
        assert!(marks.iter().all(|e|sim.world().alive(*e)));
        let mut words=vec![u32::from(R),ticks,drain,u32::try_from(marks.len()).unwrap()];
        for e in marks { words.extend([e.index,e.generation]); }
        println!("headless {words:?}");
    }
}
pub fn trace() {
    for ticks in [8,64] {
        route::<0>(ticks);
        route::<1>(ticks);
        route::<2>(ticks);
    }
}
