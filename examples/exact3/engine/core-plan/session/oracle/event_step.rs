use exact_core::SlotId;
use exact_core_eval::Trap;
use exact_core_plan::{ActionError,MAX_CLOCK};
use exact_core_regions::mounted::EventError;
use exact_plan::{EventKind,SlotsId,Value};

struct Params {len:u32}
struct Plan {params:Params}
impl Plan {
    fn action(&self,_:())->&Self{self}
}
struct State {now_ms:f64}
struct Session {
    state:Option<State>,plan:Plan,now_ms:f64,stop:u64,bound:u64,
    calls:u64,selected:u64,words:u64,
}
include!("original_event_step.rs");

fn argument()->ActionError {
    ActionError::Event(EventError::Argument(Trap::Malformed{pc:7}))
}
impl Session {
    fn invocation(&mut self, target:SlotId, _:EventKind, payload:Option<Value>)
        ->Result<((),Vec<Value>,()),ActionError> {
        self.calls=1;
        self.selected=payload.is_some().into();
        if self.stop==1{return Err(argument());}
        if self.stop==2{return Err(ActionError::Event(EventError::UnknownTarget(target)));}
        Ok(((),vec![Value::Number(1.);self.bound as usize],()))
    }
    fn invoke(&mut self,_:(),args:&[Value],_:(),_:impl FnOnce((),())->Result<(),()>)
        ->Result<Vec<SlotsId>,ActionError> {
        self.calls=12;
        self.words=args.iter().fold(0,|acc,v|acc*10+v.as_number().unwrap() as u64);
        if self.stop==3 {return Err(argument());}
        if self.stop==4 {return Err(ActionError::SlotType{slot:"x".into()});}
        Ok(vec![SlotsId(0)])
    }
}
pub fn cases(){
    use EventKind::*;
    let target=SlotId::initial(1);
    let extra=[Value::Number(2.),Value::Number(3.),Value::Number(4.)];
    for (mode,kind,n) in [(0,Press,3),(0,Pointerup,3),(0,Pointerdown,1),(0,Pointermove,2),
                          (1,Input,2),(1,Change,2),(2,Reorderdrop,3),(3,Press,1),(4,Press,1)] {
        for bound in 0..=3 {
            for len in 0..=6 {
                for stop in 0..5 {
                    let mut s=Session{state:Some(State{now_ms:1.}),now_ms:1.,plan:Plan{params:Params{len}},
                                      stop,bound,calls:0,selected:0,words:0};
                    let value=||extra[0].clone();
                    let now=Some(7.);
                    let result=match mode {
                        0=>s.dispatch_at_args(target,kind,&extra[..n],now).map(drop),
                        1=>s.dispatch_control_event(target,kind,value(),extra[1].clone(),now).map(drop),
                        2=>s.dispatch_reorder_drop(target,value(),extra[1].clone(),extra[2].clone(),now).map(drop),
                        3=>s.dispatch_at(target,kind,Some(value()),now).map(drop),
                        _=>s.dispatch(target,kind,Some(value())),
                    };
                    let status=match result {
                        Ok(())=>0,
                        Err(ActionError::Event(EventError::Argument(Trap::Malformed{pc:7})))=>1,
                        Err(ActionError::Trap(Trap::Malformed{pc:7}))=>2,
                        Err(ActionError::Event(EventError::UnknownTarget(_)))=>3,
                        Err(ActionError::SlotType{..})=>4,
                        Err(other)=>panic!("unexpected delivery {other:?}"),
                    };
                    assert_eq!(s.now_ms,s.state.unwrap().now_ms);
                    assert_eq!(s.now_ms,if status==0 && mode!=4 {7.}else{1.});
                    let label=format!("event_step_{mode}_{}",kind as u8);
                    super::record(&label,216,"",&[],&[mode,kind as u64,bound,len.into(),n as u64,stop],
                                  0,&[s.calls,s.selected,s.words,status]);
                }
            }
        }
    }
}
