// The stock game crate owns every resource, checkpoint and restore here.
use exact_game_core::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
struct Args {
    seed: u8,
}

#[derive(Clone, Debug, PartialEq, Data)]
struct Blob {
    #[data(owned)]
    bytes: Vec<u8>,
}
components! { resources: [Blob] }
struct Field;

impl Game for Field {
    type Args = Args;
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(w: &mut World, args: &Args) {
        w.insert_resource(Blob { bytes: vec![args.seed, 0, 0xff, 9] });
    }
    fn tick(w: &mut World, _: &Input, args: &Args) {
        let mut value = w.resource_mut::<Blob>();
        value.bytes[1] ^= args.seed;
        value.bytes[3] = value.bytes[3].wrapping_add(1);
    }
}

fn observe(sim: &Sim) {
    for byte in &sim.world().resource::<Blob>().bytes {
        println!("{byte}");
    }
}

fn main() {
    for seed in [0, 1, 0x80, 0xff] {
        let mut sim = Sim::new::<Field>(Args { seed }, 0, Identity::default()).unwrap();
        sim.hold_confirmation();
        let checkpoint = sim.checkpoint();
        let mut other = checkpoint.open();
        observe(&sim);
        sim.step(1);
        observe(&sim);
        observe(&other);
        other.step(2);
        observe(&other);
        observe(&sim);
        sim.restore(&checkpoint).unwrap();
        observe(&sim);
        sim.restore(&checkpoint).unwrap();
        observe(&sim);
        observe(&other);
        sim.step(1);
        observe(&sim);
        observe(&checkpoint.open());
    }
}
