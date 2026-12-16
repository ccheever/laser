        let mut state=k::ses_hosting_offer(1,1,1,1).unwrap();
        let mut stage=Some(stage);
        let mut event=Some((sent,source));
        let mut frame=None;
        let mut failed=None;
        loop {
            let q=state.request;
            let mut done=k::SesCompletion{session:q.session,epoch:q.epoch,serial:q.serial,..Default::default()};
            let Launched::InPlace(carrier)=&mut self.host else {unreachable!()};
            match q.op {
                1=>match carrier.position(false) {
                    Ok(p)=>frame=Some(p),
                    Err(e)=>{
                        done.status=1;
                        failed=Some(WriteError::Failed(format!("Read the edit URL and outstanding work: {e}")));
                    }
                },
                2=>if let Err(e)=stage.take().unwrap().commit() {
                    done.status=1;
                    failed=Some(e);
                },
                3=>{
                    let f=frame.take().unwrap();
                    let (sent,source)=event.take().unwrap();
                    self.at=f.at;
                    self.remember(&f.work);
                    self.publish_splice(sent,Reached(f.url,f.work),Some(source));
                    taken.at=f.at;
                },
                4=>{
                    let result=carrier.decide_edit(true);
                    done.status=result.is_err() as u32;
                    let status=k::ses_host_decide(&mut state,&done).unwrap();
                    if status==5 {
                        let error=result.unwrap_err();
                        return Err(OfferError::Refused(Refused::new(Code::Busy,
                            format!("The edit was saved. Reload its publication: {error}"))));
                    }
                    assert_eq!(status,0);
                    if let Some(at)=result.unwrap() {
                        self.at=at;
                        taken.edit_reloaded(at);
                    }
                    return Ok(())
                },
                5=>{
                    let recovery=carrier.decide_edit(false).err().map(|why| format!("restore the accepted page: {why}"));
                    done.status=recovery.is_some() as u32;
                    assert_eq!(k::ses_host_decide(&mut state,&done).unwrap(),5);
                    return Err(OfferError::Write{error:failed.unwrap(),recovery})
                },
                _=>unreachable!(),
            }
            assert_eq!(k::ses_host_decide(&mut state,&done).unwrap(),3);
        }
    }
