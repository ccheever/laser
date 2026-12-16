use exact_game_core::*;
include!("spatial_door.rs");

#[derive(Clone,Copy,Debug,Data)]
pub struct Weight(u32);
#[derive(Clone,Copy,Debug,Data)]
pub struct Target(u32);
components! {saved: [Weight,Target]}

struct Scene;
impl Game for Scene {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()).capability(None,Door::made) }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn main(){
    let mut sim=Sim::new::<Scene>((),1,Identity::default()).unwrap();
    sim.edit(|w|{
        let mut keys:Vec<_>=(0..8).map(|i|w.spawn((Weight(i),Target(0)))).collect();
        let mut since=engine::marks(w,&w.capability::<Door>().0).revision();
        for r in 0..10u32 {
            let i=(r%8) as usize;
            let j=(i+2)%8;
            let k=(i+5)%8;
            let accept=r%3!=1;
            w.insert(keys[i],Weight(r));
            w.remove::<Weight>(keys[j]);
            w.insert(keys[i],Target(r+100));
            w.insert(keys[k],Target(r+200));
            if r==2 || r==5 {assert!(w.despawn(keys[j]));}
            if r==3 || r==6 {
                keys[(j+7)%8]=w.spawn((Weight(92),Target(2)));
            }
            let m=engine::marks(w,&w.capability::<Door>().0);
            let edit:Vec<_>=m.marked::<Weight>(since).collect();
            let live:Vec<_>=m.changed::<Weight>(since).collect();
            let targeted:Vec<_>=m.marked::<Target>(since).collect();
            eprintln!("{}",accept as u32);
            for slot in 0..8u32 {
                let current=m.entity(slot);
                let present=current.is_some_and(|e|w.get::<Weight>(e).is_some());
                let marked=edit.contains(&slot);
                let target=targeted.contains(&slot);
                let generation=current.map_or(0, |e|e.generation);
                for q in [generation,current.is_some() as u32,present as u32,marked as u32,target as u32] {eprintln!("{q}");}
                let class=if live.iter().any(|e| e.index==slot){1}else if marked{2}else if target{3}else{0};
                for word in [class,if class==0{0}else{generation},(class!=0 && current.is_some())as u32] {println!("{word}");}
            }
            if accept {since=m.revision();}
        }
    });
}
