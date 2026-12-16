// Every probe uses a nonempty, true or failing Rust result. The same calls
// exercise the adapter again with its entry replaced by an early return.
// Compare bytes and require the expected export to have returned through the
// generated FFI binding. A call in a sibling helper cannot satisfy this probe.
macro_rules! compare {
    ($entry:ident, $actual:expr, $oracle:expr) => {{
        crate::timer_k::watch(stringify!($entry));
        let got=$actual;
        let seen=crate::timer_k::observed();
        (got==$oracle,seen)
    }};
}
pub fn matches_reference() -> Vec<(bool,bool)> {
    use crate::{admission::clock as original,wall_time as original_wall,turn_work as original_turn,plan::Plan};
    let raw=contract::compile(include_str!("../tests/clock-frame.contract")).unwrap();
    let p=Plan::new(&raw);
    let wall=contract::compile(include_str!("../tests/fixtures/wall-clock.contract")).unwrap();
    let a=Plan::new(&wall);
    let b=Plan::new(&wall);
    let r=a.resources.iter().find(|r|a.str(r.source)=="exactTime").unwrap();
    let mut bad=r.clone();
    bad.keep=true;
    let source="/*clock.prepare*//*clock.release*//*clock.retire*/";
    let t="function turn(body){";
    let x="$num=s=>{";
    let v="rows.flatMap(v=>{";
    vec![
        compare!(web_clock_enabled,clock::enabled(&p),original::enabled(&p)),
        compare!(web_clock_requirement,clock::requirement(&p,true),original::requirement(&p,true)),
        compare!(web_clock_action,clock::action_clock(&b),original::action_clock(&a)),
        compare!(web_clock_cold_origin,clock::cold_origin(&p,&[]),original::cold_origin(&p,&[])),
        compare!(web_clock_handoff_wide,clock::handoff(&[2]),original::handoff(&[2])),
        compare!(web_clock_retire,clock::retire(true),original::retire(true)),
        compare!(web_clock_emit,clock::wire(&p,source.into(),false,true),original::wire(&p,source.into(),false,true)),
        compare!(web_wall_time_admit,wall_time::admit(&b,&bad),original_wall::admit(&a,&bad)),
        compare!(web_wall_time_reads,wall_time::reads(&b),original_wall::reads(&a)),
        compare!(web_wall_time_emit_wide,wall_time::row(&b,r,3),original_wall::row(&a,r,3)),
        compare!(web_wall_time_sample,wall_time::sample(&b),original_wall::sample(&a)),
        compare!(web_wall_time_events,wall_time::events(&b),original_wall::events(&a)),
        compare!(web_turn_work_emit,turn_work::instrument(t),original_turn::instrument(t)),
        compare!(web_turn_work_emit,turn_work::number(x),original_turn::number(x)),
        compare!(web_turn_work_emit,turn_work::rows(v),original_turn::rows(v)),
    ]
}
