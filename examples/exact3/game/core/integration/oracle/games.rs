// Link the actual test games to the stock crate. Each Bell script is
// evaluated independently for each confirmation policy.
#[path = "games/mod.rs"]
mod games;
use exact_game_core::*;
use exact_game_drift::{Args, Body, Seeded};

fn hex(bytes: &[u8]) -> String {
    let mut s = String::from("x");
    for b in bytes {
        use std::fmt::Write;
        write!(s, "{b:02x}").unwrap();
    }
    s
}

fn bell(script: &str) {
    let rings: Vec<_> = script
        .split(',')
        .filter(|x| !x.is_empty())
        .map(|pair| {
            let (at, p) = pair.split_once('/').unwrap();
            (at.parse::<u64>().unwrap(), p.parse::<u8>().unwrap())
        })
        .collect();
    let mut events = data::Writer::new();
    for (at, p) in &rings {
        Tick(*at).encode(&mut events);
        Player(*p).encode(&mut events);
    }
    for (mode, policy) in [Policy::Live, Policy::Staged, Policy::Replay]
        .into_iter()
        .enumerate()
    {
        let mut sim = games::bell(&rings).unwrap();
        sim.step(310);
        let mut d = Delivery::new(sim.lifetime());
        let mut msg = data::Writer::new();
        let mut cues = data::Writer::new();
        let mut order = Vec::new();
        for outbound in sim.deliver(&mut d, policy).unwrap() {
            match outbound {
                Outbound::Message(m) => {
                    order.push(0);
                    m.encode(&mut msg);
                }
                Outbound::Cue(c) => {
                    order.push(1);
                    c.encode(&mut cues);
                }
                Outbound::Replayed(c) => {
                    order.push(2);
                    c.encode(&mut cues);
                }
            }
        }
        let again = sim.deliver(&mut d, policy).unwrap();
        println!(
            "bell {} {mode} {} {} {} {} {}",
            hex(events.as_bytes()),
            sim.emitted_digest(),
            hex(msg.as_bytes()),
            hex(cues.as_bytes()),
            hex(&order),
            again.len()
        );
    }
}

fn main() {
    for script in std::env::args().skip(1) {
        bell(&script);
    }
    let mut counted = Sim::new::<games::Counted>(Args::default(), 7, Identity::default()).unwrap();
    counted.hold_confirmation();
    counted.step(5);
    let checkpoint = counted.checkpoint();
    let denied = counted
        .fork(ForkBudget { ticks: 1, bytes: 7 })
        .err()
        .unwrap();
    let count = |s: &mut Sim| s.edit(|w| w.capability::<games::Double>().count);
    let mut fork = counted.fork(ForkBudget { ticks: 3, bytes: 8 }).unwrap();
    fork.step(3);
    counted.step(4);
    let parent = count(&mut counted);
    counted.restore(&checkpoint).unwrap();
    let mut reload = Sim::load::<games::Counted>(&counted.save()).unwrap();
    println!(
        "double {} {} {} {} {} {}",
        denied.bytes,
        denied.budget,
        count(&mut fork),
        parent,
        count(&mut counted),
        count(&mut reload)
    );

    let mut sim = exact_game_drift::start(Args {
        bodies: 64,
        movers: 1,
        clustered: false,
        drifters: 0,
        extra_roll: 0,
        seeded: Seeded::None,
    });
    sim.step(50);
    let ids: Vec<_> = sim
        .world()
        .query::<&Body>()
        .iter()
        .map(|(e, _)| e)
        .take(2)
        .collect();
    let (a, b) = (ids[0], ids[1]);
    let v = sim.edit(|w| {
        [
            w.roll(a, "aim"),
            w.roll(a, "dodge"),
            w.roll(b, "aim"),
            w.roll_n(a, "aim", 1),
            w.roll(a.index as u64, "aim"),
            w.roll("aim", "aim"),
        ]
    });
    sim.step(1);
    println!(
        "roll {} {} {} {} {} {} {} {} {} {} {} {}",
        exact_game_drift::SEED,
        a.index,
        a.generation,
        b.index,
        b.generation,
        v[0],
        v[1],
        v[2],
        v[3],
        v[4],
        v[5],
        sim.edit(|w| w.roll(a, "aim"))
    );
}
