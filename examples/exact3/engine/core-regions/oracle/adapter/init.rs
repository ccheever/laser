                    let mut state=[0;2];
                    let mut value=None;
                    let mut ok=true;
                    loop{
                        let action=regions_k::ffi::cr_init(&mut state,crate::count32(bodies.len())?,ok).unwrap();
                        if action==4{break}
                        let (slot,body)=&programs.bodies[bodies[state[0] as usize] as usize];
                        match action{
                            1=>value=Some(run(body,p,FRAME)?),
                            2=>ok=value.as_ref().unwrap().conforms(p,p.slot(*slot).ty),
                            3=>{INIT.insert(slot.0,value.take().unwrap());}
                            5=>return Err(Trap::SlotValue{slot:slot.0 as usize,typed:value.unwrap().typed(p,p.slot(*slot).ty)}),
                            _=>unreachable!()
                        }
                    }
