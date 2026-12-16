use crate::{timer_k as k, timer_inputs as inputs, timer_common::output, plan::Plan};
use std::sync::OnceLock;

pub(crate) fn enabled(plan:&Plan)->bool {
    k::web_clock_enabled(plan.timers.iter().count().try_into().unwrap()).unwrap()
}
pub(crate) fn requirement(plan:&Plan,snapshot:bool)->Option<&'static str>{
    static LABELS:[OnceLock<String>;5]=[const {OnceLock::new()};5];
    let code=k::web_clock_requirement(snapshot.into(),&inputs::policies(plan)).unwrap();
    (code!=0).then(||LABELS[code as usize].get_or_init(||output(|d,_|k::web_clock_reason(code,d)).unwrap()).as_str())
}
pub(crate) fn action_clock(plan:&Plan)->bool {
    *plan.facts.action_clock.get_or_init(||{
        let ops=inputs::all(plan);
        let reached=if k::web_clock_reads(&ops).unwrap(){inputs::reached(plan)}else{vec![]};
        k::web_clock_action(&ops,&reached).unwrap()
    })
}
fn indices(ids:&[usize])->Vec<u32>{ids.iter().map(|&x|x.try_into().unwrap()).collect()}
pub(crate) fn cold_origin(plan:&Plan,timers:&[usize])->String {
    let reads=plan.timers.iter().map(|t|k::web_clock_reads(&inputs::timer(plan,t)).unwrap() as u32).collect::<Vec<_>>();
    output(|d,_|k::web_clock_cold_origin(&reads,&indices(timers),d)).unwrap()
}
pub(crate) fn handoff(ids:&[usize])->String {
    let words=ids.iter().flat_map(|&i|[i as u32,(i>>32) as u32]).collect::<Vec<_>>();
    output(|d,_|k::web_clock_handoff_wide(&words,d)).unwrap()
}
pub(crate) fn retire(frames:bool)->&'static str {
    static LABELS:[OnceLock<String>;2]=[const {OnceLock::new()};2];
    LABELS[frames as usize].get_or_init(||output(|d,_|k::web_clock_retire(frames.into(),d)).unwrap())
}
#[cfg(test)]
fn interval(src:&str)->Result<String,String>{
    output(|d,s|k::web_clock_interval(src.as_bytes(),d,s))
}
pub(crate) fn wire(plan:&Plan,runtime:String,delivery:bool,handoff:bool)->Result<String,String>{
    let action=action_clock(plan);
    let count=plan.timers.iter().count().try_into().unwrap();
    output(|d,s|k::web_clock_preflight(runtime.as_bytes(),action.into(),delivery.into(),count,d,s))?;
    let epoch=!action && crate::wall_time::reads(plan).contains("epochAtZero");
    let (data,text)=inputs::wire(plan,runtime,delivery,handoff,action,epoch,|ops|k::web_clock_reads(ops).unwrap())?;
    output(|d,s|k::web_clock_emit(&data,text.as_bytes(),d,s))
}
