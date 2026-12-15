    fn check_reply_admitted_data(&self,cap:&Capability)->Result<(),Verdict>{
        let current=self.view.scene.session();
        let info=cap.info();
        let mut construction=None;
        loop {
            let code=ce_bindings::ce_data_path_check_reply_admitted(true,current,info.session,self.session.is_some(),self.reply_epoch.is_some(),construction.is_some(),construction.unwrap_or_default()).unwrap();
            match code {
                70=>{
                    let c=exact_engine_api::Construction{
                        session:info.session,generation:info.generation,stamp:cap.stamp,
                    };
                    let check=self.reply_epoch.as_ref().unwrap().check_construction(current,&c,|_|true);
                    construction=Some(check.err().unwrap_or(Verdict::Accepted) as u32);
                }
                71=>{
                    let state=self.session.as_ref().unwrap().work_state(cap.record);
                    let v=ce_bindings::ce_check_reply_admitted(true,current,info.session,true,true,construction.unwrap(),state as u32,info.owner,info.ticket).unwrap();
                    return if ce_bindings::ce_accepts_reply(v).unwrap(){Ok(())}else{Err(Verdict::ALL[v as usize])}
                }
                v=>return Err(Verdict::ALL[v as usize])
            }
        }
    }
