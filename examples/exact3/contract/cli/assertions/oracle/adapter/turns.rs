    let mut last_action = "initial state".to_string();
    let mut last_diff = "(initial state)".to_string();
    let mut cursor=[0;8];
    let mut op=cli_k::cli_turn_step(0,0,sc.steps.len().try_into().unwrap(),0,&[],&[],&mut cursor).unwrap();
    let mut args=Vec::new();
    let mut lhs=Vec::new();
    let mut rhs=Vec::new();
    let mut trap=String::new();
    while op!=100 {
        let i=cursor[2] as usize;
        let j=cursor[6] as usize;
        let (action,span)=match &sc.steps[i] {
            AssertStep::Do{action,span,..}=>(action.as_str(),*span),
            AssertStep::Expect{span,..}=>(last_action.as_str(),*span)
        };
        let (mut tag,mut requires,mut argc)=(0,0,0);
        match op {
            1=>{
                lhs.clear();
                rhs.clear();
                args.clear();
                match &sc.steps[i] {
                    AssertStep::Do{args,..}=>{
                        requires=req_counts.get(&i).copied().unwrap_or_default();
                        argc=args.len();
                    }
                    AssertStep::Expect{rhs,..}=>tag=1+u32::from(rhs.is_some())
                }
            }
            2|3|5|6=>{
                let name=turn_name(op,i,j);
                let value=if op==3 {runner.derive(&name)}
                    else {find_lifted_derive(&plan,&name).and_then(|resolved|runner.derive(&resolved))};
                let bytes=value.as_ref().map(crate::vnext::prefix).unwrap_or_default();
                if op==6 {rhs=bytes;} else {lhs=bytes;}
                if op==3 {
                    if let Some(value)=value {args.push(value);}
                }
            }
            4=>{
                let before=snapshot_slots(&mut runner,&slot_pairs);
                match find_lifted_action(&plan,action) {
                    None=>tag=1,
                    Some(lifted)=>match runner.act(&lifted,std::mem::take(&mut args)) {
                        Err(e)=>{tag=2;trap=e;}
                        Ok(())=>{
                            let after=snapshot_slots(&mut runner,&slot_pairs);
                            check_state_invariants(file,&sc.component,&after,cursor[3] as usize,action,span)?;
                            last_diff=format_slot_diff(&before,&after);
                            last_action=format!("do {action}");
                        }
                    }
                }
            }
            101=>{
                let code=cursor[7];
                let label=if code==1 {sc.component.as_str()} else {action};
                let snap;
                let diff=match code {
                    2=>{snap=format_snapshot(&snapshot_slots(&mut runner,&slot_pairs));&snap}
                    6=>&trap,
                    _=>&last_diff
                };
                let mut stack=vec![0;(2*lhs.len().max(rhs.len())).min(u32::MAX as usize)];
                let mut dst=vec![0;128];
                let message=loop {
                    let n=cli_k::cli_turn_error(code,cursor[3],cursor[6],label.as_bytes(),diff.as_bytes(),
                        &lhs,&rhs,&mut stack,&mut dst).unwrap();
                    if n!=-1 {
                        dst.truncate(usize::try_from(n).unwrap());
                        break String::from_utf8(dst).unwrap()
                    }
                    dst.resize(crate::vnext::grow_loan(dst.len(),0),0);
                };
                let mut row=[0;6];
                assert!(cli_k::cli_report(0,code,i as u32,0,1,&mut row).unwrap());
                let (phase,id,text,at)=(
                    ["","assert"][row[0] as usize],
                    ["","assert-failed","assert-eval","assert-budget","assert-state-failed"][row[1] as usize],
                    [message].into_iter().nth(row[2] as usize).unwrap(),
                    match &sc.steps[row[3] as usize] {
                        AssertStep::Do{span,..}|AssertStep::Expect{span,..}=>*span
                    });
                return Err(CompileError{pass:phase,id:id.into(),message:text,span:at,file:None,related:Box::new([])})
            }
            _=>panic!("turn request {op}")
        }
        op=cli_k::cli_turn_step(op,tag,requires.try_into().unwrap(),argc.try_into().unwrap(),
            &lhs,&rhs,&mut cursor).unwrap();
    }
    Ok(())
}

fn turn_name(role:u32,i:usize,j:usize)->String {
    let mut dst=[0;64];
    let n=cli_k::cli_turn_binding(role,i.try_into().unwrap(),j.try_into().unwrap(),&mut dst).unwrap();
    std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap().into()
}
