use exact_core::{SlotId,scene_names::RegionPosition};
use std::cell::Cell;
struct Region {position:RegionPosition}
struct State {region:Option<Region>}
struct Mounted {names:Names}
struct Names {polls:Cell<u32>}
struct Core {parent:Cell<Option<SlotId>>}
struct Session {state:Option<State>,mounted:Mounted,core:Core}
include!("original_region_position.rs");
impl Names {
    fn iter(&self)->impl Iterator<Item=(SlotId,&'static str,())> {
        self.polls.set(self.polls.get()+1);
        [(SlotId::initial(4),"title",()),(SlotId::initial(8),"row",())].into_iter()
    }
}
fn named(core:&Core,parent:SlotId)->impl Iterator<Item=(SlotId,&'static str,())> {
    assert_eq!(core.parent.replace(Some(parent)),None);
    [(SlotId::initial(5),"row",())].into_iter()
}
fn pack(id:SlotId)->u64{u64::from(id.slot)|(u64::from(id.generation)<<32)}
pub fn cases(){
    for mode in 0..3 {
        for (i,key) in [0,1,1<<32,u64::MAX,0x76543210fedcba98].into_iter().enumerate() {
            for (j,cut) in [0,1,usize::MAX,u32::MAX as usize,1usize<<32].into_iter().enumerate() {
                let name=format!("region_position_{mode}_{i}_{j}");
                let record=|op,input:&[u64],output:&[u64]|super::record(&name,op,"",&[],input,0,output);
                let parent=SlotId{slot:key as u32,generation:(key>>32) as u32};
                let position=RegionPosition{parent,cut};
                let s=Session{state:(mode!=0).then_some(State{region:(mode==2).then_some(Region{position})}),
                    mounted:Mounted{names:Names{polls:Cell::new(0)}},core:Core{parent:Cell::new(None)}};
                record(0,&[0,1,(mode!=0).into(),u32::MAX.into()],&[0,(mode!=0).into()]);
                record(217,&[0],&[0,0,0]);
                if mode==2 {record(138,&[1,0,1,key,cut as u64],&[]);}
                for step in 0..3 {
                    if step!=0 && mode==2 {record(140,&[u64::from(step==1),0],&[]);}
                    let expected=s.position().map_or([0,0,0],|p|[1,pack(p.parent),p.cut as u64]);
                    record(217,&[0],&expected);
                    let mut calls=Vec::new();
                    s.for_each_test_identifier(|slot,_|calls.push(slot.slot));
                    assert_eq!(s.mounted.names.polls.replace(0),1);
                    assert_eq!(&calls[..2],&[4,8]);
                    record(217,&[1],&[1]);
                    if let Some(id)=s.core.parent.take(){
                        assert_eq!(calls,[4,8,5]);
                        record(217,&[2],&[2,pack(id)]);
                        record(217,&[3],&[0]);
                    }else{
                        assert_eq!(calls,[4,8]);
                        record(217,&[2],&[0]);
                    }
                }
            }
        }
    }
}
