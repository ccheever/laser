{
    use crate::lowering::{self,Expr};
    use exact_plan::{asm::Asm,builder::PlanBuilder,TypeKind};
    let mut builder=PlanBuilder::new(0,1);
    let num=builder.primitive(TypeKind::Number);
    let mut init=Asm::new();
    init.number(0.);
    let init=builder.code(init);
    let slot=builder.slot("s",num,init);
    let literal=builder.str("é");
    let d0=builder.derive("fixed",num,init);
    let mut read=Asm::new();
    read.load_slot(slot);
    let read=builder.code(read);
    let d1=builder.derive("read",num,read);
    let mut programs=vec![init,read];
    for op in [Opcode::Add,Opcode::Sub,Opcode::Mul,Opcode::Div,Opcode::Rem,
               Opcode::Eq,Opcode::Ne,Opcode::Lt,Opcode::Le,Opcode::Gt,Opcode::Ge] {
        for x in [-1.,0.,0.5,1.,2.,4294967295.,4294967296.] {
            let mut asm=Asm::new();
            asm.load_slot(slot).number(x).simple(op);
            programs.push(builder.code(asm));
        }
    }
    for op in [Opcode::Not,Opcode::Neg,Opcode::Some,Opcode::StoreSlot,Opcode::BindLocal,Opcode::LoadDerive] {
        let mut asm=Asm::new();
        asm.load_slot(slot);
        match op {
            Opcode::BindLocal=>{asm.bind_local().load_local(0).drop_local();}
            Opcode::StoreSlot=>{asm.store_slot(slot);}
            Opcode::LoadDerive=>{asm.load_derive(d0).load_derive(d1).simple(Opcode::Add).simple(Opcode::Add);}
            _=>{asm.simple(op);}
        }
        programs.push(builder.code(asm));
    }
    for op in [Opcode::Some,Opcode::Add,Opcode::DropLocal,Opcode::Unit,Opcode::Pop,Opcode::None] {
        let mut asm=Asm::new();
        asm.simple(op);
        programs.push(builder.code(asm));
    }
    for i in 0..10 {
        let mut asm=Asm::new();
        match i {
            0=>{asm.simple(Opcode::None).simple(Opcode::Some);}
            1=>{asm.load_param(0).call(Stdlib::EscapeHtml);}
            2=>{asm.str(literal).str(literal).simple(Opcode::Concat);}
            3=>{asm.load_param(0).str(literal).simple(Opcode::Concat);}
            4=>{asm.number(1.).number(2.);}
            5=>{asm.number(3.).list(1).call(Stdlib::Length);}
            6=>{asm.load_local(1);}
            7=>{asm.call(Stdlib::Range);}
            8=>{asm.load_slot(slot).call(Stdlib::ToString);}
            _=>{asm.bool(true).simple(Opcode::Not);}
        }
        programs.push(builder.code(asm));
    }
    for i in 0..5 {
        let mut asm=Asm::new();
        let otherwise=asm.label();
        let end=asm.label();
        asm.bool(true).jump_if_false(otherwise).number(1.);
        if i==1 {asm.number(2.).simple(Opcode::Div);}
        if i==2 {asm.store_slot(slot);}
        if i==3 {asm.number(0.);}
        if i==4 {asm.bind_local();}
        asm.jump(end).place(otherwise).number(3.);
        if i==4 {asm.bind_local();}
        asm.place(end);
        if i==4 {asm.load_local(0).drop_local();}
        programs.push(builder.code(asm));
    }
    let raw=builder.finish().unwrap();
    let plan=Plan::new(&raw);
    let facts=DeriveFacts::compute(&plan);
    let mut edges=vec![];
    let mut offsets=vec![0];
    for d in &plan.derives {
        for ins in instructions(plan.code(d.body)) {
            let i=ins.unwrap();
            edges.extend([i.op as u32,i.args[0] as u32]);
        }
        offsets.push(edges.len()/2);
    }
    let flags:Vec<_>=facts.const_derives.iter().zip(&facts.derive_traps)
        .map(|(c,t)|u8::from(*c)+u8::from(*t)*2).collect();
    writeln!(rows,"facts {:?} {:?} {:?}",offsets,edges,flags).unwrap();
    for code in programs {
        let mut words=Vec::new();
        let mut spans=Vec::new();
        for body in std::iter::once(code).chain(plan.derives.iter().map(|d|d.body)) {
            for ins in instructions(plan.code(body)) {
                let ins=ins.unwrap();
                let bits=if ins.op==Opcode::Str {plan.str(exact_plan::StrId(ins.args[0] as u32)).len() as u64}
                         else {ins.number.to_bits()};
                words.extend([ins.pc as u64,ins.op as u64,ins.args[0],bits]);
            }
            spans.push(words.len()/4);
        }
        for checked in [false,true] {
            let result=if checked {lowering::parameters(&plan,code,&[Expr::Input])} else {lowering::lower(&plan,code)};
            let expected=match result {
                Err(e)=>format!("err {}",hex(&e)),
                Ok(b)=>{
                    let tag=match &b.value {
                        Expr::Number(_)=>0,Expr::Text(_)=>1,Expr::Bool(_)=>2,Expr::Slot(_)=>3,
                        Expr::Op(..)=>4,Expr::Function(..)=>5,Expr::Choose(..)=>6,Expr::Option(_)=>7,
                        Expr::All(_)=>8,Expr::Fits(_)=>9,Expr::CheckedConcat(_)=>10,Expr::Temporary(..)=>11,
                        Expr::List(_)=>12,Expr::Parameter(..)=>13,Expr::Input=>14,Expr::Unit=>15
                    };
                    format!("ok {tag} {} {} {} {} {} {}",b.value.arithmetic() as u8,b.value.finite_by_construction() as u8,
                            b.writes.len(),b.checks.len(),b.staging.len(),hex(&b.value.js()))
                }
            };
            writeln!(rows,"body {} {} {} {expected}",checked as u8,spans.iter().map(usize::to_string).collect::<Vec<_>>().join(","),
                words.iter().map(u64::to_string).collect::<Vec<_>>().join(",")).unwrap();
        }
    }
}
