pub(crate) fn eval_asserts(checked:&contract_types::Checked<'_>)->Result<(),Vec<CompileError>> {
    let mut state=[0;6];
    let mut stack=Vec::new();
    let mut message=vec![0;128];
    let op=cli_k::cli_assert_step(0,0,0,false,&[],&[],&[],&mut state,&mut stack,&mut message).unwrap();
    assert_eq!(op,1);
    let mut headers=Vec::new();
    let mut messages=Vec::new();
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
            101=>return Err(headers.chunks_exact(6).map(|row|{
                CompileError{pass:["","assert"][row[0] as usize],
                    id:["","assert-failed","assert-eval","assert-budget"][row[1] as usize].into(),
                    message:std::mem::take(&mut messages[row[2] as usize]),
                    span:lowered.as_ref().unwrap().1[row[3] as usize].span,file:None,related:Box::new([])}
            }).collect()),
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
                headers.resize(headers.len()+6,0);
                assert!(cli_k::cli_report(1,state[4],state[2],messages.len() as u32,count as u32,&mut headers).unwrap());
                messages.push(String::from_utf8(message[..state[5] as usize].to_vec()).unwrap());
            }
            _=>panic!("assert request {op}")
        }
        stack.resize((2*left.len().max(right.len())).min(u32::MAX as usize),0);
        loop {
            let next=cli_k::cli_assert_step(op,tag,0,item.rhs.is_some(),&left,&right,detail.as_bytes(),
                &mut state,&mut stack,&mut message).unwrap();
            if next!=250 {op=next;break}
            message.resize(crate::vnext::grow_loan(message.len(),0),0);
        }
    }
}
