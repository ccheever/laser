        let mut state=[0,budget.steps,0,0,0];
        let mut stack=Vec::<u64>::new();
        let mut calls=Vec::<u32>::new();
        let mut constants=Vec::<u32>::new();
        constants.try_reserve_exact(self.constants.len()*3)?;
        for &v in &self.constants {
            match v {
                Value::Text(_)=>constants.extend_from_slice(&[1,0,0]),
                Value::Int(n)=>constants.extend_from_slice(&[2,n as u32,(n as u64>>32) as u32]),
            }
        }
        let mut emit=emit;
        loop {
            let code=core_k::core_vm_continue(self.code,self.nodes.len() as u32,&constants,table.0.len()>2,
                budget.stack as u64,budget.depth as u64,&mut state,&mut stack,&mut calls).unwrap();
            let top=state[2] as usize*2;
            match code {
                0=>return Ok(if top==0 {None} else if stack[top-2]==1 {
                    Some(self.constants[stack[top-1] as usize])
                } else {Some(Value::Int(stack[top-1] as i64))}),
                35=>{
                    let Value::Text(text)=self.constants[stack[top+1] as usize] else {unreachable!()};
                    match &mut emit {
                        Emitter::Text(callback)=>callback(text)?,
                        Emitter::Node(callback)=>callback(state[4],text)?,
                    };
                },
                36=>{
                    stack.try_reserve(2)?;
                    stack.resize(stack.capacity()/2*2,0);
                },
                37=>{
                    calls.try_reserve(1)?;
                    calls.resize(calls.capacity(),0);
                },
                status=>return Err(super::k_fault(status)),
            }
        }
    }
}
