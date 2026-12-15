#[cfg(test)]
impl<'a,D:StoreDirectory,C> Writer<'a,D,C>{
    fn snap(&self)->[u64;10] {
        let open=self.open.is_some() as u64;
        let writing=if self.replace.is_some(){4}else if self.edit.is_some(){2}else{0};
        let reading=if self.read.is_some(){3}else{0};
        [open,writing,reading,self.opened as u64,self.served.is_some() as u64,
         self.edit.as_ref().is_some_and(|p|p.passed) as u64,
         self.edit.as_ref().and_then(|p|p.tending).map_or(0,|x|x as u64+1),
         self.replace.as_ref().is_some_and(|p|p.1) as u64,
         self.engine.is_some() as u64,self.unanswered() as u64]
    }
    pub fn post(&mut self, work:Posted<C>)->Result<Option<Answer<C>>,NotPosted<C>>{
        let Posted::Origin(w)=&work;
        let tag=w.op.kind() as u64;
        let limit=match &w.op{CollectionOp::Read{limit,..}=>*limit as u64,_=>0};
        let mut row=self.snap().to_vec();
        let reply=self.original_post(work);
        if self.seed==tests::Seed::None {
            let code=match &reply {
                Ok(None)=>0,Ok(Some(_))=>1,Err(e)=>match e.why {
                    Refused::Full=>2,Refused::ReadLimit(_)=>6,Refused::MigrationRequired=>7,_=>unreachable!()
                }
            };
            row.extend([tag,limit,code]);
            row.extend(self.snap());
            record("post",&row);
        }
        reply
    }
    pub fn step(&mut self)->Step<C>{
        let reply=self.original_step();
        if self.seed==tests::Seed::None && self.served.as_ref().is_none_or(|p|p.seed==tests::Seed::None) {
            let (step,kind)=match &reply{
                Step::Answered(Answer::Origin{reply,..})=>(0,reply.kind() as u64),
                Step::Ran=>(1,5),Step::Owed=>(2,5),Step::Waiting=>(3,5),Step::Idle=>(4,5),
            };
            record("step",&row);
        }
        reply
    }
}

#[test]
fn all_kinds(){
    use exact_collection_door::{OperationId,OriginHead};
    use exact_collection_api::Cut;
    for limit in [0,1,255,256,257,usize::MAX]{
        let ops=[CollectionOp::Open{app_id:String::new(),name:String::new()},
        CollectionOp::Edit(Edit{collection:1,op:OperationId{epoch:1,counter:1},expected_head:OriginHead::default(),writes:vec![]}),
        CollectionOp::Read{from:Cut::Low,limit},
        CollectionOp::Replace{rows:vec![]},CollectionOp::CommitPage(Box::new(paged::PageCommit{
            load_id:None,page:1,final_page:true,rows:vec![],next_token:None}))];
        for op in ops{
            let tag=op.kind();
            let rc=match SlotKind::collection(&op){
                Ok(k)=>k as u64,Err(Refused::ReadLimit(_))=>6,Err(Refused::MigrationRequired)=>7,_=>unreachable!()
            };
            record("admit",&[tag as u64,limit as u64,rc,SlotKind::from(tag) as u64]);
        }
    }
}
impl<'a,D:StoreDirectory,C> Writer<'a,D,C>{
    fn full(&self)->Vec<u64>{
        let mut v=self.snap().to_vec();
        let data=self.served.as_ref().map(|p|p.snapshot()).unwrap_or_default();
        v.extend(data);
        v
    }
}

#[test]
fn flat_replace_contract() {
    use tests::{Dir,Lite,directory,envelope,partition,NOTES};
    let (_root,path)=directory();
    let mut writer=Writer::launch(Dir::<Lite>::default(),&path,partition(&envelope(NOTES))).unwrap();
    let op=CollectionOp::Replace{rows:vec![]};
    writer.post(Posted::Origin(CollectionWork{capability:(),op})).unwrap();
    let trapped=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||writer.step())).is_err();
    record("misuse",&[3,trapped as u64]);
}

#[test]
fn messages() {
    for n in [0,1,257,u32::MAX as usize,usize::MAX] {
        for (code,message) in [
            (1,Refused::ReadLimit(n).to_string()),
            (2,Refused::Full.to_string()),
            (3,Refused::Ended.to_string()),
            (4,Refused::MigrationRequired.to_string()),
            (5,Refused::SourceMigrationRequired(n as u32).to_string()),
            (6,Refused::NotServed.to_string()),
            (7,paged::PageRefusal::DifferentRows.to_string())
        ] {
            let arg=match code{1=>n as u64,5=>n as u32 as u64,_=>0};
            let mut row=vec![code,arg,message.len() as u64];
            row.extend(message.bytes().map(u64::from));
            row.resize(163,0);
            record("message",&row);
        }
    }
}
