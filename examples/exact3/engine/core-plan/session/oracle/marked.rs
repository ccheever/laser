fn marked_turns() {
    use exact_core_eval::{Scope, Step, Trap};
    use std::{cell::RefCell, rc::Rc};

    #[derive(Default)]
    struct Capture {
        values: Vec<Vec<Value>>,
        decisions: Vec<bool>,
    }

    impl exact_core_plan::ActionHook for Capture {
        fn markers(&self, _: ActionsId) -> Option<&[u32]> { Some(&[0]) }

        fn eval_marked(
            &mut self, plan: &Plan, id: ActionsId, body: &[Step], scope: &mut dyn Scope,
            slots: &[Value], writes: &mut Vec<(SlotsId,Value)>, _: &mut Vec<String>,
        ) -> Result<(), Trap> {
            let compare = |steps: &[Step], code: &[u8]| {
                let expected = exact_core_eval::lower(code).unwrap();
                assert_eq!(steps.len(), expected.len());
                for (got, want) in steps.iter().zip(expected) {
                    assert_eq!((got.pc, got.operand), (want.pc, want.operand));
                    assert!(std::ptr::fn_addr_eq(got.run, want.run));
                }
            };
            compare(body, plan.code(plan.actions[id.0 as usize].body));
            assert!(scope.executable(0).is_none());
            let saved = scope.executable(1).unwrap();
            assert!(scope.executable(2).is_none());
            compare(&saved, plan.code(plan.derives[1].body));
            self.values.push(slots.to_vec());
            writes.push((SlotsId(0), Value::Number(444.)));
            if self.values.len()==1 { Err(Trap::Malformed {pc:11}) } else { Ok(()) }
        }

        fn commit_concluded(&mut self, refused: bool) { self.decisions.push(refused); }
    }

    let mut source=String::from("component App\n");
    for i in 0..10 { source.push_str(&format!("  state n{i} = {i}\n")); }
    source.push_str("  derive settled = n0 + n1\n  derive lazy = n1 + n2 + n3 + n4 + n5 + n6\n");
    source.push_str("  action mark\n    n0 = 5\n  view\n    text \"mark\"\n");
    let mut p=contract::compile(&source).unwrap();
    p.derives[1].unsettled = true;
    let trace="marked_snapshot";
    let mut session=launch(trace,&p,0.,true).unwrap();
    let observed=Rc::new(RefCell::new(Capture::default()));
    session.set_action_hook(Some(observed.clone()));
    let mut batch:Vec<_>=(0..10).rev().map(|i|(SlotsId(i),Value::Number(100.+f64::from(i)))).collect();
    batch.push((SlotsId(9),Value::Number(999.)));
    session.set_slots_direct(&batch);
    for (id, value) in &batch {
        record(trace,30,"",&[],&[id.0 as u64,value.as_number().unwrap().to_bits()],0,&[]);
    }
    batch[0]=batch.pop().unwrap();
    for attempt in 0..3 {
        let issued=session.action(ActionsId(0),&[]);
        if attempt==0 {
            assert!(matches!(issued,Err(ActionError::Trap(Trap::Malformed{pc:11}))));
        } else { issued.as_ref().unwrap(); }
        let hook=observed.borrow();
        let failed = issued.is_err();
        let applied = session.slot(SlotsId(0)) == Some(&Value::Number(444.));
        let status = if failed {6} else if applied {7} else {5};
        record("run_marked", 128, "", &[], &[1,7,failed.into()], 0,
               &[1, (hook.values.len()-attempt) as u64, status]);
        assert_eq!(hook.decisions.len(),attempt+1,"missing hook conclusion");
        assert_eq!(hook.decisions[attempt],failed,"wrong hook conclusion");
        record("hook_commit", 145, "", &[], &[1, failed.into()], 0,
               &[1, 1 + u64::from(hook.decisions[attempt])]);
        let snapshot=&hook.values[attempt];
        assert_eq!(snapshot.len(),10);
        if attempt<2 {
            let positions:Vec<_>=batch.iter().enumerate().map(|(i,(slot,v))| {
                let found=snapshot.iter().position(|value|value==v).unwrap();
                assert_eq!(found,slot.0 as usize);
                ((found as u64)<<32)|i as u64
            }).collect();
            for (page,rows) in positions.chunks(8).enumerate() {
                let end=if page==0 {8} else {u64::MAX};
                let mut expected=vec![end,rows.len() as u64];
                expected.extend_from_slice(rows);
                record(trace,94,"",&[],&[8*page as u64,10,0],0,&expected);
            }
            if attempt==1 { record(trace,32,"",&[],&[],0,&[]); }
        } else {
            assert_eq!(snapshot[0],Value::Number(444.));
            assert_eq!(snapshot[9],Value::Number(999.));
            record(trace,94,"",&[],&[0,10,0],0,&[u64::MAX,0]);
        }
    }
    assert_eq!(observed.borrow().decisions,[true,false,false]);
}

