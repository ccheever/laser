// Feed exactly the same game and frame stream through the reference and
// the integrated library. Compare the public projection as well as counts.
struct Palette;
impl Game for Palette {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(_: &Read, p: &mut Present, s: &Settings) {
        p.global(|out| {
            out.instance("slot").look(Token(if s.dark { 1 } else { u32::MAX }));
            if s.increased_contrast {
                out.instance("sometimes").look(Token(0));
            }
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        let n = v.size_points().width as u32;
        for i in 0..8 {
            let at = if n & 256 == 0 { i } else { 7 - i };
            if n & (1 << at) != 0 {
                let t = Token((n >> (9 + at)) & 3);
                if at < 4 {
                    v.look(Entity { index: at, generation: 1 }, t);
                } else {
                    v.instance(&at).look(t);
                }
            }
        }
    }
}

fn generated_turns() {
    let mut sim = Sim::new::<Palette>((), 23, Identity::default()).unwrap();
    let mut views = [View::default(), View::default()];
    let mut stream = notifications::Stream::new();
    let mut seed = 0x361a4a9bu32;
    for turn in 0..1024 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = &mut views[turn % 2];
        let width = match turn % 32 {
            0 | 1 => 0,
            2..=5 => 255,
            6 | 7 => 0x3ffff,
            _ => seed >> 12,
        };
        v.resize(Size { width: width as f32, height: 1.0 }, 1.0);
        let r = sim.view(v, &Settings::default());
        let looks = v.looks();
        print!("{turn} {width} {r:?} {} {}", looks.len(), looks.serial());
        for i in 0..4 {
            let key = Owner::Entity(Entity { index: i, generation: 1 });
            print!(" {:?}", looks.row::<Token>(&key));
        }
        for (owner, item) in looks.instances::<Token>() {
            print!(" {owner:?} {item:?}");
        }
        let options = Settings {
            dark: seed & 0x4000 != 0,
            increased_contrast: seed & 0x8000 != 0,
            ..Settings::default()
        };
        let proof = sim.present_all(&options);
        // The live report may skip a scope that the detached run
        // recomputes. Compare every public field common to both profiles.
        let report = proof.map(|r| {
            #[cfg(not(reference))]
            assert!(r.outside_read.is_none());
            (r.added, r.changed, r.removed, r.kept, r.scopes_rerun,
             r.scopes_always, r.outside_changed)
        });
        print!(" {report:?} {}", sim.looks().serial());
        for (owner, _) in sim.looks().instances::<Token>() {
            print!(" {owner:?} {:?}", sim.looks().row::<Token>(owner));
        }
        stream.frame(seed, turn == 0);
        println!();
    }
}
