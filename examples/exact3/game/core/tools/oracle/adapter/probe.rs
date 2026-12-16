use exact_game_core::*;

#[test]
fn capability_and_allocator() {
    let mut a = Sim::new::<tools::Meter>((), 3, Identity::default()).unwrap();
    let mut b = Sim::new::<tools::Meter>((), 3, Identity::default()).unwrap();
    let entity = Entity {
        index: 0,
        generation: 0,
    };
    b.edit(|w| w.require_mut::<tools::Gauge>(entity).peak = 4);
    let d = a.first_difference(&b).unwrap().unwrap();
    assert_eq!(d.section, Section::Component(tools::Gauge::ID));
    assert_eq!(d.entity, Some(entity));
    assert_eq!(d.field, [1]);
    assert!(d.describe(&tools::Meter::registration()).contains("peak"));
    assert_eq!(
        a.first_difference_except(&b, &[tools::Gauge::ID]).unwrap(),
        None
    );
    let mut x = a.save();
    assert_eq!(x.split_off(x.len() - 4), [0; 4]);
    x.extend_from_slice(&[1, 0, 0, 0, 1, 0, 0, 0, b'c', 1, 0, 0, 0, 1]);
    let mut identity = x.clone();
    identity[12] ^= 1;
    assert_eq!(
        first_difference(&x, &identity).unwrap().unwrap().section,
        Section::Identity
    );
    let mut y = x.clone();
    *y.last_mut().unwrap() = 2;
    let d = first_difference(&x, &y).unwrap().unwrap();
    assert_eq!(d.section, Section::Capability("c".into()));
    assert_eq!(
        (d.a.as_str(), d.b.as_str()),
        ("byte 0 = 0x01", "byte 0 = 0x02")
    );
    let plain = a.save();
    a.held_moves().push(InputEvent {
        at: Tick(1),
        player: Player(0),
        kind: InputKind::Pointer(Pointer {
            position: [9, 0],
            view_size: [64, 64],
            view: 0,
            phase: PointerPhase::Move,
            ray: None,
        }),
    });
    let changed = first_difference(&plain, &a.save()).unwrap().unwrap();
    assert_eq!(changed.section, Section::Input);
    assert_eq!(changed.a, "absent");
    a.held_moves().clear();
    a.edit(|w| {
        w.despawn(entity);
    });
    assert_eq!(
        a.first_difference(&b).unwrap().unwrap().section,
        Section::Allocator
    );
}

// One line per scenario, compared byte for byte with the stock test binary.
#[test]
fn live_reports() {
    use tools::{Gauge, Habit, Probe, Probing};
    let n: usize = std::env::var("TOOLS_SAMPLES").map_or(256, |s| s.parse().unwrap());
    let mut seed = 0x2847_162a_3e90_481fu64;
    for case in 0..n {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let habit = [
            Habit::None,
            Habit::BigResource,
            Habit::BigResourceAtTimes,
            Habit::HeldOnly,
        ][case % 4];
        let args = Probing {
            habit,
            fixed: seed & 1 != 0,
        };
        let mut sim = Sim::new::<Probe>(args, seed, Identity::default()).unwrap();
        let e = |index| Entity {
            index,
            generation: 0,
        };
        let watch = sim.watch::<Gauge>(e(0));
        sim.advance(1, &Settings::default());
        let mut events = vec![];
        for i in 0..(seed >> 24) % 23 {
            let kind = if i % 2 == 0 {
                InputKind::Pressed("fire".into())
            } else {
                InputKind::Released("fire".into())
            };
            events.push(InputEvent {
                at: Tick(1 + i / 3),
                player: Player(0),
                kind,
            });
        }
        for event in &events {
            sim.input(event.clone()).unwrap();
        }
        sim.edit(|w| {
            for i in 0..20 {
                if (seed >> i) & 1 != 0 {
                    w.require_mut::<Gauge>(e(i)).level = (seed >> 32) as u32 % 99;
                }
                if (seed >> (i + 32)) & 1 != 0 {
                    w.despawn(e(i));
                }
            }
        });
        let mut meter = Sim::new::<tools::Meter>((), seed, Identity::default()).unwrap();
        let mut twin = meter.permuted(seed.rotate_left(5));
        if seed & 2 != 0 {
            twin.edit(|w| w.require_mut::<Gauge>(e(0)).peak = 99);
        }
        let script = Script {
            events,
            ticks: (seed >> 8) % 6,
        };
        let order = first_order_dependence(&meter, &twin, &script);
        let before = sim.why_awake();
        sim.step((seed >> 13) % 20);
        let after = sim.why_awake();
        println!(
            "LIVE {seed} {order:?} {before:?} {after:?} {:?} {:?}",
            sim.watched(&watch),
            sim.warnings()
        );
    }
}

// This warning has an engine site in warn.rs, not a game site.
struct ReadProbe;
impl Game for ReadProbe {
    type Args = ();
    fn registration() -> Registration {
        tools::Probe::registration()
    }
    fn setup(w: &mut World, _: &()) {
        tools::Probe::setup(w, &tools::Probing::default());
    }
    fn tick(w: &mut World, _: &Input, _: &()) {
        w.resource_mut::<tools::Ledger>().cells[0] += 1;
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        let v = w.resource::<tools::Ledger>().cells[0];
        p.each::<tools::Gauge>(w, |_, _, out| {
            out.look(tools::Glint(Track {
                value: f32::from(v),
                target: 1.0,
                start: Tick(1),
                phase: Default::default(),
                ticks: 6,
                curve: Curve::Linear,
            }));
        });
    }
}
#[test]
fn presentation_site() {
    let mut sim = Sim::new::<ReadProbe>((), 1, Identity::default()).unwrap();
    sim.present(&Settings::default());
    for _ in 0..2 {
        sim.advance(1, &Settings::default());
    }
    let warnings = sim.warnings();
    let w = warnings
        .iter()
        .find(|w| w.kind == WarningKind::PresentOutside)
        .unwrap();
    println!("SITE {w:?}");
}
