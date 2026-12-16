use std::{cell::Cell,collections::BTreeMap};
struct Id(u32);
struct Row { body:u32, unsettled:bool }
struct Guard { predicate:u32, route:Id, redirect_to:Id, hold_slot:Option<u32> }
struct Plan { derives:Vec<Row>, route_guards:Vec<Guard>, actions:Vec<Row> }
impl Plan {
    fn code(&self,id:u32)->u32 {id}
    fn route_guard_resources(&self,g:&Guard)->Vec<u32>{vec![g.predicate]}
}
mod guards {
    pub struct RouteGuardSpec { pub route:usize, pub steps:u32, pub redirect_to:usize,
        pub resources:Vec<usize>,pub hold_slot:Option<u32> }
}
#[derive(Default)]
struct State { executable:BTreeMap<u32,u32>, route_guards:Vec<guards::RouteGuardSpec>,
    actions:Vec<u32>, timer:u32 }
mod timers {
    pub(super) fn init<const DATA:bool>(_:&super::Plan,lower:impl Fn(u32)->Result<u32,String>,
        state:&mut super::State,_:&())->Result<(),String>{
        state.timer=lower(12)?;
        Ok(())
    }
}
fn original<const SELECT:u32>(p:&Plan,mut state:&mut State,second:bool,stop:u32,log:&Cell<u64>)->Result<(),String>{
    const DATA:bool=true;
    let questions=();
    let lower=|id:u32|{
        log.set(log.get()*16+id as u64);
        if id==stop {Err("lower".to_owned())}else{Ok(id)}
    };
    if second {include!("original_program_1.rs");}
    else {include!("original_program_0.rs");}
    Ok(())
}
pub(super) fn cases(){
    for mask in 0u32..32 {
        for n in 0u32..4 {
            let p=Plan{
                derives:(0..5).map(|i|Row{body:i+1,unsettled:mask&(1<<i)!=0}).collect(),
                route_guards:(0..n).map(|i|Guard{predicate:i+6,route:Id(i),redirect_to:Id(i+1),hold_slot:Some(i)}).collect(),
                actions:(0..n).map(|i|Row{body:i+9,unsettled:false}).collect(),
            };
            for second in [false,true] {
                for stop in 0..=12 {
                    if second && (mask>1 || (1..=8).contains(&stop)) {continue;}
                    if !second && stop>8 {continue;}
                    let mut state=State::default();
                    let log=Cell::new(0);
                    let on=mask&1!=0;
                    let result=if on {original::<{exact_core_plan::TIMERS}>(&p,&mut state,second,stop,&log)}
                        else {original::<0>(&p,&mut state,second,stop,&log)};
                    let slots=state.executable.keys().fold(0u64,|a,&i|a|(1<<i));
                    for (i,g) in state.route_guards.iter().enumerate(){
                        assert_eq!((g.route,g.redirect_to,g.steps,g.hold_slot),(i,i+1,i as u32+6,Some(i as u32)));
                        assert_eq!(g.resources,[i+6]);
                    }
                    super::record(&format!("program_step_{}_{}",u8::from(second),mask/4),235,"",&[],
                        &[second.into(),if on{exact_core_plan::TIMERS.into()}else{0},mask.into(),n.into(),stop.into()],0,
                        &[result.is_err().into(),log.get(),slots,state.route_guards.len() as u64,
                          state.actions.len() as u64,state.timer.into()]);
                }
            }
        }
    }
}
