// Execute the pinned arm and iteration bodies with a recording child sink.
use exact_plan::{ArmsId,RegionsId,Value,RegionKind};
use std::collections::HashMap;
use crate::bake::BakeFrame;
struct Arms(u32,u32);
impl Arms {fn iter(&self)->impl Iterator<Item=ArmsId>{(self.0..self.0+self.1).map(ArmsId)}}
struct Region {kind:RegionKind,arms:Arms}
struct Trace(Vec<(u32,u32)>);
impl Trace {
    fn init_arm_slots(&mut self,arm:ArmsId,frames:&mut Vec<BakeFrame>){
        let tag=match frames.last().unwrap(){
            BakeFrame::When{..}=>0,
            BakeFrame::Bound{..}=>1,
            BakeFrame::Row{index,..}=>{assert_eq!(*index,self.0.len());2},
            _=>unreachable!()
        };
        self.0.push((arm.0,tag));
    }
    fn collect_children(&self,_:Option<()>,_:Option<ArmsId>,_:&mut Vec<BakeFrame>,_:u32)->Vec<u32>{vec![]}
    fn region(&mut self,r:&Region,subject:Value){
        let region_id=RegionsId(0);
        let frames=&mut vec![];
        let tuple=0;
        let out=&mut Vec::<u32>::new();
        REGION_BODY
    fn list(&mut self,r:&Region,subject:Value)->Vec<u32>{
        let region_id=RegionsId(0);
        let frames=&mut vec![];
        let tuple=0;
        let Value::List(items)=subject else{return vec![]};
        LIST_BODY
}
pub fn case(kind:RegionKind,first:u32,n:u32,v:Value,list:bool)->(Vec<u8>,Vec<u8>){
    let s=crate::frame_loan::pack(kind,first,n,&v,list);
    let r=Region{kind,arms:Arms(first,n)};
    let mut trace=Trace(vec![]);
    if list {trace.list(&r,v);} else {trace.region(&r,v);}
    let mut d=Vec::new();
    if let Some(&(arm,tag))=trace.0.first(){
        assert!(trace.0.iter().all(|pair|*pair==(arm,tag)));
        for word in [arm,tag,trace.0.len() as u32]{d.extend(word.to_le_bytes());}
    }
    (s,d)
}
pub fn cases(){
    for kind in [RegionKind::When,RegionKind::Match,RegionKind::Each]{
        for n in 0..=2{
            for v in [Value::Bool(true),Value::Bool(false),Value::Unit,Value::NONE,Value::some(Value::Unit),Value::list(vec![]),Value::list(vec![Value::Unit;31]),Value::list(vec![Value::Unit;32]),Value::list(vec![Value::Unit;33])]{
                for list in [true,false]{
                    let (s,d)=case(kind,9,n,v.clone(),list);
                    crate::vector("frames",&s,&d);
                }
            }
        }
    }
}
