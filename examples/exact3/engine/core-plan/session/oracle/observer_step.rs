use std::cell::Cell;
use std::collections::BTreeMap;
type Value=u64;
type FailureTarget=();
#[derive(Clone,Default)]
struct Context<T>(T);
struct State;
struct Image<const DATA:bool> { context:Context<Value>, mask:u64, inner:Cell<u64> }
impl<const DATA:bool> Image<DATA> {
    fn new(_: &State,_:&BTreeMap<usize,Value>)->Self {
        Self{context:Context::default(),mask:0,inner:Cell::new(0)}
    }
    fn derive(&self,_:u32,_:usize)->Result<Value,Trap>{
        self.inner.set(1);
        if self.mask&32!=0 {Err(Trap::Other)}else{Ok(7)}
    }
    fn component_prop(&self,_:&Plan,_:u32,_:usize,_:usize)->Result<Option<Value>,Trap>{
        self.derive(0,0).map(Some)
    }
}
enum Trap { CallDepth{pc:usize},Malformed{pc:usize},IterationLimit{pc:usize},Other }
mod exact_plan {
    pub type Code=u32;
    pub struct ComponentUsesId(pub u32);
}
struct Row { body:u32,unsettled:bool }
struct Range { start:u32,len:u32 }
impl Range { fn iter(&self)->std::ops::Range<u32> {self.start..self.start+self.len} }
struct Use { args:Range,def:u32 }
struct Def { props:Range }
struct Arg { expr:u32 }
struct Plan { mask:u64,derives:Vec<Row>,lowered:Cell<u64>,called:Cell<u64> }
impl Plan {
    fn component_use(&self,id:exact_plan::ComponentUsesId)->Use{
        Use{args:Range{start:id.0+1,len:1},def:id.0}
    }
    fn component_def(&self,id:u32)->Def {
        Def{props:Range{start:0,len:((self.mask>>(id+8))&1) as u32}}
    }
    fn arg(&self,id:u32)->Arg {Arg{expr:id}}
    fn code(&self,id:u32)->u64 {self.lowered.set(id.into());self.mask}
}
struct FailureObserver<'a,const DATA:bool>{
    plan:&'a Plan,inner:&'a mut Image<DATA>,use_chain:&'a [u32],
    target:FailureTarget,hit:bool,depth:u8,remaining:u32,
}
mod exact_core_eval {
    use super::*;
    pub(super) fn lower(mask:u64)->Result<u64,()>{
        if mask&4!=0 {Err(())}else{Ok(mask)}
    }
    pub(super) fn run<const D:bool>(mask:&u64,plan:&Plan,obs:&mut FailureObserver<D>)->Result<Value,Trap>{
        plan.called.set((obs.depth as u64)<<48 | (obs.use_chain.len() as u64)<<40 |
            (obs.remaining as u64)<<8 | obs.inner.context.0);
        obs.hit=mask&128!=0;
        obs.remaining=obs.remaining.saturating_sub(1);
        match (mask>>3)&3 {
            0=>Ok(6),
            1=>Err(Trap::Other),
            2=>Err(Trap::CallDepth{pc:1}),
            _=>Err(Trap::IterationLimit{pc:1}),
        }
    }
}
include!("original_observer_step.rs");
fn result(v:Result<Value,Trap>)->u64{
    match v {Ok(v)=>v,Err(Trap::CallDepth{..})=>1,Err(Trap::Malformed{..})=>2,
        Err(Trap::IterationLimit{..})=>3,Err(Trap::Other)=>4}
}
pub fn cases(){
    for mask in 0..2048 {
        let mut derives=Vec::new();
        if mask&256!=0 {derives.push(Row{body:3,unsettled:mask&64!=0});}
        let plan=Plan{mask,derives,lowered:Cell::new(0),called:Cell::new(0)};
        for mode in 0..3 {
            plan.lowered.set(0);
            plan.called.set(0);
            let mut out=[0;7];
            let mut image=Image::<true>::new(&State,&BTreeMap::new());
            image.mask=mask;
            if mode==0 {
                let ctx=Context(9);
                let found=eval_reads_failure::<true>(&plan,&State,&BTreeMap::new(),
                    (mask&1024!=0).then_some(&ctx),&[0,1],4,());
                out[0]=match found {
                    Ok(hit)=>hit.into(),
                    Err(e)=>{assert_eq!(e,"a failure view exceeds the verifier's derive-read bound");2},
                };
            } else {
                let mut obs=FailureObserver{plan:&plan,inner:&mut image,use_chain:&[0,1],target:(),
                    hit:false,depth:if mask&1!=0 {64}else{7},remaining:if mask&2!=0 {0}else{99}};
                out[0]=if mode==1 {result(obs.component_prop(&plan,0,1,0).map(Option::unwrap))}
                    else {result(obs.derive(0,1))};
                out[1]=obs.remaining.into();
                out[2]=obs.depth.into();
                out[3]=obs.use_chain.len() as u64;
            }
            out[4]=plan.lowered.get();
            out[5]=plan.called.get();
            out[6]=image.inner.get();
            super::record(&format!("observer_step_{}_{}",mode,mask/256),223,"",&[],&[mode,mask],0,&out);
        }
    }
}
