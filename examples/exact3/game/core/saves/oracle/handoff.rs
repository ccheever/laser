use exact_game_core::{Game,Identity,Input,Registration,Sim,World};
const OLD:Identity=Identity{logic:19,content:21};
const NEW:Identity=Identity{logic:22,content:23};
struct Build;
impl Game for Build {
    type Args=u32;
    fn registration()->Registration {Registration::new().continues(NEW,OLD,vec![])}
    fn setup(_: &mut World,_:&u32) {}
    fn tick(_: &mut World,_:&Input,_:&u32) {}
}
fn main() {
    let mut game=Sim::new::<Build>(19,44,OLD).unwrap();
    game.set_args(53u32);
    game.set_args(77u32);
    let bytes=game.save();
    match Sim::load_reported::<Build>(&bytes) {
        Ok((mut sim,_))=>{
            println!("{:?} {}",Sim::identity_of(&sim.save()),sim.hash());
            sim.step(1);
            println!("{}",sim.hash());
        }
        Err(e)=>println!("refused {e}"),
    }
    match Sim::adopt_save::<Build>(&bytes,NEW,None) {
        Ok((sim,outcome))=>println!("{} {:?} {}",outcome.as_str(),Sim::identity_of(&sim.save()),sim.hash()),
        Err(e)=>println!("refused {e}"),
    }
}
