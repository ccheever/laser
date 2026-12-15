use crate::display_bridge::Query;
use exact_plan::{ArmsId,BindingsRow,NodesRow,Opcode,Plan};
use std::collections::BTreeMap;

pub struct DisplayScope<'p>{
    pub(super) plan:&'p Plan,
    pub(super) order:&'p [usize],
    pub(super) inputs:Option<Inputs>,
}
pub(super) struct Inputs(Query,Vec<u32>);

fn check(q:&Query,op:u32,work:&mut Vec<u32>)->bool {
    loop {
        match q.run(op,work,&mut []) {
            0=>return false,
            1=>return true,
            0xfffffffe=>work.resize(work.len().max(8)*2,0),
            _=>panic!("invalid display projection"),
        }
    }
}

pub fn display_in_scope<const COMPONENTS:bool>(scope:&mut DisplayScope<'_>,node:&NodesRow,binding:&BindingsRow)->bool{
    let op=if scope.inputs.is_some(){11}else{10};
    let Inputs(q,w)=scope.inputs.get_or_insert_with(||Inputs(Query::inputs(scope.plan,scope.order,COMPONENTS),vec![]));
    let base=q.a.len();
    let pc=q.expression(scope.plan,binding.expr);
    q.guard(node.arm,pc,0);
    let answer=check(q,op,w);
    q.a.truncate(base);
    answer
}

pub(super) fn guard_in_scope(p:&Plan,arm:Option<ArmsId>,owner:ArmsId,components:bool)->bool{
    let mut q=Query::frames(p,components,components);
    q.guard(arm,owner.0,0);
    check(&q,12,&mut vec![])
}

pub(super) fn guard_payload<const COMPONENTS:bool>(p:&Plan,fills:Option<&BTreeMap<ArmsId,Vec<Option<ArmsId>>>>,arm:Option<ArmsId>,depth:usize,op:Opcode)->bool{
    // Lists pass None. Calls with fills stay inside K.
    assert!(fills.is_none());
    let mut q=Query::frames(p,COMPONENTS,false);
    q.guard(arm,depth as u32,op as u32);
    check(&q,13,&mut vec![])
}