// A present empty marker list still selects the hook. Stage one
// ordinary write and refusal line before its two extra outputs.
fn mixed_turns() {
    use exact_core_eval::{Scope, Step, Trap};
    use std::{cell::{Cell, RefCell}, rc::Rc};

    #[derive(Default)]
    struct Capture {
        query: Cell<u64>,
        answer: bool,
        slot: u32,
        width: usize,
        trap: bool,
        decisions: Vec<bool>,
    }
    impl exact_core_plan::ActionHook for Capture {
        fn markers(&self, id: ActionsId) -> Option<&[u32]> {
            assert_eq!(id.0, 0);
            self.query.set(self.query.get()+1);
            self.answer.then_some(&[])
        }
        fn eval_marked(
            &mut self, _: &Plan, _: ActionsId, _: &[Step], scope: &mut dyn Scope,
            slots: &[Value], writes: &mut Vec<(SlotsId,Value)>, lines: &mut Vec<String>,
        ) -> Result<(), Trap> {
            self.width=slots.len();
            scope.store(SlotsId(0),Value::Number(222.),18)?;
            scope.refuse("first","scope");
            writes.push((SlotsId(self.slot),Value::Number(444.)));
            lines.push("second".into());
            if self.trap { Err(Trap::Malformed {pc:21}) } else { Ok(()) }
        }
        fn commit_concluded(&mut self, refused: bool) { self.decisions.push(refused); }
    }

    for n in 1..=8u32 {
        let mut source=String::from("component App\n");
        for i in 0..n { source.push_str(&format!("  state n{i} = {i}\n")); }
        source.push_str("  action mark\n    n0 = 5\n  view\n    text \"mark\"\n");
        let p=contract::compile(&source).unwrap();
        for case in 0..5 {
            let links=exact_core_link::dynamic(StyleColumn::Web);
            let mut session:Session=exact_core_plan::boot_selected(&p,1,Default::default(),"/",0.,links).unwrap();
            let slot=if case==4 {n-1} else {0};
            let hook=Rc::new(RefCell::new(Capture {
                answer: case>=2, trap: case==2, slot, ..Default::default()
            }));
            if case!=0 { session.set_action_hook(Some(hook.clone())); }
            let issued=session.action(ActionsId(0),&[]);
            let state=hook.borrow();
            let marked=state.width>0;
            let provider=u64::from(case!=0);
            assert_eq!(state.query.get(),provider,"marker query count");
            record("mixed_hook",152,"",&[],&[provider,0,1+u64::from(state.answer),n.into()],0,
                   &[state.query.get(),if marked {7} else {6},state.width as u64]);
            if case!=0 { assert_eq!(state.decisions,[issued.is_err()]); }
            if case==2 {
                assert!(matches!(issued,Err(ActionError::Trap(Trap::Malformed{pc:21}))));
                assert!(session.journal_lines().is_empty());
                assert_eq!(session.slot(SlotsId(0)),Some(&Value::Number(0.)));
                continue;
            }
            issued.unwrap();
            if case<2 {
                assert_eq!(session.slot(SlotsId(0)),Some(&Value::Number(5.)));
                continue;
            }
            assert_eq!(state.width,n as usize);
            let lines=session.journal_lines();
            assert_eq!(lines,["router first refused: scope","second"],"wrong marked journal");
            let found=(0..n).find(|&i| session.slot(SlotsId(i))==Some(&Value::Number(444.)))
                .expect("missing marked write");
            assert_eq!(found,slot);
            if slot!=0 { assert_eq!(session.slot(SlotsId(0)),Some(&Value::Number(222.))); }
            let mut out=vec![0,4,1,0,6<<32|1,u64::from(found)];
            for line in lines {
                out.extend([if line=="second" {7<<32|1} else {1<<32|1},0]);
            }
            record("mixed_hook",151,"",&[0,slot.into()],&[1,1,0,0,0,1,1],0,&out);
        }
    }
}

