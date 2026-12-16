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
            &mut self, _: &Plan, _: ActionsId, _: &[Step], _: &mut dyn Scope,
            slots: &[Value], writes: &mut Vec<(SlotsId,Value)>, _: &mut Vec<String>,
        ) -> Result<(), Trap> {
            self.values.push(slots.to_vec());
            writes.push((SlotsId(0), Value::Number(444.)));
            if self.values.len()==1 { Err(Trap::Malformed {pc:11}) } else { Ok(()) }
        }

        fn commit_concluded(&mut self, refused: bool) { self.decisions.push(refused); }
    }

    let mut source=String::from("component App\n");
    for i in 0..10 { source.push_str(&format!("  state n{i} = {i}\n")); }
    source.push_str("  action mark\n    n0 = 5\n  view\n    text \"mark\"\n");
    let p=contract::compile(&source).unwrap();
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
