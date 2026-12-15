    fn fence<T>(&mut self, result:&Result<T,PageRefusal>, first:bool) {
        let why=result.as_ref().err().map(error).unwrap_or(0);
        if ffi::pw_finish_page(&mut self.state,first,why).unwrap(){ self.pages=None; }
    }

    fn commit(&mut self,input:PageCommit)->Result<PageAck,PageRefusal>{
        self.pages()?;
        let mut page=self.pages.as_mut().unwrap().page()?;
        let seq=page.head();
        let recovered=page.checkpoint();
        let prior=recovered.map(|c| [c.id,c.page as u64,c.next as u64]).unwrap_or_default();
        let live=ffi::pw_recover(&mut self.state,seq,prior[0],prior[1] as u32).unwrap();
        #[cfg(test)]
        { self.attempted_first=None; }
        let next=load::advance(recovered,&input,live,#[cfg(test)]self.admit_seed)?;
        let next=match next{
            Advance::Retry(c)=>return Ok(load::ack(c,seq)),
            Advance::Stage(c)=>c,
        };
        page.rank_rows(input.rows,next)?;
        if !ffi::pw_ranked(&mut self.state,seq).unwrap(){return Err(Refusal::Exhausted.into());}
        let result=page.commit(input.next_token,self.state[1] as usize);
        let rc=ffi::pw_committed(&mut self.state,next.id,next.page,&prior,
            result.as_ref().err().map(crate::failure).unwrap_or(0)).unwrap();
        #[cfg(test)]
        {self.attempted_first=(self.state[4]!=0).then_some((self.state[5],self.state[6]));}
        result?;
        let held=match rc {2=>self.pages()?.page()?.head(),1=>self.state[7],_=>unreachable!()};
        Ok(load::ack(next,held))
    }

    pub fn answer(&mut self,op:CollectionOp)->CollectionReply{
        use exact_collection_door::{EditDelivery,EditReply};
        let valid=match &op{
            CollectionOp::Open{app_id,name}=>crate::same(app_id,self.names.0) && crate::same(name,self.names.1),
            CollectionOp::Read{from,..}=>*from==exact_collection_api::Cut::Low,
            _=>true,
        };
        let mut s=self.state;
        #[cfg(test)]
        let valid=if self.unchecked_open {s[2]=1;true}else{valid};
        match ffi::pw_door(&s,op.kind() as u32,valid).unwrap(){
            0=>{
                let head=self.read(0).map(|w|w.head).map_err(port);
                ffi::pw_opened(&mut self.state,head.is_ok()).unwrap();
                CollectionReply::Opened(head)
            }
            1=>{
                let CollectionOp::Read{limit,..}=op else{unreachable!()};
                CollectionReply::Read(self.read(limit).map_err(port))
            }
            2=>{
                let CollectionOp::CommitPage(page)=op else{unreachable!()};
                CollectionReply::Paged(Box::new(self.post_page(*page).map_err(|why|{
                    match (ffi::pw_page_error(error(&why),true).unwrap(),why){
                        (3,_)=>PageRefused::DifferentRows,
                        (4,PageRefusal::Store(e))=>PageRefused::Replace(ReplaceRefusal::Store(e)),
                        (_,e)=>PageRefused::Replace(ReplaceRefusal::Port(port(e))),
                    }
                })))
            }
            4=>CollectionReply::Opened(Err(OriginRefusal::Descriptor)),
            5=>CollectionReply::Read(Err(OriginRefusal::NotOpen)),
            6=>CollectionReply::Read(Err(OriginRefusal::InvalidWindow(exact_collection_api::Invalid::Span))),
            7=>CollectionReply::Paged(Box::new(Err(PageRefused::Replace(ReplaceRefusal::NotOpened)))),
            8=>CollectionReply::Replaced(Err(ReplaceRefusal::Store(Refusal::WrongPage))),
            9=>{
                let CollectionOp::Edit(edit)=op else{unreachable!()};
                CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused{op:edit.op,why:OriginRefusal::Descriptor}))
            }
            _=>unreachable!()
        }
    }
}

fn error(e:&PageRefusal)->u32{
    match e{
        PageRefusal::Writer(Refused::Origin(_)|Refused::Partition(_))=>20,
        PageRefusal::DifferentRows=>21,
        PageRefusal::Writer(_)=>22,
        PageRefusal::Store(why)=>crate::failure(why),
    }
}
fn port(why:PageRefusal)->OriginRefusal{
    match (ffi::pw_page_error(error(&why),false).unwrap(),why) {
        (1,PageRefusal::Writer(Refused::Origin(e)|Refused::Partition(e)))=>e,
        (2,_)=>OriginRefusal::RecoveryRequired,
        (5,_)=>OriginRefusal::Store(exact_collection_api::origin::StoreWhy::ReopenStore),
        _=>unreachable!()
    }
}
