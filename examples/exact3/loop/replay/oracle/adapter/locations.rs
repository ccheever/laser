    pub(crate) fn read(self,root:&Path)->Result<(&'static str,String),String>{
        self.load_from(root,None,true,None,None)
    }

    pub(crate) fn in_revision(self,root:&Path,revision:&str,required:bool,
        work:&Work,deadline:Option<Instant>)->Result<(&'static str,String),String>{
        self.load_from(root,Some(revision),required,Some(work),deadline)
    }

    fn load_from(self,root:&Path,revision:Option<&str>,required:bool,
        work:Option<&Work>,deadline:Option<Instant>)->Result<(&'static str,String),String>{
        let [a,b]=self.0;
        let mut input=vec![0u8;32];
        input[0]=revision.is_some() as u8 + 2*required as u8;
        for (i,s) in [a,b,revision.unwrap_or_default()].into_iter().enumerate(){
            let word=(u64::from(u32::try_from(input.len()).unwrap())<<32)|u64::from(u32::try_from(s.len()).unwrap());
            input[8*i+8..8*i+16].copy_from_slice(&word.to_le_bytes());
            input.extend_from_slice(s.as_bytes());
        }
        let mut state=[0;18];
        let mut reply=[0;6];
        let mut bytes=Vec::new();
        let mut action=0;
        let mut value=Ok(String::new());
        loop {
            let op=super::abi::lo_replay_step(action,1,&input,&mut state,&mut bytes,&reply).unwrap();
            if op==0 {break;}
            action=1;
            reply=[state[1],0,0,state[2],state[3],0];
            let start=state[7] as usize;
            let end=start+state[8] as usize;
            match (op,state[4]){
                (1,_)=>bytes.resize(state[6] as usize,0),
                (6,_)=>{
                    let path=std::str::from_utf8(&input[start..end]).unwrap();
                    match root.join(path).symlink_metadata(){
                        Ok(m)=>reply[1]=m.is_file() as u64,
                        Err(e) if matches!(e.kind(),ErrorKind::NotFound|ErrorKind::NotADirectory)=>{},
                        Err(e)=>value=Err(format!("{path}: {e}")),
                    }
                }
                (20,3)=>{
                    let path=std::str::from_utf8(&input[start..end]).unwrap();
                    value=std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
                }
                (20,4|5)=>{
                    let args:Vec<_>=std::str::from_utf8(&bytes[start..end]).unwrap().split('\0').collect();
                    value=work.unwrap().capture(root,&args,&[],deadline);
                    if state[4]==4 {
                        if let Ok(list)=&value{
                            let dest=state[9] as usize;
                            bytes[dest..dest+list.len()].copy_from_slice(list.as_bytes());
                            reply[5]=list.len() as u64;
                            value=Ok(String::new());
                        }
                    }
                }
                _=>unreachable!(),
            }
            match &value{
                Ok(s) if op==20=>reply[1]=s.len() as u64,
                Err(_)=>reply[2]=1,
                _=>{},
            }
        }
        match state[16]{
            0|1=>Ok((a,value?)),
            2=>Ok((b,value?)),
            3=>Err(format!("keep exactly one of {a} and {b}; neither exists")),
            4=>Err(format!("keep exactly one of {a} and {b}; both exist")),
            5=>Err(value.unwrap_err()),
            _=>unreachable!(),
        }
    }
