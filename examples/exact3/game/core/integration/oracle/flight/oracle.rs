use exact_game_core::{Delivery, Outbound, Policy};
use exact_game_drift::{start, Args, Body, Drifter, Reach, Seeded, SEED};

fn run(args: Args, ticks: u64) {
    let mut sim = start(args);
    sim.step(ticks);
    let mut delivery = Delivery::new(sim.lifetime());
    let count = sim
        .deliver(&mut delivery, Policy::Live)
        .unwrap()
        .into_iter()
        .filter(|o| matches!(o, Outbound::Message(_)))
        .count();
    let world = sim.world();
    print!(
        "{SEED} {ticks} {} {} {} {} {} {} {count} ",
        args.bodies,
        args.movers,
        args.drifters,
        args.extra_roll,
        args.clustered,
        args.seeded == Seeded::Stream
    );
    let mut seen = 0;
    for (id, (body, reach, drifter)) in world.query::<(&Body, &Reach, Option<&Drifter>)>().iter() {
        assert_eq!((id.index, id.generation), (seen, 0));
        seen += 1;
        for f in [
            body.position.x,
            body.position.y,
            body.velocity.x,
            body.velocity.y,
            reach.distance,
            drifter.map_or(0.0, |d| d.phase),
        ] {
            print!("{:08x}", f.to_bits().swap_bytes());
        }
        print!("{:02x}", drifter.is_some() as u8);
    }
    assert_eq!(seen, args.bodies);
    println!();
}

fn extreme(bits: u32, variant: u32) -> f32 {
    use exact_game_core::math::Vec2;
    use exact_game_drift::Wind;
    let x = f32::from_bits(std::hint::black_box(bits));
    let mut sim = start(Args {
        bodies: 1,
        ..Args::default()
    });
    let id = sim.world().query::<&Body>().iter().next().unwrap().0;
    sim.edit(|w| {
        let mut values = [1.0f32, -1.0, 1.0, -1.0, 0.0, 0.0, 0.0, 0.0];
        if variant == 8 {
            values[0] = 0.0;
            values[1] = 0.0;
            values[4] = x;
        } else {
            values[variant as usize] = x;
        }
        let [a, b, c, d, e, f, g, h] = values;
        *w.require_mut::<Body>(id) = Body {
            position: Vec2::new(a, b),
            velocity: Vec2::new(c, d),
        };
        w.require_mut::<Reach>(id).distance = e;
        w.require_mut::<Drifter>(id).phase = f;
        w.resource_mut::<Wind>().push = Vec2::new(g, h);
    });
    sim.step(1);
    let mut delivery = Delivery::new(sim.lifetime());
    let crossed = sim
        .deliver(&mut delivery, Policy::Live)
        .unwrap()
        .into_iter()
        .filter(|o| matches!(o, Outbound::Message(_)))
        .count();
    let w = sim.world();
    let b = w.get::<Body>(id).unwrap();
    let r = w.get::<Reach>(id).unwrap();
    let phase = w.get::<Drifter>(id).unwrap().phase;
    print!("edge {bits} {variant} {SEED} {crossed} ");
    for f in [
        b.position.x,
        b.position.y,
        b.velocity.x,
        b.velocity.y,
        r.distance,
        phase,
    ] {
        print!("{:08x}", f.to_bits().swap_bytes());
    }
    println!("01");
    b.position.x
}

fn main() {
    extreme(41f32.to_bits(), 8);
    let dx = extreme(0, 0);
    extreme((-dx).to_bits(), 0);
    for v in 0..8 {
        for x in [
            0,
            0x80000000,
            0x7f800000,
            0xff800000,
            0x7fc00000,
            1,
            40f32.to_bits(),
            40f32.to_bits() + 1,
        ] {
            if x != 0 || v != 0 {
                extreme(x, v);
            }
        }
    }
    for seeded in [Seeded::None, Seeded::Stream] {
        for extra_roll in [0, 8] {
            run(
                Args {
                    movers: 1,
                    drifters: 0,
                    extra_roll,
                    seeded,
                    ..Args::default()
                },
                50,
            );
        }
    }
    for ticks in [0, 1, 10, 11, 201, 421, 600] {
        run(Args::default(), ticks);
    }
    run(
        Args {
            movers: 0,
            ..Args::default()
        },
        3,
    );
    run(
        Args {
            movers: 4,
            drifters: 4,
            bodies: 63,
            clustered: true,
            ..Args::default()
        },
        8,
    );
    let mut seed = 0xca11ab1eu32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        run(
            Args {
                bodies: 1 + seed % 64,
                movers: (seed >> 6) % 8,
                drifters: (seed >> 10) % 5,
                clustered: seed & (1 << 16) != 0,
                extra_roll: (seed >> 18) % 16,
                seeded: if seed >> 31 == 0 {
                    Seeded::None
                } else {
                    Seeded::Stream
                },
            },
            u64::from((seed >> 24) % 32),
        );
    }
}
