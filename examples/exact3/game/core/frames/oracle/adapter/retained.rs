// A stable declaration changes its clock dependency, then sleeps until
// the second threshold. The old deadline must no longer wake the scope.
use exact_game_core::*;
#[derive(Clone,Copy,Data)]
struct Limit(u64);
#[derive(Clone,Copy,PartialEq)]
struct Answer(bool);
components! { resources: [Limit], looks: [Answer], }
struct Scene;
impl Game for Scene {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(w:&mut World,_:&()) { w.insert_resource(Limit(2)); }
    fn tick(_: &mut World,_:&Input,_:&()) {}
    fn present(w:&Read,p:&mut Present,_:&Settings) {
        p.global(|out| {
            let limit=w.resource::<Limit>().0;
            out.instance("timer").look(Answer(w.before(Tick(limit))));
        });
    }
}
fn main() {
    let mut sim=Sim::new::<Scene>((),1,Identity::default()).unwrap();
    for tick in 0..=5 {
        if tick>0 { sim.step(1); }
        if tick==1 { sim.edit(|w| w.insert_resource(Limit(4))); }
        let r=sim.present(&Settings::default());
        let shown=sim.looks().instances::<Answer>().next().unwrap().1.0;
        println!("{tick} {shown} {} {} {} {}",r.added,r.changed,r.kept,r.scopes_rerun);
    }
}
