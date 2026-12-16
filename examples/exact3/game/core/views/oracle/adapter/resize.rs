// Run the private producer's original check with a closed registration.
// The normal Cargo target also runs independently without this binding.
include!(concat!(env!("RUST_TREE"), "/game/core/tests/view_resize.rs"));

#[cfg(not(reference))]
struct Sim;
#[cfg(not(reference))]
impl Sim {
    fn new<G: Game>(args: G::Args, seed: u64, identity: Identity)
        -> Result<exact_game_core::Sim, SimError>
    {
        let mut sim = exact_game_core::Sim::new::<G>(args,seed,identity)?;
        sim.views_bind(|_, v| v.views_resize(Overlay, |x| x.0));
        Ok(sim)
    }
}

pub fn run() {
    check(false);
    assert!(std::panic::catch_unwind(|| check(true)).is_err());
    let mut sim = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
    let mut v = View::default().with_anchor("edge", Rect { x: 3., ..Rect::default() })
        .with_safe_area(Insets { top: 4., ..Insets::default() });
    let settings = Settings::default();
    let present = sim.present(&settings);
    assert_eq!((present.added, present.changed, present.removed), (0,0,0));
    assert!(sim.present_all(&settings).is_ok());
    assert_eq!(sim.looks().len(),0);
    for i in 0..3 {
        v.resize(Size { width: 100. + i as f32, height: 80. }, 1.);
        let report = sim.view(&mut v, &settings);
        assert_eq!((report.added,report.kept), if i==0 {(1,0)} else {(0,1)});
        let (owner, item) = v.looks().instances::<Overlay>().next().unwrap();
        assert_eq!(item.0,7);
        let Owner::Instance {key,..}=owner else {panic!()};
        assert_eq!(&**key, &0u32.to_le_bytes());
        let camera=v.camera().unwrap().0;
        assert_eq!(camera.pose, math::Pose::IDENTITY);
        let Lens::Orthographic {height,..}=camera.lens else {panic!()};
        assert_eq!(height.to_bits(),12f32.to_bits());
    }
}
