// Feed a real Game through the pinned Sim. Only the game observes the
// decoded payloads. Queue insertion, checkpoint, pause and load are stock.
use exact_game_core::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
struct Args {
    value: u64,
    paused: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
struct Last {
    setup: u64,
    tick: u64,
}
components! { resources: [Last] }
struct Field;

impl Game for Field {
    type Args = Args;
    fn registration() -> Registration {
        Registration::new().list(list()).pause("paused")
    }
    fn setup(w: &mut World, args: &Args) {
        w.insert_resource(Last { setup: args.value, tick: 0 });
    }
    fn tick(w: &mut World, _: &Input, args: &Args) {
        w.resource_mut::<Last>().tick = args.value;
    }
}

fn enqueue(sim: &mut Sim, at: u64, value: u64, paused: bool) {
    sim.input(InputEvent {
        at: Tick(at),
        player: Player(0),
        kind: InputKind::Arguments(data::encode(&Args { value, paused })),
    }).unwrap();
}

fn observe(sim: &Sim) -> [u64; 4] {
    let read = sim.world();
    let last = read.resource::<Last>();
    [sim.tick().0, last.setup, last.tick, u64::from(sim.is_paused())]
}

fn main() {
    for seed in [0, 1, 0x8000000000000000, u64::MAX] {
        let mut sim = Sim::new::<Field>(Args { value: seed, paused: false }, 0, Identity::default()).unwrap();
        enqueue(&mut sim, 3, 10, false);
        enqueue(&mut sim, 1, 20, true);
        enqueue(&mut sim, 3, 30, false);
        let mut out = observe(&sim).to_vec();
        sim.step(3);
        out.extend(observe(&sim));
        sim.set_args(Args { value: seed ^ 7, paused: false });
        out.extend(observe(&sim));
        let mut open = sim.checkpoint().open();
        let mut load = Sim::load::<Field>(&sim.save()).unwrap();
        for value in [&mut sim, &mut open, &mut load] {
            for _ in 0..3 {
                value.step(1);
                out.extend(observe(value));
            }
        }
        for word in out {
            println!("{word}");
        }
    }
}
