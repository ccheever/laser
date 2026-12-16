use exact_game_core::{components, Data, Game, Identity, Input, Registration, Sim, World};
#[derive(Clone, Copy, Data)]
struct Item(u8);
components! { saved: [Item] }

struct Scene<const ROWS:usize>;
impl<const N:usize> Game for Scene<N> {
    type Args=();
    fn registration()->Registration { Registration::new().page_rows(N).list(list()) }
    fn setup(w:&mut World,_:&()) {
        for n in 0..516 {
            if n==3 {w.spawn(());} else {w.spawn(Item(n as u8));}
        }
    }
    fn tick(_:&mut World,_:&Input,_:&()) {}
}

fn main() {
    let sim=Sim::new::<Scene<64>>((),3,Identity::default()).unwrap();
    let raw=sim.save();
    let loaded=Sim::load::<Scene<512>>(&raw).unwrap();
    let values:Vec<_>=loaded.world().query::<&Item>().iter().map(|(_,x)|x.0).collect();
    println!("{values:02x?}");
}
