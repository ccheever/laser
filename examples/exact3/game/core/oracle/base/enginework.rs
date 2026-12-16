use exact_game_core::*;
use exact_game_physics_3d::{self as physics,mesh_windows,Physics3D,TriMesh3D,RigidBody3D};
#[derive(Default)]
struct Index;
impl mesh_windows::Index for Index {
    fn read(_: &TriMesh3D)->Option<Self> { Some(Index) }
    fn clusters(&self,_:[[f64;2];2],_:impl FnMut(usize)) {}
}

struct Tier<const M:bool, const R:bool>;
impl<const M:bool,const R:bool> Game for Tier<M,R>{
    type Args=();
    fn registration()->Registration {
        let reg=Registration::new();
        match (M,R) {
            (false,false)=>physics::register(reg),
            (false,true)=>physics::register_rolling(reg),
            (true,false)=>mesh_windows::register::<Index>(reg),
            (true,true)=>mesh_windows::register_rolling::<Index>(reg),
        }
    }
    fn setup(_: &mut World,_:&()){}
    fn tick(_: &mut World,_:&Input,_:&()){}
}
fn run<const M:bool,const R:bool>() {
    let owned=<RigidBody3D as Component>::LIST;
    let registration=Tier::<M,R>::registration();
    let list=registration.lists().iter().find(|l|l.id==owned).unwrap();
    for x in [owned.0,M as u64,R as u64]{eprintln!("{x}");}
    let mut sim=Sim::new::<Tier<M,R>>((),1,Identity::default()).unwrap();
    sim.edit(|w|{
        let first=w.capability::<Physics3D>() as *const Physics3D;
        for i in 0..4 {
            if i==1 {physics::initialize(w,None);}
            let step=physics::step(w);
            let cap=w.capability::<Physics3D>();
            for x in [owned.0,list.columns.len() as u64,list.resources.len() as u64,
                      data::fnv1a(cap.name().as_bytes()),step.is_ok() as u64,
                      std::ptr::eq(first,cap) as u64] {println!("{x}");}
        }
    });
}
fn main(){
    run::<false,false>();
    run::<true,false>();
    run::<false,true>();
    run::<true,true>();
}
