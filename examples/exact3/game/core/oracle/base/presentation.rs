// The Field and Seen types and the entire game are original present_cost.rs.
include!("field.rs");

fn fields() {
    for n in [1, 2, 7, 64, 1000, 64000] {
        let mut sim = Sim::new::<Field>(n, 1, Identity::default()).unwrap();
        let entity = sim.world().query::<&Value>().iter().next().unwrap().0;
        for ticks in [1, 1, 1, 0, 2, 0, 3, 1, 0] {
            sim.step(ticks);
            let report = sim.present(&Settings::default());
            let looks = sim.looks();
            let now = looks.get::<Seen>(entity).unwrap().0;
            let old = looks.before::<Seen>(entity).map_or(0, |v| v.0);
            for word in [report.added, report.changed, u64::from(now), u64::from(old)] {
                println!("{word}");
            }
        }
    }
}

mod resize {
    include!("resize.rs");

    pub fn check() {
        let sim = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
        let size = Size { width: 100., height: 80. };
        let mut view = View::new(ViewId(7), size, 1.)
            .with_anchor("edge", Rect { x: 3., ..Rect::default() })
            .with_safe_area(Insets { top: 4., ..Insets::default() });
        for i in 0..3 {
            if i == 1 {
                view.resize(Size { width: 200., height: 120. }, 2.);
            }
            let report = sim.view(&mut view, &Settings::default());
            let overlay = view.looks().instances::<Overlay>().next().unwrap().1.0;
            let camera = view.camera().unwrap().0;
            assert_eq!(camera.pose, math::Pose::IDENTITY);
            let Lens::Orthographic { height, .. } = camera.lens else { panic!() };
            for word in [report.added, report.kept, u64::from(overlay), u64::from(height.to_bits())] {
                println!("{word}");
            }
        }
    }
}

fn main() {
    fields();
    resize::check();
}
