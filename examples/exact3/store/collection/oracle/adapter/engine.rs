use col_boundary as k;

fn admit_schema(schema: &Descriptor<'_>, local: bool) -> Result<(), DescriptorError> {
    let words = storage::catalog(schema.collections, schema.sources);
    let mut h=vec![0;128+8*words.len()];
    match k::col_engine_schema(&words,local,&mut h).unwrap() {
        0=>Ok(()),
        _=>Err(served_page::descriptor_error(&h))
    }
}
fn gate(uncertain: bool,origin:bool,mode:u32,empty:bool,bound:Option<u32>,actual:u32)->Result<bool,Refusal>{
    match k::col_engine_gate(uncertain,origin,mode,empty,bound.is_some(),bound.unwrap_or_default(),actual).unwrap(){
        0=>Ok(true),1=>Ok(false),2=>Err(Refusal::LostAuthority),3=>Err(Refusal::WrongCollection),4=>Err(Refusal::WrongSource),_=>unreachable!()
    }
}
fn store_mode(action:u32)->exact_store_api::Durability{
    match action {
        1=>exact_store_api::Durability::Strict,
        2=>exact_store_api::Durability::Relaxed,
        _=>unreachable!()
    }
}
impl<'a,S:Store> Engine<'a,S>{
    fn uncertain(&self)->bool{self.flags.get()&4!=0}
    fn durable(&self)->bool{self.flags.get()&1!=0}
    fn update(&self,reply:u32,maintenance:bool){
        self.flags.set(k::col_partition(self.flags.get(),reply,maintenance).unwrap())
    }
    fn find(&self,mode:u32,id:u32,why:Refusal)->Result<[u32;2],Refusal>{
        let mut pair=[0;2];
        k::col_engine_find(&self.catalog,self.origin.is_some(),mode,id,&mut pair).unwrap().then_some(pair).ok_or(why)
    }
    fn flat_read(&self,id:CollectionId)->Result<&exact_collection_api::Collection<'_>,Refusal>{
        gate(self.uncertain.get(),self.origin.is_some(),1,false,None,0)?;
        let pair=self.find(1,id,Refusal::WrongCollection)?;
        Ok(&self.schema.collections[pair[0]as usize])
    }
    fn work(&mut self,drain:bool)->Result<bool,Refusal>{
        let mut completion=None;
        loop {
            match k::col_engine_work(drain,self.maintenance_owed(),completion.is_some(),completion.unwrap_or_default()).unwrap(){
                1=>{let reply=self.store.maintain().map_err(store_refusal);completion=Some(self.fence(reply)?);}
                action=>{self.update(action,true);return Ok(self.maintenance_owed())}
            }
        }
    }
    fn event(&mut self,kind:u32,grant:Option<u64>){
        let flags=k::col_engine_event(kind,self.durable(),self.maintenance_owed(),false).unwrap();
        self.update(flags,false);
        if flags&8!=0 {self.tickets.get_mut().clear()}
        if let Some(id)=grant {self.tickets.get_mut().end(id)}
        if flags&16!=0 {self.window.end(grant)}
        if flags&32!=0 {self.view_notice(ViewNotice::Tickets)}
    }
}
// body read
let mut jobs=None;
let mut layout=None;
let mut step=0;
loop {
    step=k::col_engine_open(step,false).unwrap();
    match step{
        1=>served_page::check_flat_sources(schema,store)?,
        2=>jobs=Some(reclaim::load(schema,store).map_err(|(id,error)|DescriptorError::OpenStore(id,error))?),
        3=>{layout=layout::prepare::<ALLOW_LOCAL>(schema,store)?;break}
        _=>unreachable!()
    }
}
Ok(Self{schema,jobs:jobs.unwrap(),layout})
// body attach
if k::col_engine_open(3,self.layout.is_some()).unwrap()==4 {
    let (id,batch)=self.layout.unwrap();
    store.commit(&batch,exact_store_api::Durability::Strict).map_err(|e|DescriptorError::OpenStore(id,store_refusal(e)))?;
}
Ok(Engine::from_store(self.schema,store,self.jobs,None))
// body from_store
let words=storage::catalog(schema.collections,schema.sources);
let mut catalog=vec![0;64+4*words.len()];
assert!(k::col_engine_index(&words,&mut catalog).unwrap());
let flags=k::col_engine_event(0,store.opened_durable(),false,false).unwrap();
Self{schema,catalog,store,jobs,tickets:RefCell::default(),reclaim_steps:0,flags:Cell::new(flags),window:Default::default(),origin}
// body check_batch
gate(self.engine.uncertain.get(),false,0,false,Some(self.source),input.source).map(drop)
// body check_read
gate(self.engine.uncertain.get(),false,0,false,None,0)?;
self.engine.check_source(self.source)
// body collection_source
let pair=self.find(2,id,Refusal::WrongCollection)?;
Ok((&self.schema.collections[pair[0]as usize],pair[1]))
// body check_source
self.find(0,source,Refusal::WrongSource).map(drop)
// body fence
let flags=k::col_engine_event(1,self.durable(),self.maintenance_owed(),matches!(result,Err(Refusal::HostFailure))).unwrap();
self.update(flags,false);
if flags&8!=0{self.tickets.borrow_mut().clear()}
result
// body end_grant
self.event(3,Some(grant))
// body lose_reply
self.event(2,None)
// body delivery_head
gate(self.uncertain.get(),false,0,false,None,0)?;
self.check_source(source)?;
self.head(source)
// body maintain
gate(self.uncertain.get(),false,0,false,None,0)?;
self.work(false)
// body drain_store
self.work(true).map(drop)
// body lookup_record
let mark=storage::marker(collection);
let record=match k::col_engine_record(mark.is_some(),false,false,0,0).unwrap(){
    1=>read_primary(collection,key,self.store.get(key).map_err(store_refusal)?)?,
    2=>{let values=(mark.unwrap().rows)(collection,&[key],&self.store)?;storage::read_row(collection,key,&mut values.into_iter())?},
    _=>unreachable!()
};
let live=record.as_ref().map(|r|coverage::at_row(&self.store,&self.jobs,collection,&r.position)).transpose()?;
let action=k::col_engine_record(mark.is_some(),true,record.is_some(),live.unwrap_or_default(),record.as_ref().map_or(0,|r|r.generation)).unwrap();
Ok(record.filter(|_|action==3))
// body packet_fits
let result=self.fence(prepared);
let size=match &result{Err(Refusal::OversizeBatch(s))=>Some(s.limit),_=>None};
match k::col_engine_packet(result.is_ok(),size.is_some(),size.unwrap_or_default(),limit as u64).unwrap(){
    1=>Ok(true),2=>Ok(false),_=>Err(result.err().unwrap())
}
// body prepare_mixed
self.check_batch(input)?;
let engine=&self.engine;
engine.prepare(self.grant,input,limit,!local.is_empty(),|writes|{
    let mut step=0;
    loop{
        step=k::col_engine_extra(step,!local.is_empty()).unwrap();
        match step{
            0=>return Ok(()),
            1=>writes.source_records(self.source,records)?,
            2=>writes.local_points(engine.schema,&engine.store,&engine.jobs,local)?,
            _=>unreachable!()
        }
    }
})
// body commit_marks
let mut edits=Some(tickets);
let mut staged=Some(jobs);
for step in 0.. {
    match k::col_engine_publish(0,step,durability==exact_store_api::Durability::Strict,false).unwrap(){
        a @ (1|2)=>self.commit(batch,store_mode(a))?,
        3=>edits.take().unwrap().publish(self.tickets.get_mut()),
        4=>self.jobs.merge(staged.take().unwrap()),
        5=>return Ok(()),
        _=>unreachable!()
    }
}
unreachable!()
// body repeated_head
let head=self.engine.delivery_head(source)?;
Ok(k::col_engine_repeat(seq,head).unwrap().then_some(head))
// body stage
let mut writes=point::Writes::new(limit);
let mut extra=Some(stage_extra);
let mut step=0;
let mut prior=None;
let (expected,next)=match &input.state{
    SourceState::Keep=>(&[][..],None),
    SourceState::Advance(Advance{expected,next})=>(expected.as_slice(),Some(next))
};
let tickets=self.tickets.borrow();
let mut stage=None;
loop {
    step=k::col_engine_stage(step,next.is_some(),prior.as_deref().unwrap_or_default(),expected).unwrap();
    match step {
        1=>writes.put(head_key(input.source),successor.to_be_bytes().into())?,
        2=>prior=self.store.get(&state_key(input.source)).map_err(store_refusal)?,
        3=>{let bytes=next.unwrap();writes.payload(bytes.len())?;writes.put(state_key(input.source),bytes.clone())?;}
        4=>{
            #[cfg(debug_assertions)]
            tickets.visits.set((0,0));
            stage=Some(pages::Apply::stage(self.schema,&self.store,&self.jobs,&tickets,grant,input,&mut writes)?);
        }
        5=>extra.take().unwrap()(&mut writes)?,
        6=>break,
        7=>return Err(Refusal::StatePrecondition),
        _=>unreachable!()
    }
}
let staged=stage.unwrap();
// body resume_value
let head=records.first().and_then(Option::as_deref);
let state=records.get(1).and_then(Option::as_deref);
let mut number=[0];
if !k::col_engine_resume(u32::try_from(records.len()).map_err(|_|Refusal::DamagedStore)?,head.is_some(),state.is_some(),head.unwrap_or_default(),&mut number).unwrap(){
    return Err(Refusal::DamagedStore)
}
Ok(Resume{head:number[0],tokens:records.into_iter().nth(1).unwrap().unwrap_or_default(),durable:self.durable()})
