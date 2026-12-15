// Every probe uses a nonempty, true or failing Rust result. The same calls
// exercise the adapter again with its entry replaced by an early return.
pub fn matches_reference() -> Vec<bool> {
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
        clock::enabled(&p)==original::enabled(&p),
        clock::requirement(&p,true)==original::requirement(&p,true),
        clock::action_clock(&b)==original::action_clock(&a),
        clock::cold_origin(&p,&[])==original::cold_origin(&p,&[]),
        clock::handoff(&[2])==original::handoff(&[2]),
        clock::retire(true)==original::retire(true),
        clock::wire(&p,source.into(),false,true)==original::wire(&p,source.into(),false,true),
        wall_time::admit(&b,&bad)==original_wall::admit(&a,&bad),
        wall_time::reads(&b)==original_wall::reads(&a),
        wall_time::row(&b,r,3)==original_wall::row(&a,r,3),
        wall_time::sample(&b)==original_wall::sample(&a),
        wall_time::events(&b)==original_wall::events(&a),
        turn_work::instrument(t)==original_turn::instrument(t),
        turn_work::number(x)==original_turn::number(x),
        turn_work::rows(v)==original_turn::rows(v),
    ]
}
