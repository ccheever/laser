// Public doors for the closed registration, scalar codec, event directory
// and detached membership rebuild. Run against stock and integrated Core.
use exact_game_core::{Game, Identity, Input, Registration, Sim, World};

struct Scene;
impl Game for Scene {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(w:&mut World,_:&()) {
        let root=w.spawn(());
        let child=w.spawn(());
        w.set_parent(child,Some(root)).unwrap();
    }
    fn tick(_:&mut World,_:&Input,_:&()) {}
}

mod example {
    use super::*;
    use exact_game_core::{components,Data};
    #[derive(Clone,Copy,Data)]
    pub struct Total(pub u32);
    components! { resources: [Total] }
    pub struct Example;
    impl Game for Example {
        type Args=bool;
        fn registration()->Registration { Registration::new().list(list()) }
        fn setup(w:&mut World,_:&bool) { w.insert_resource(Total(0)); }
        fn tick(_:&mut World,_:&Input,_:&bool) {}
    }
}

// Even when the scalar bool path uses shared preparation, a record
// with one bool must still exercise the general flat record converter.
#[derive(Clone,Copy,Default,exact_game_core::Data)]
struct Flag(bool);
struct RecordGame;
impl Game for RecordGame {
    type Args=Flag;
    fn registration()->Registration { Registration::new() }
    fn setup(_:&mut World,_:&Flag) {}
    fn tick(_:&mut World,_:&Input,_:&Flag) {}
}

fn main() {
    let sim=Sim::new::<Scene>((),3,Identity::default()).unwrap();
    let scene=sim.save();
    println!("scene {scene:02x?}");
    println!("members {}",Sim::load::<Scene>(&scene).is_ok());
    let mut game=Sim::new::<example::Example>(true,4,Identity::default()).unwrap();
    game.set_args(false);
    let bytes=game.save();
    println!("saved {bytes:02x?}");
    match Sim::load::<example::Example>(&bytes) {
        Ok(mut sim)=>{
            println!("loaded {:02x?}",sim.save());
            sim.step(1);
            println!("step {:02x?}",sim.save());
        },
        Err(_)=>println!("refused"),
    }
    let record=Sim::new::<RecordGame>(Flag(true),7,Identity::default()).unwrap().save();
    println!("flat {}",Sim::load_reported::<RecordGame>(&record).is_ok());
    println!("reported {}",Sim::load_reported::<example::Example>(&bytes).is_ok());
}
