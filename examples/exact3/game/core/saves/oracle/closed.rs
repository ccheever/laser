// Equal-tick events, distinct setup/current words, an empty claim, an
// absent slot and a byte sequence through the actual public save API.
use exact_game_core::{components, Data, Game, Identity, Input, Registration, Sim, World};

#[derive(Clone, Copy, Default, Data)]
struct Args { value:u32, paused:bool }
#[derive(Clone, Data)]
struct Blob { #[data(owned)] bytes: Vec<u8> }
#[derive(Clone, Copy, Data)]
struct Empty {}
#[derive(Clone, Copy, Data)]
struct Missing { byte:u8 }
#[derive(Clone, Copy, Data)]
struct Setup { byte:u8 }

components! { resources: [Blob, Empty, Missing, Setup] }

struct Closed;
impl Game for Closed {
    type Args=Args;
    fn registration()->Registration {
        Registration::new().list(list()).pause("paused")
            .computed::<Setup,Args>(|args|Setup { byte:args.value as u8 })
    }
    fn setup(world:&mut World,_:&Args) {
        world.insert_resource(Blob { bytes:vec![0,255,42] });
        world.insert_resource(Empty {});
    }
    fn tick(_:&mut World,_:&Input,_:&Args) {}
}

fn main() {
    let args=|value|Args { value, paused:false };
    let mut sim=Sim::new::<Closed>(args(3),7,Identity::default()).unwrap();
    sim.set_args(args(5));
    sim.step(1);
    sim.set_args(Args { value:7, paused:true });
    sim.set_args(args(11));
    let bytes=sim.save();
    println!("{bytes:02x?}");
    let mut loaded=Sim::load::<Closed>(&bytes).unwrap();
    println!("{:02x?}",loaded.save());
    loaded.step(1);
    println!("{:02x?}",loaded.save());
}
