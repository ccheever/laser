use crate::{expr::Scope, plan::Plan};

pub fn ops(iter: impl Iterator<Item=exact_plan::bytecode::Instruction>) -> Vec<u32> {
    iter.flat_map(|op| [op.op as u32, op.args[0] as u32]).collect()
}

pub fn all(plan: &Plan) -> Vec<u32> {
    ops(exact_plan::bytecode::instructions(&plan.code).flatten())
}

pub fn reached(plan: &Plan) -> Vec<u32> {
    let ids = plan.view_handlers().map(|h| h.action)
        .chain(plan.mutations.iter().filter_map(|m| m.then));
    ops(crate::active::walk(plan, ids.map(|id| plan.action(id).body).collect()).into_iter())
}

pub fn timer(plan: &Plan, t: &exact_plan::TimersRow) -> Vec<u32> {
    ops(crate::active::walk(plan, vec![plan.action(t.action).body]).into_iter())
}

pub fn policies(plan: &Plan) -> Vec<u32> {
    plan.timers.iter().flat_map(|t| [t.change as u32,t.wait.into(),t.tolerance_ms]).collect()
}

pub fn len(text: &str) -> u32 { text.len().try_into().unwrap() }

pub fn wire(plan: &Plan, mut text: String, delivery: bool, handoff: bool,
            action: bool, epoch: bool, reads: impl Fn(&[u32])->bool) -> Result<(Vec<u32>,String),String> {
    let mut data=vec![delivery as u32,handoff as u32,action as u32,epoch as u32,
        plan.facts.development as u32,0,len(&text)];
    for t in &plan.timers {
        let mut scope=Scope::default();
        scope.timer_clock=reads(&timer(plan,t));
        data[5]=crate::window_mode::enabled(plan) as u32;
        data.extend([t.interval_ms,t.once as u32,t.frame as u32,scope.timer_clock as u32,t.keyed as u32]);
        text.push_str(&crate::expr::lower(plan,plan.action(t.action).body,&scope)?);
        data.push(len(&text));
        text.push_str(&crate::resource::expr(plan,t.gate)?);
        data.push(len(&text));
        if t.keyed { text.push_str(&crate::resource::expr(plan,t.key)?); }
        data.push(len(&text));
    }
    Ok((data,text))
}
