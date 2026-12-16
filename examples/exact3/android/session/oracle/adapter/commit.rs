            for (i,c) in commits.into_iter().enumerate(){
                let mut refs=[None,None,None];
                let mut state=$crate::ffi::AndroidCommit::default();
                let mut error=None;
                loop {
                    match $crate::ffi::and_commit_step(&mut state,error.is_none()).unwrap() {
                        op @ 1..=3=>{
                            let text=match op {
                                1=>commit_decimal(c.node),
                                2=>commit_decimal(c.wire_id() as u64),
                                _=>c.format_payload(),
                            };
                            match env.new_string(text) {
                                Ok(s)=>refs[(op-1) as usize]=Some(s),
                                Err(e)=>error=Some(e),
                            }
                        }
                        op @ 4..=6=>{
                            let j=(op-4) as usize;
                            error=arr.set_element(env,i*3+j,refs[j].as_ref().unwrap()).err();
                        }
                        7=>{
                            let s0=refs[0].take().unwrap();
                            env.delete_local_ref(s0);
                        }
                        8=>{
                            let s1=refs[1].take().unwrap();
                            env.delete_local_ref(s1);
                        }
                        9=>{
                            let s2=refs[2].take().unwrap();
                            env.delete_local_ref(s2);
                        }
                        _=>break,
                    }
                }
                if let Some(e)=error{return Err(e)}
            }
