                let handle=(u64::from(site.generation)<<32)|u64::from(site.slot);
                match port::native::ffi::cp_session_attach_step(
                    SELECT,false,links.regions.is_some(),false,false,index as u64,*cut as u64,
                    id.0,parent.0,handle,&mut owner,
                ).unwrap() {
                    0=>(),
                    1=>(links.regions.unwrap().tree.attach)(turn,region_parent(owner))?,
                    8=>return Err(CoreFault::InvalidPlan),
                    request=>panic!("invalid attachment {request}"),
                }
