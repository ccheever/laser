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
    println!("reported {}",Sim::load_reported::<example::Example>(&bytes).is_ok());
}
