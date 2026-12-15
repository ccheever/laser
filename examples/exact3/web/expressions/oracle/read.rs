use super::*;
use super::web_harvest::emit;
use exact_plan::asm::Asm;
use exact_plan::builder::PlanBuilder;

fn raw(data:&[u8])->String { data.iter().map(|x|format!("{x:02x}")).collect() }

pub(super) fn harvest(dst:&mut std::fs::File) {
    let mut builder=PlanBuilder::new(0,1);
    let mut programs=vec![];
    for &op in Opcode::ALL.iter() {
        if let Some(n)=primitive_arity(op) {
            let mut code=Asm::new();
            code.number(5.0);
            if n==2 { code.number(-1.0); }
            code.simple(op);
            programs.push(builder.code(code));
        }
    }
    for &f in Stdlib::ALL.iter() {
        if matches!(function(f),Disposition::Lowered(_)) && !f.localized() {
            let mut code=Asm::new();
            for i in 0..f.arity() { code.load_param(i as u16); }
            code.call(f);
            programs.push(builder.code(code));
        }
    }
    let mut neg=Asm::new();
    neg.number(-0.).simple(Opcode::Neg);
    programs.push(builder.code(neg));
    for n in [-0.0,0.0,-1.5,1e-6,1e21] {
        let mut code=Asm::new();
        code.number(n).call(Stdlib::ToString);
        programs.push(builder.code(code));
    }
    let plan=builder.finish().unwrap();
    let plan=crate::plan::Plan::new(&plan);
    for code in programs {
        emit(dst,"read",0,&[&raw(plan.code(code))],expr(&plan,code));
    }
    let compiled=contract::compile(&crate::expr_tests::source()).unwrap();
    let plan=crate::plan::Plan::new(&compiled);
    let scope=Scope::default().with(Some("v".into()),Some("x".into()),false);
    for b in plan.bindings.iter() {
        let code=b.expr;
        let mut args=vec![raw(plan.code(code))];
        for i in instructions(plan.code(code)).flatten() {
            let id=i.args[0] as u32;
            let text=match i.op {
                Opcode::Str=>plan.str(exact_plan::StrId(id)).to_string(),
                Opcode::LoadSlot=>slots(&plan).binary_search(&id).unwrap().to_string(),
                Opcode::Record=>plan.type_(TypesId(id)).fields.len.to_string(),
                Opcode::LoadDerive=>{
                    let d=&plan.derives[id as usize];
                    let guard=crate::active::numeric(&plan,d.ty) && guarded(&plan,None);
                    let name=if guard {plan.str(d.name)}else{""};
                    format!("{name}\0{}",lower(&plan,d.body,&scope).unwrap())
                },
                _=>String::new(),
            };
            args.push(text);
        }
        let refs:Vec<_>=args.iter().map(String::as_str).collect();
        emit(dst,"read",1,&refs,lower(&plan,code,&scope));
    }
}
