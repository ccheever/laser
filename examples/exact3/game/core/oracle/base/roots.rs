use exact_game_core::*;

struct Empty;
impl Game for Empty {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}

fn inspect(cp:&Checkpoint, original:&Sim) {
    let a=cp.open();
    let b=cp.open();
    let mut grand=a;
    let next=grand.checkpoint();
    let third=next.open();
    for word in [
        cp.tick().0,
        grand.tick().0,
        grand.confirmed_through().map_or(u64::MAX,|t|t.0),
        u64::from(grand.lifetime()!=original.lifetime()),
        u64::from(grand.lifetime()!=b.lifetime()),
        u64::from(grand.lifetime()!=third.lifetime()),
        u64::from(third.lifetime()!=original.lifetime()),
        next.tick().0,
        third.tick().0,
        third.confirmed_through().map_or(u64::MAX,|t|t.0),
        u64::from(grand.save()==b.save() && grand.save()==third.save()),
    ] { println!("{word}"); }
}
fn main() {
    let mut sim=Sim::new::<Empty>((),77,Identity::default()).unwrap();
    let mut held=Vec::new();
    for n in [0u64,1,1,2,7,9] {
        if n>sim.tick().0 { sim.step(n-sim.tick().0); }
        eprintln!("{n}");
        let mut cp=sim.checkpoint();
        cp.release_inputs(Tick(n));
        held.push(cp);
    }
    for i in [3usize,1,3,5,0,2,4,0] {
        eprintln!("{i}");
        inspect(&held[i],&sim);
    }
}
