#[path = "games/mod.rs"]
mod games;
use exact_game_core::*;
use exact_game_drift::{Args, Wind};

fn main() {
    use games::{fast, first, other, second, slow, strict, Orbit};
    macro_rules! ship {
        ($id:expr,$name:ident,$row:ident,$read:expr) => {{
            let mut sim = Sim::new::<$name::Ship>((), 1, Identity::default()).unwrap();
            sim.step(1);
            let rows = sim
                .world()
                .query::<&$name::$row>()
                .iter()
                .map(|(_, h)| ($read)(*h))
                .collect::<Vec<_>>();
            print!("ship {} {}", $id, rows.len());
            for (armor, plating) in rows {
                print!(" {armor} {plating}");
            }
            println!();
        }};
    }
    ship!(5, first, Hull, |h: first::Hull| (h.armor, 0));
    ship!(6, second, Hull, |h: second::Hull| (h.armor, h.plating));
    ship!(7, strict, Hull, |h: strict::Hull| (h.armor, h.plating));
    ship!(8, other, Mast, |h: other::Mast| (h.height, 0));
    for (a, b) in [(3u32, 5u32), (0, u32::MAX), (u32::MAX, 0), (7, 7)] {
        let mut sim =
            Sim::new::<slow::Tuned>(slow::Tuning { speed: a }, 1, Identity::default()).unwrap();
        sim.step(2);
        sim.set_args(slow::Tuning { speed: b });
        let once = Sim::load::<fast::Tuned>(&sim.save()).unwrap();
        let mut twice = Sim::load::<fast::Tuned>(&once.save()).unwrap();
        twice.step(1);
        print!("speed {a} {b}");
        for o in twice
            .deliver(&mut Delivery::new(twice.lifetime()), Policy::Live)
            .unwrap()
        {
            let Outbound::Message(m) = o else { panic!() };
            assert_eq!(m.topic, "speed");
            print!(" {} {}", m.tick.0, m.value::<u32>().unwrap());
        }
        println!();
    }
    for bodies in [0, 1, 7, 64] {
        for movers in [0, 1, 2, 7, u32::MAX] {
            for ticks in [0, 1, 9] {
                let mut sim = Sim::new::<Orbit>(
                    Args {
                        bodies,
                        movers,
                        ..Args::default()
                    },
                    1,
                    Identity::default(),
                )
                .unwrap();
                sim.step(ticks);
                print!("orbit {bodies} {movers} {ticks} ");
                for (e, t) in sim.world().query::<&Transform>().iter() {
                    print!("{:08x}", e.index.swap_bytes());
                    for f in [
                        t.0.translation.x,
                        t.0.translation.y,
                        t.0.translation.z,
                        t.0.rotation.x,
                        t.0.rotation.y,
                        t.0.rotation.z,
                        t.0.rotation.w,
                        t.0.scale.x,
                        t.0.scale.y,
                        t.0.scale.z,
                    ] {
                        print!("{:08x}", f.to_bits().swap_bytes());
                    }
                }
                println!();
            }
        }
    }
    for (tap, release, hold, end) in [
        (4, 4, 6, 9),
        (4, 5, 6, 6),
        (1, 1, 0, 12),
        (1, 3, 4, 5),
        (0, 0, 4, 11),
    ] {
        for player in 0..=2 {
            let mut sim = games::bell(&[]).unwrap();
            for (t, kind) in [
                (tap, InputKind::Pressed("tap".into())),
                (release, InputKind::Released("tap".into())),
                (hold, InputKind::Pressed("hold".into())),
                (end, InputKind::Released("hold".into())),
            ] {
                sim.input(InputEvent {
                    at: Tick(t),
                    player: Player(player),
                    kind,
                })
                .unwrap();
            }
            sim.step(12);
            let mut taps = 0u32;
            for o in sim
                .deliver(&mut Delivery::new(sim.lifetime()), Policy::Live)
                .unwrap()
            {
                let Outbound::Message(m) = o else { panic!() };
                assert_eq!(m.topic, "tapped");
                assert_eq!(m.value::<Entity>().unwrap().index, u32::from(player));
                taps |= 1 << m.tick.0;
            }
            println!(
                "bell {player} {tap} {release} {hold} {end} {taps} {}",
                sim.world().resource::<Wind>().gusts
            );
        }
    }
}
