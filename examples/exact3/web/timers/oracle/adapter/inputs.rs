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

use exact_plan::ResourcesRow;
pub fn declarations(p:&Plan, data:&mut Vec<u32>, text:&mut String) {
    for (r,row) in p.resources.iter().enumerate() {
        for (i,id) in p.type_(row.ty).fields.iter().enumerate() {
            data.extend([r as u32,i as u32,len(text)]);
            text.push_str(p.str(row.source));
            data.push(len(text));
            text.push_str(p.str(p.field(id).name));
            data.push(len(text));
        }
    }
}

pub fn admit(p:&Plan,r:&ResourcesRow)->(Vec<u32>,String) {
    let ty=p.type_(r.ty);
    let mut data=vec![r.args.len,ty.kind as u32,r.each.len,r.keep as u32,r.placeholder.is_some() as u32,
        r.placeholder_value.len as u32,ty.fields.len];
    let mut text=String::new();
    for id in ty.fields.iter() {
        let field=p.field(id);
        text.push_str(p.str(field.name));
        data.extend([p.type_(field.ty).kind as u32,len(&text)]);
    }
    (data,text)
}

fn names(p:&Plan,data:&mut Vec<u32>,text:&mut String) {
    for name in crate::wall_time::reads(p) {
        text.push_str(name);
        data.push(len(text));
    }
}

pub fn row(p:&Plan,r:&ResourcesRow,offset:usize)->Result<(Vec<u32>,String),String> {
    let (mut data,mut text)=admit(p,r);
    let bake=p.facts.viewport_bake.get(&r.name.0);
    if let Some((v,_))=bake {text.push_str(&crate::resource::sources::value(v)?);}
    data.extend([offset.try_into().unwrap(),bake.is_some() as u32,bake.map_or(0,|v|v.1 as u32),len(&text),r.gate.len]);
    for id in r.gate.iter() {
        text.push_str(&crate::resource::expr(p,p.arg(id).expr)?);
        data.push(len(&text));
    }
    names(p,&mut data,&mut text);
    Ok((data,text))
}

pub fn sample(p:&Plan,events:bool)->(Vec<u32>,String) {
    let mut data=vec![];
    let mut text=String::new();
    if !events {data.extend([crate::wall_time::reads(p).len() as u32,p.locales.len() as u32]);}
    names(p,&mut data,&mut text);
    if !events {
        for row in &p.locales {
            text.push_str(&crate::resource::quote(p.str(row.name)));
            data.push(len(&text));
        }
        declarations(p,&mut data,&mut text);
    }
    (data,text)
}
