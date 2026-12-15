use exact_plan::{asm::Asm, builder::PlanBuilder, Code, DerivesId, RegionKind, TypeKind, Value};
use serde_json::json;

fn push(bytes: &mut Vec<u8>, table: &mut Vec<u32>, data: &[u8]) {
    table.extend([bytes.len() as u32, data.len() as u32]);
    bytes.extend(data);
}

fn load(b: &mut PlanBuilder, id: DerivesId) -> Code {
    let mut asm = Asm::new();
    asm.load_derive(id);
    b.code(asm)
}

fn guard_cases() {
    let mut b = PlanBuilder::new(0, 0);
    let flag = b.primitive(TypeKind::Bool);
    for name in ["#app-data-guard-false", "#app-data-guard-true", "#app-data-guard-truE", "#app-data-guard-true!", ""] {
        for v in [Value::Bool(true), Value::Bool(false), Value::Number(1.)] {
            let code = b.constant(&v);
            let d = b.derive(name, flag, code);
            let subject = load(&mut b, d);
            let mut other = Asm::new();
            other.load_derive(d).bool(true);
            let extra = b.code(other);
            for s in [subject, code, extra] {
                let p = b.plan();
                println!("{}", json!({"op":"branch", "name":name,"body":p.code(code),
                    "id":d.0,"subject":p.code(s),"want":crate::baked_arms::branch(p,s)}));
            }
        }
    }
}

fn markers(case: u32) {
    let mut b = PlanBuilder::new(0, 0);
    let flag = b.primitive(TypeKind::Bool);
    let ty = b.record("Reply", &[("ok",flag), ("busy",flag)]);
    let row = Value::record(vec![Value::Bool(case & 1 == 0), Value::Bool(case & 1 == 1),
        Value::Unit, Value::record(vec![Value::str("inside")])]);
    let res = b.resource("query", "fetch", &[], ty, Some(&row));
    let scalar = b.resource("flag", "fetch", &[], flag, Some(&Value::Bool(true)));
    let missing = b.resource("missing", "fetch", &[], ty, None);
    let mut choices = Vec::new();
    for (resource, field) in [(res,0), (res,1), (res,2), (res,3), (res,4), (scalar,0), (missing,0)] {
        let mut a = Asm::new();
        a.load_resource(resource).field(field);
        choices.push(b.code(a));
    }
    let mut code = choices[1];
    for i in 0..5 {
        let d = b.derive(&format!("alias{i}"), flag, code);
        code = load(&mut b, d);
        choices.push(code);
    }
    let next_id = DerivesId(b.plan().derives.len() as u32);
    let cycle = load(&mut b, next_id);
    b.derive("cycle", flag, cycle);
    choices.push(cycle);
    let mut extra = Asm::new();
    extra.load_resource(res).field(0).bool(true);
    choices.push(b.code(extra));
    choices.push(choices[0]);
    let empty = b.code(Asm::new());
    choices.push(empty);
    for (i, &subject) in choices.iter().enumerate() {
        let kind = if i==0 && case & 2 != 0 {RegionKind::Each} else {RegionKind::When};
        b.region(kind, None, None, i as u32, subject, empty, 2);
    }
    let mut bytes = vec![];
    let (mut derives, mut resources, mut regions) = (Vec::new(),Vec::new(),Vec::new());
    let p = b.plan();
    for d in &p.derives {
        push(&mut bytes,&mut derives,p.str(d.name).as_bytes());
        push(&mut bytes,&mut derives,p.code(d.body));
    }
    for r in &p.resources {
        push(&mut bytes,&mut resources,p.bytes(r.initial));
    }
    for r in &p.regions {
        regions.push((r.kind==RegionKind::When) as u32);
        push(&mut bytes,&mut regions,p.code(r.subject));
    }
    let base = p.derives.len();
    let selected = [case & 4 == 0, true, true];
    let marks = crate::baked_arms::mark(&mut b,&selected);
    let p = b.plan();
    let mut wanted = Vec::new();
    for (id, code) in marks {
        let index = crate::baked_arms::branch(p, code).unwrap();
        let ordinal = u32::from_le_bytes(p.code(code)[1..5].try_into().unwrap());
        wanted.extend([id as u32, (1-index) as u32, ordinal]);
    }
    let edits = p.derives.iter().skip(base).map(|d| (p.str(d.name), p.code(d.body))).collect::<Vec<_>>();
    println!("{}",json!({"op":"mark", "data":bytes,"derives":derives,"resources":resources,
        "regions":regions,"selected":selected,"want":wanted,"edits":edits}));
}

pub fn run() {
    guard_cases();
    for i in 0..8 { markers(i); }
}
