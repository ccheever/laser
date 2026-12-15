pub(crate) fn eval_asserts(checked:&contract_types::Checked<'_>)->Result<(),Vec<CompileError>> {
    let mut state=[0;6];
    let mut stack=Vec::new();
    let mut message=vec![0;128];
    let op=cli_k::cli_assert_step(0,0,0,false,&[],&[],&[],&mut state,&mut stack,&mut message).unwrap();
    assert_eq!(op,1);
    let mut errors=Vec::new();
    let lowered=match contract_lower::compile_assert_plan(checked) {
        Ok(v)=>v,
        Err(es)=>{
            assert_eq!(cli_k::cli_assert_step(op,1,0,false,&[],&[],&[],&mut state,&mut stack,&mut message).unwrap(),101);
            return Err(es.into_iter().map(CompileError::from).collect());
        }
    };
    let count=lowered.as_ref().map_or(0,|(_,items)|items.len());
    let mut op=cli_k::cli_assert_step(op,0,count.try_into().unwrap(),false,&[],&[],&[],&mut state,&mut stack,&mut message).unwrap();
    let mut left=Vec::new();
    let mut right=Vec::new();
    loop {
        match op {
            100=>return Ok(()),
            101=>return Err(errors),
            _=>{}
        }
        let (plan,items)=lowered.as_ref().unwrap();
        let item=&items[state[2] as usize];
        let mut detail=String::new();
        let mut tag=0;
        match op {
            2|3=>{
                let code=if op==2 {
                    left.clear();right.clear();item.lhs
                } else {item.rhs.unwrap()};
                match exact_core_eval::lower(plan.code(code)) {
                    Err(e)=>{tag=1;detail=e.to_string();}
                    Ok(steps)=>match exact_core_eval::run(&steps,plan,&mut PureAssertScope::new(plan)) {
                        Ok(v)=>if op==2 {left=prefix(&v);} else {right=prefix(&v);},
                        Err(trap)=>{
                            detail=format!("{trap:?}");
                            tag=match trap {
                                Trap::IterationLimit{..}=>3,Trap::CallLimit{..}=>4,
                                Trap::CallDepth{..}=>5,Trap::ValueTooLarge{..}=>6,
                                Trap::ValueTooDeep{..}=>7,_=>2,
                            };
                        }
                    }
                }
            }
            4=>{
                let id=["","assert-failed","assert-eval","assert-budget"][state[4] as usize];
                let text=std::str::from_utf8(&message[..state[5] as usize]).unwrap();
                errors.push(assert_err(id,text,item.span));
            }
            _=>panic!("assert request {op}")
        }
        stack.resize(2*left.len().max(right.len()),0);
        loop {
            let next=cli_k::cli_assert_step(op,tag,0,item.rhs.is_some(),&left,&right,detail.as_bytes(),
                &mut state,&mut stack,&mut message).unwrap();
            if next!=250 {op=next;break}
            message.resize(message.len().checked_mul(2).unwrap(),0);
        }
    }
}