// A hook can supply a site outside the plan bytecode. The packed
// last-write tag is the bitwise union of that site and the action.
fn scope_turns() {
    use exact_core_eval::{Scope, Step, Trap};
    use std::{cell::RefCell,rc::Rc};
    struct Capture { pc:usize, intent:&'static str, message:&'static str }
    impl exact_core_plan::ActionHook for Capture {
        fn markers(&self, _:ActionsId) -> Option<&[u32]> { Some(&[]) }
        fn eval_marked(
            &mut self, _: &Plan, id: ActionsId, _: &[Step], scope: &mut dyn Scope,
            _: &[Value], _: &mut Vec<(SlotsId,Value)>, _: &mut Vec<String>,
        ) -> Result<(), Trap> {
            for index in [0,1,2,3,u16::MAX] {
                let loan=match scope.param(index,self.pc) {
                    Ok(Value::Number(v))=>v as u64,
                    Err(Trap::BadParam{pc,index:i}) if pc==self.pc && i==index=>0,
                    _=>panic!("invalid parameter reply"),
                };
                record("hook_scope",157,"",&[],&[index.into(),id.0.into()],0,&[loan]);
            }
            scope.store(SlotsId(0),Value::Number(12.),self.pc)?;
            scope.refuse(self.intent,self.message);
            Ok(())
        }
        fn commit_concluded(&mut self, refused:bool) { assert!(!refused); }
    }
    let p=contract::compile(r#"component App
  state n = 0
  action zero
    n = 1
  action one(a: number)
    n = a
  action two(a: number, b: number)
    n = a + b
  action three(a: number, b: number, c: number)
    n = a + b + c
  view
    text "mark"
"#).unwrap();
    let args=[Value::Number(1.),Value::Number(2.),Value::Number(3.)];
    for id in 0..4 {
        for (site,intent,message) in [
            (0u64,"",""),(18,"go","blocked"),(0xffffffff,"\0","nul\0"),
            (0x100000000,"link","⛵"),(0x200000007,"reset","é\n二"),
            (0x8000000000000010,"escape","\\\""),(0x10000000c,"Δ",""),
            (u64::MAX,"⏱","end"),
        ] {
            let links=exact_core_link::dynamic(StyleColumn::Web);
            let mut session:Session=exact_core_plan::boot_selected(&p,1,Default::default(),"/",0.,links).unwrap();
            let pc=site as usize;
            session.set_action_hook(Some(Rc::new(RefCell::new(Capture{pc,intent,message}))));
            session.action(ActionsId(id),&args[..id as usize]).unwrap();
            let packed=session.last_write_pc(SlotsId(0)).expect("missing hook pc");
            record("hook_scope",155,"",&[],&[id.into(),pc as u64],0,&[packed]);
            let [line]=session.journal_lines() else { panic!("missing scope refusal") };
            let bytes=[intent.as_bytes(),message.as_bytes(),line.as_bytes()].concat();
            record_bytes("hook_scope",156,&bytes,&[],&[intent.len() as u64,message.len() as u64],
                         0,&[line.len() as u64]);
        }
    }
}
