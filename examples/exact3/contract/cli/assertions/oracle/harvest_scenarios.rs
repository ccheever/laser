use exact_plan::{Opcode, StrId};
include!("snapshot.rs");
fn scenario_vectors() {
    for (first,second,write) in [(2.0f64,0.0f64,20.0f64),(-1.,1.,0.),(13.,6.,-100.)] {
        let mut plan = fixture();
        let init0=plan.slots[0].init.offset as usize;
        let init1=plan.slots[1].init.offset as usize;
        let at=plan.actions[0].body.offset as usize;
        for (off,n) in [(init0,first as f64),(init1,second as f64),(at,write as f64)] {
            plan.code.to_mut()[off+1..off+9].copy_from_slice(&n.to_le_bytes());
        }
        let mut runner=PureScenario::boot(plan).unwrap();
        runner.act("act",vec![]).unwrap();
        let number=|key| match runner.slot(key).unwrap() {
            Value::Number(x)=>x.to_bits(), _=>unreachable!()
        };
        println!("snapshot\t{}\t{}\t{}\t{}\t{}",first.to_bits(),second.to_bits(),write.to_bits(),number("a"),number("out"));
    }
    for i in [0,1,63,64,65] {
        println!("turn\t{i}\t{}",if i>=MAX_ASSERT_TURNS {u32::MAX} else {i as u32+1});
    }
    for name in NAV_VERBS.iter().copied().chain(["now","performanceNow","exactTime","frame","measure","nav","other","Go","selectX",""]) {
        for call in [true,false] {
            let span=contract_syntax::parse("component App:\n  view:\n    text(\"ok\")").unwrap().components[0].span;
            let e=if call {Expr::Call(name.into(),vec![],span)} else {Expr::Ident(name.into(),span)};
            let target=contract_syntax::parse("component App:\n  view:\n    text(\"ok\")").unwrap();
            let status=if check_expr_purity(&target.components[0],&e,"act",span).is_ok() {0} else if call {3} else {2};
            println!("effect\t{}\t{call}\tfalse\t{status}",hex(name.as_bytes()));
            println!("effect\t{}\t{call}\ttrue\t{}",hex(name.as_bytes()),expr_uses_route(&e,"nav") as u32);
        }
    }
    for name in ["act","act#","act#2","act2","ac","Act",""] {
        let mut plan=fixture();
        let key=plan.strings.len();
        plan.strings.push(name.to_string()); plan.actions[0].name=StrId(key as u32);
        let score=match find_lifted_action(&plan,"act").as_deref(){None=>0,Some("act")=>2,_=>1};
        println!("lift\t{}\t{score}",hex(name.as_bytes()));
    }
}
