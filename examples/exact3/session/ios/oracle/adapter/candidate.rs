        let mut step=crate::k::ios_candidate(0,true).unwrap();
        let mut saved=None;
        let mut result=None;
        let mut retirement=None;
        let mut recovery=None;
        let previous_id=self.publication().identifier.clone();
        let mut product=Some(product);
        let candidate_id=product.as_ref().unwrap().identifier.clone();
        let mut prepare=Some(prepare);
        let mut old_pid=0;
        let mut old_at=Revisions::default();
        let mut cleanup=None;
        loop {
            let ok=match step {
                1=>{ self.finish_retirement().map_err(refused)?; true }
                2=>{
                    #[cfg(test)]
                    self.count_edit_work("installs",1);
                    let device=self.device.as_mut().ok_or_else(||refused("device closed"))?;
                    checked(device.install(product.as_ref().unwrap())).map_err(refused)?;
                    true
                }
                3=>{
                    let socket=self.socket.with_extension(if self.socket.extension().is_some_and(|ext|ext=="alt") {"sock"}else{"alt"});
                    self.candidate_number+=1;
                    let witness=self.lease.with_file_name(format!("witness-{}",self.candidate_number));
                    old_pid=std::mem::take(&mut self.pid);
                    old_at=std::mem::take(&mut self.at);
                    saved=Some((
                        std::mem::replace(&mut self.socket,socket),
                        std::mem::replace(&mut self.witness,witness),
                        std::mem::take(&mut self.started_seed),
                        self.active.replace(product.take().unwrap()),
                        self.stream.take(),
                        std::mem::take(&mut self.call_cursor)
                    ));
                    true
                }
                4=>match self.start(){
                    Ok(())=>true,
                    Err(e)=>{result=Some(Err(refused(e))); false}
                }
                5=>{
                    let answer=prepare.take().unwrap()(self,old_pid);
                    let ok=answer.is_ok();
                    result=Some(answer);
                    ok
                }
                6=>{
                    retirement=self.device.as_mut().unwrap().uninstall(&candidate_id,self.pid).err();
                    if retirement.is_some() { self.retiring=Some((candidate_id.clone(),self.pid)); }
                    retirement.is_none()
                }
                7=>{
                    recovery=self.device.as_ref().unwrap().live(old_pid).err();
                    let (socket,witness,started,active,stream,cursor)=saved.take().unwrap();
                    self.active=active;
                    self.stream=stream;
                    self.call_cursor=cursor;
                    self.pid=0;
                    self.at=Revisions::default();
                    let _=fs::remove_file(std::mem::replace(&mut self.socket,socket));
                    remove_witness(&std::mem::replace(&mut self.witness,witness));
                    self.started_seed=started;
                    recovery.is_none()
                }
                8=>{
                    recovery=self.verify_previous(&previous_id,old_pid,old_at).err();
                    recovery.is_none()
                }
                9=>{
                    self.stream=None;
                    self.at=Revisions::default();
                    false
                }
                10=>{self.pid=old_pid; true}
                11=>{
                    self.retiring=Some((previous_id.clone(),old_pid));
                    self.open_reused=None;
                    self.reinstalled=false;
                    let (socket,witness,..)=saved.take().unwrap();
                    cleanup=Some((socket,witness));
                    true
                }
                12=>self.finish_retirement().is_ok(),
                13=>{
                    let (socket,witness)=cleanup.take().unwrap();
                    let _=fs::remove_file(socket);
                    remove_witness(&witness);
                    true
                }
                0=>break,
                _=>unreachable!()
            };
            step=crate::k::ios_candidate(step,ok).unwrap();
        }
        result.unwrap().map_err(|error| {
            let mut errors=retirement.into_iter().collect::<Vec<_>>();
            if let Some(reason)=recovery {
                errors.push(format!("the previous app is unreachable: {reason}; reopen the checkpoint"));
            }
            if errors.is_empty(){error}
            else{refused(format!("{}; recovery: {}",error.message,errors.join("; ")))}
        })
