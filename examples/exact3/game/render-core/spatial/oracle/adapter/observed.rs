// Include actual stock or adapted bodies from the corresponding workspace.
#![allow(dead_code,unused_imports)]
use exact_game_core::math::{Pose,Vec3};
mod order {
    pub const CHUNK:u32=512;
    #[derive(Debug)]
    pub struct Entry(pub (u64,u32,u16),pub u32);
}
use order::{CHUNK,Entry};
struct Record { sort:u64 }
struct Row { record:Record, owner:u32, part:u32 }
struct Spatial { keep:bool }
struct Store { state:Option<Spatial>, revision:u64 }
impl Store { fn spatial_mut(&mut self)->Option<&mut Spatial>{ self.state.as_mut() } }
struct Slot { store:Store }
struct Renderer { slots:Vec<Slot>, epoch:u64 }
include!("methods.rs");

fn main() {
    let mut b=Box3{lo:-Vec3::ONE,hi:Vec3::ONE};
    b.union(Box3{lo:Vec3::ZERO,hi:Vec3::ONE*2.});
    println!("union {:?}",[b.lo.x,b.lo.y,b.lo.z,b.hi.x,b.hi.y,b.hi.z].map(f32::to_bits));
    let row=Row{record:Record{sort:0x100000008},owner:33,part:0x10003};
    println!("entry {:?}",row.entry(19));
    let mut r=Renderer{slots:vec![Slot{store:Store{state:Some(Spatial{keep:false}),
                                                 revision:u64::MAX}}],epoch:3};
    for v in [false,true,true,false] {
        r.keep_all(v);
        let s=&r.slots[0].store;
        println!("keep {} {} {}",s.state.as_ref().unwrap().keep,s.revision,r.epoch);
    }
    let mut boxes=Boxes::default();
    boxes.touch(0,Some(0));
    boxes.clean(0);
    let items=[Entry((0,1,0),0),Entry((1<<31,1,1),1)];
    boxes.refit(0,&items,|i|{
        let p=Vec3::new(i as f32*4.,0.,0.5);
        Some(Box3{lo:p,hi:p})
    });
    let planes=Planes::new(&[1.,0.,0.,0.,0.,1.,0.,0.,0.,0.,1.,0.,0.,0.,0.,1.]);
    let mut spans=vec![(0,2)];
    boxes.filter(&mut spans,&planes);
    println!("bands {spans:?}");
}
