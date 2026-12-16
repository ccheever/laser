from .bridges import replace,change
from pathlib import Path

def install(d):
    f=d/'door.rs'
    replace(f,'pub(crate) attempts: u64,','pub(crate) login_state: [u64;5],')
    replace(f,'attempts: 0,','login_state: [0;5],')
    change(f,'        let opened =\n            CollectionPlan::decode_with_account', '        let verified = controller.committed();', Path(__file__).with_name('startup.inc').read_text())
    change(f,'    pub fn phase(&self)', '    /// The account key whose','''
    fn stage_tag(&self)->u32 {
        match self.stage {
            Stage::Outside(..)=>0,Stage::Starting(..)=>1,Stage::Inside(..)=>2,
            Stage::Closing(_)=>3,Stage::Failed=>4,Stage::Retrying(_)=>5,
        }
    }
    fn outstanding(&self)->u64 {
        if let Stage::Inside(started,_)=&self.stage {u64::try_from(started.outstanding).unwrap()} else {0}
    }
    pub fn phase(&self)->Phase {
        match ad_bindings::ad_phase(self.stage_tag()).unwrap() {
            0=>Phase::Outside,1=>Phase::Starting,2=>Phase::Inside,3=>Phase::Closing,4=>Phase::Failed,
            _=>unreachable!()
        }
    }
''')
    replace(f,'pub fn partition(&self) -> Option<&str> {','''pub fn partition(&self) -> Option<&str> {
        if !ad_bindings::ad_partition(self.stage_tag()).unwrap(){return None}''')
    change(f,'    pub fn settled(', '\n    }','''    pub fn settled(&self)->bool {
        ad_bindings::ad_settled(self.stage_tag(),self.outstanding(),self.contended,self.refresh.waiting()).unwrap()''')
    change(f,'    pub fn read_landed(', '\n    }','''    pub fn read_landed(&self)->bool {
        ad_bindings::ad_landed(self.stage_tag(),self.outstanding()).unwrap()''')
    change(f,'    pub fn pump(', '\n    }','''    pub fn pump(&mut self) {
        let mut last=0;
        let mut replies=Vec::new().into_iter();
        let mut answered=false;
        loop {
            let due=last==4 && self.retry.is_some_and(|at|Instant::now()>=at);
            last=ad_bindings::ad_pump(last,self.stage_tag(),self.contended,replies.len()!=0,due,answered).unwrap();
            match last {
                0=>break,
                1=>self.follow(),
                2=>replies=std::mem::take(&mut self.replies).into_iter(),
                3=>{let (c,r)=replies.next().unwrap();self.hand_reply(&c,r);},
                4=>{self.replies.extend(replies.by_ref());self.land_held();},
                5=>{self.retry=None;if let Stage::Retrying(_)=self.stage{self.stage=self.enter();}},
                6|11|13=>self.advance(),
                7=>self.collect_work(),
                8=>answered=self.answer_calls(),
                9=>if let Stage::Inside(s,_)=&mut self.stage{s.pump();},
                10=>if let Stage::Outside(e,_)=&mut self.stage{refuse_outside(e)},
                12=>self.advance_refresh(),
                _=>unreachable!(),
            }
        }''')
    change(f,'        let mut calls = std::mem::take(&mut self.calls);','\n    }',
           '        select_current(std::mem::take(&mut self.calls),generation,|c|c.capability.generation)')
    with f.open('a') as output:
        output.write('\n'+Path(__file__).with_name('filter.inc').read_text())
    replace(f,'match (held, reply) {','match ad_bindings::ad_deliver(held.is_ok(),held==Err(Unheld::Busy),reply.is_some()).unwrap() {')
    replace(f,'(Ok(()), _) => {','1 => {')
    replace(f,'(Err(Unheld::Busy), Some(reply)) => {','2 => {let reply=reply.unwrap();')
    change(f,'        capability.door == self.id','\n    }','''
        ad_bindings::ad_live((self.id>>64) as u64,self.id as u64,self.generation(),self.controller.snapshot().generation,
            self.verified,self.opened,(capability.door>>64) as u64,capability.door as u64,capability.generation,capability.login).unwrap()''')
    replace(f,'!self.contended && (moved != Ok(false) || self.opened != self.verified)','ad_bindings::ad_follow(self.contended,moved==Ok(false),self.verified,self.opened).unwrap()')
    replace(f,'match call.source.as_str() {','match ad_bindings::ad_source(call.source.as_bytes()).unwrap() {')
    for n,source in enumerate(['exactAccount','exactSignIn','exactSignOut'],1):
        replace(f,'"'+source+'" =>',str(n)+' =>')
    change(f,'        let wanted = (snapshot.state','\n    }','''
        let state=crate::account::tag(snapshot.state);
        let (previous,refused,login,key,prior)=match &self.stage {
            Stage::Outside(_,under)=>(crate::account::tag(under.state),under.refused,under.login,"",under.error.as_str()),
            Stage::Inside(_,key)|Stage::Starting(_,key)|Stage::Retrying(key)=>(0,false,self.login,key.as_str(),""),
            _=>(0,false,0,"",""),
        };
        ad_bindings::ad_moving(self.stage_tag(),state,previous,refused,snapshot.generation,login,self.opened,self.verified,
            key.as_bytes(),snapshot.account_key.as_bytes(),snapshot.error.as_bytes(),prior.as_bytes()).unwrap()''')
    replace(f,'let own = busy && self.released.as_deref() == Some(key.as_str());','''let next=ad_bindings::ad_refused(busy,self.released.is_some(),key.as_bytes(),
            self.released.as_deref().unwrap_or_default().as_bytes(),self.retries).unwrap();''')
    replace(f,'if own && self.retries < RETRIES {','if next>0 {')
    replace(f,'self.retries += 1;','self.retries=u32::try_from(next).unwrap();')
    replace(f,'if own {','if next<0 {')
    change(f,'const RETRY: Duration','const RETRIES: u32 = 100;', 'fn retry_delay()->Duration { Duration::from_millis(ad_bindings::ad_retry_ms().unwrap()) }')
    f.write_text(f.read_text().replace('const RETRIES: u32 = 100;','').replace(' + RETRY',' + retry_delay()'))
    change(f,'/// Maximum size of an account-scoped','#[cfg(test)]',Path(__file__).with_name('kept.inc').read_text())
    change(f,'    pub fn deadline(&self)', '\n    }','''    pub fn deadline(&self)->Option<Instant>{
        let busy=self.contended.then(||Instant::now()+retry_delay());
        let refresh=if self.contended {None}else{self.refresh.deadline()};
        let bound=match &self.stage{Stage::Starting(s,_)=>Some(s.deadline()),_=>None};
        let choose=|bound_first|ad_bindings::ad_deadline(self.contended,self.retry.is_some(),refresh.is_some(),
            refresh<self.retry,bound.is_some(),bound_first).unwrap();
        let times=[None,busy,self.retry,refresh,bound];
        let candidate=times[choose(false) as usize];
        times[choose(bound<candidate) as usize]
    ''')
    replace(f,'if snapshot.state == AccountState::SignedIn {','if ad_bindings::ad_enter(crate::account::tag(snapshot.state)).unwrap() {')
    change(f,'        self.stage = match std::mem::replace(&mut self.stage, Stage::Failed)', '        self.advance();','''
        let action=ad_bindings::ad_leave(self.stage_tag()).unwrap();
        let old=std::mem::replace(&mut self.stage,Stage::Failed);
        self.stage=match (action,old) {
            (1,Stage::Inside(started,key))=>{
                self.released=Some(key);
                let wake=self.wake.clone();
                Stage::Closing(started.begin_close(move||wake()))
            }
            (2,closing)=>closing,
            (3,Stage::Starting(_,key)|Stage::Retrying(key))=>{
                self.released=Some(key);
                self.retry=None;
                self.enter()
            }
            (4,_)=>{self.retry=None;self.enter()}
            _=>unreachable!()
        };''')
    change(f,'    fn advance(&mut self)', '\n    }','''    fn advance(&mut self) {
        loop {
            let tag=self.stage_tag();
            let action=ad_bindings::ad_advance(tag,0).unwrap();
            if action==0 {return}
            let old=std::mem::replace(&mut self.stage,Stage::Failed);
            self.stage=match (action,old) {
                (1,Stage::Starting(starting,key))=>{
                    let step=starting.pump();
                    let code=match &step {Progress::Waiting(_)=>1,Progress::Ready(_)=>2,Progress::Refused(_)=>3};
                    match (ad_bindings::ad_advance(tag,code).unwrap(),step) {
                        (0,Progress::Waiting(s))=>Stage::Starting(s,key),
                        (3,Progress::Ready(s))=>self.inside(s,key),
                        (4,Progress::Refused(why))=>self.refused(why,key),
                        _=>unreachable!()
                    }
                }
                (2,Stage::Closing(c))=>{
                    let step=c.pump();
                    let code=match &step {CloseProgress::Closing(_)=>1,CloseProgress::Closed(_)=>2};
                    match (ad_bindings::ad_advance(tag,code).unwrap(),step) {
                        (0,CloseProgress::Closing(c))=>Stage::Closing(c),
                        (5,CloseProgress::Closed(ended))=>{
                            self.released=None;
                            self.ended=Some(ended);
                            self.stage=self.enter();
                            continue;
                        }
                        _=>unreachable!()
                    }
                }
                _=>unreachable!()
            };
            return
        }''')

    # The login, revisions and contention bit share one K record. DoorCapability
    # retains its own publicly borrowed login field.
    change(f,"    /// The committed login generation the shown engine opened under.", "    /// The last read of the record", "    pub(crate) stamp: ad_bindings::AdRevision,")
    replace(f,'let verified = controller.committed();','''let mut stamp=ad_bindings::AdRevision::default();
        assert_eq!(ad_bindings::ad_observe(&mut stamp,0,controller.committed(),true,false).unwrap(),1);''')
    replace(f,'            verified,\n            opened: verified,','            stamp,')
    replace(f,'            login: 0,','')
    change(f,'        self.contended = moved ==', '        moved\n','''        let result=ad_bindings::ad_observe(&mut self.stamp,1,self.controller.committed(),
            moved.is_ok(),moved==Err(AuthError::StorageBusy)).unwrap();
        assert_ne!(result,0);''')
    replace(f,'(self.login, self.opened) = (snapshot.generation, self.verified);',
        'assert_eq!(ad_bindings::ad_observe(&mut self.stamp,2,snapshot.generation,true,false).unwrap(),1);')
    code=f.read_text()
    at=code.index('impl<\'a, B: LeasedBackend')
    import re
    code=code[:at]+re.sub(r'\bself\.login\b','self.stamp.login',code[at:])
    f.write_text(code.replace('self.verified','self.stamp.verified').replace('self.opened','self.stamp.opened'))
    replace(f,'if self.contended {\n            return Vec::new();','if !ad_bindings::ad_drain(self.contended,self.calls.len().try_into().unwrap()).unwrap() {\n            return Vec::new();')
    replace(f,'if self.contended {\n            self.replies.push','if ad_bindings::ad_reply(0,self.contended,false).unwrap()==1 {\n            self.replies.push')
    replace(f,'if !self.is_live(capability) {','if ad_bindings::ad_reply(2,self.is_live(capability),false).unwrap()!=4 {')
    replace(f,'if capability.credentialed =>','if ad_bindings::ad_reply(1,capability.credentialed,true).unwrap()==3 =>')
    replace(f,'if verdict == Verdict::Accepted {','if ad_bindings::ad_reply(3,verdict==Verdict::Accepted,false).unwrap()==5 {')
    replace(f,'if let (Some(bytes), Stage::Inside(_, key)) = (kept_bytes, &self.stage) {','''if ad_bindings::ad_reply(4,kept_bytes.is_some(),self.stage_tag()==2).unwrap()==6 {
                    let Stage::Inside(_,key)=&self.stage else {unreachable!()};
                    let bytes=kept_bytes.unwrap();''')
    replace(f,'if let Some(resend) = &capability.resend {','if ad_bindings::ad_reply(5,capability.resend.is_some(),false).unwrap()==7 {let resend=capability.resend.as_ref().unwrap();')
    replace(f,'if self.generation() == generation {','if ad_bindings::ad_reply(6,self.generation()==generation,false).unwrap()==8 {')
    change(f,'        let answered = !calls.is_empty();','            match ad_bindings::ad_source','''        let total=calls.len().try_into().unwrap();
        let mut calls=calls.into_iter();
        let mut cursor=[0];
        loop {
            match ad_bindings::ad_calls(&mut cursor,total,generation,self.generation()).unwrap(){
                1=>return false,2=>return true,3=>(),_=>unreachable!()
            }
            let call=calls.next().unwrap();''')
    replace(f,'        answered\n    }','    }')
    change(f,'        let moving = self.moving();','    fn reply(','''        self.transition(Some((source,call,outcome)),self.moving());
    }
    fn transition(&mut self,answer:Option<(&str,&Capability,&AuthOutcome)>,moving:bool) {
        let mut last=0;
        loop {
            last=ad_bindings::ad_retirement(last,answer.is_some(),moving).unwrap();
            match last {
                0=>return,
                1=>{self.live.fetch_add(1,SeqCst);},
                2=>self.refresh.detach(),
                3=>{
                    let (source,call,outcome)=answer.unwrap();
                    let reply=self.reply(source,|p,t|account::outcome_value(p,t,outcome));
                    self.hand(call,reply);
                }
                4=>self.leave(),
                _=>unreachable!()
            }
        }
    }
''')
    change(f,'        let row = self\n            .plan','        let failure = |message|','''        let mut names=Vec::new();
        for row in &self.plan.sources {
            let name=self.plan.str(row.name);
            names.extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
            names.extend_from_slice(name.as_bytes());
        }
        let mut reason=vec![0;source.len()+32];
        let row=ad_bindings::ad_lookup(&names,source.as_bytes(),&mut reason).unwrap();
        let value=match row {
            0=>unreachable!("invalid source packet"),
            n if n<0=>{reason.truncate(usize::try_from(-n).unwrap());Err(String::from_utf8(reason).unwrap())},
            n=>value(&self.plan,self.plan.sources[usize::try_from(n).unwrap()-1].ty)
        };''')
    change(f,'    fn retire(&mut self)', '\n    }','''    fn retire(&mut self) {
        self.transition(None,true);''')
    change(f,'        if work.is_empty() {','        for work in work {','''        match ad_bindings::ad_collection(0,!work.is_empty()).unwrap() {
            0=>return,
            1=>(),
            _=>unreachable!("invalid collection request"),
        }''')
    change(f,'            let reply = match work.op {','            Collections::deliver_collection','''            let op=match &work.op {
                CollectionOp::Open{..}=>1, CollectionOp::Replace{..}=>2,
                CollectionOp::CommitPage(_)=>3, CollectionOp::Read{..}=>4, CollectionOp::Edit(_)=>5,
            };
            let reply=match ad_bindings::ad_collection(op,true).unwrap() {
                2=>continue,
                3=>CollectionReply::Replaced(Err(ReplaceRefusal::Port(recover))),
                4=>CollectionReply::Paged(Box::new(Err(exact_collection_door::PageRefused::Replace(ReplaceRefusal::Port(recover))))),
                5=>CollectionReply::Read(Err(OriginRefusal::Store(StoreWhy::RetryWhenAvailable))),
                6=>{
                    let CollectionOp::Edit(edit)=work.op else {unreachable!()};
                    CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused{op:edit.op,why:recover}))
                }
                _=>unreachable!()
            };''')
    change(f,'        let fence = self.fence();\n        let mut started', '\n    }','''        let mut raw=Some(started);
        let mut installed=None;
        let mut kept=Vec::new();
        let mut reason=None;
        let mut last=0;
        loop {
            last=ad_bindings::ad_install(last,true,reason.is_some()).unwrap();
            match last {
                7=>{
                    let fence=self.fence();
                    installed=Some(raw.take().unwrap().with_door(move|writer|Fenced::new(writer,fence)));
                }
                8=>kept=read_account_kept(&self.config.base,&key),
                9=>reason=installed.as_mut().unwrap().engine.0.open_kept_for_account(&self.config.url,&key,&kept).err(),
                10=>self.failure=Some(format!("{:?}",reason.take().unwrap())),
                11=>installed.as_mut().unwrap().post_released(),
                12=>{
                    (self.retries,self.refused,self.released)=(0,None,None);
                    return Stage::Inside(Box::new(installed.unwrap()),key)
                }
                _=>unreachable!()
            }
        }''')
    change(f,'        let opened = self.decode().map_err', '\n    }','''        let (mut plan,mut selected,mut engine)=(None,None,None);
        let mut failure=None;
        let mut last=0;
        loop {
            last=ad_bindings::ad_install(last,false,failure.is_some()).unwrap();
            match last {
                1=>match self.decode(){Ok(p)=>plan=Some(p),Err(e)=>failure=Some(e.to_string())},
                2=>{
                    let p=plan.take().unwrap();
                    match CollectionLinks::for_admitted_plan(&p).select(p) {
                        Ok(s)=>selected=Some(s),Err(e)=>failure=Some(e),
                    }
                }
                3=>{
                    let s=selected.take().unwrap();
                    let app_id=s.plan().plan().app_id.clone();
                    match (self.opener)(s,Launched{app_id,epoch:0}){
                        Ok(e)=>engine=Some(e),Err(e)=>failure=Some(e),
                    }
                }
                4=>failure=engine.as_mut().unwrap().open(&self.config.url).err().map(|e|format!("{e:?}")),
                5=>return Stage::Outside(Box::new(engine.unwrap()),under),
                6=>{self.failure=failure;return Stage::Failed}
                _=>unreachable!()
            }
        }''')
    replace(f,'if let Stage::Outside(_, under) = &mut self.stage {','''if ad_bindings::ad_stage_action(1,self.stage_tag(),false,false).unwrap()==3 {
            let Stage::Outside(_,under)=&mut self.stage else{unreachable!()};''')
    replace(f,'if outcome.is_ok() {','if ad_bindings::ad_stage_action(2,self.stage_tag(),outcome.is_ok(),false).unwrap()==4 {')
    replace(f,'if let Stage::Retrying(_)=self.stage{','if ad_bindings::ad_stage_action(4,self.stage_tag(),false,false).unwrap()==6 {')
    change(f,'        if let (Stage::Outside(_, under), Some(refused))', '        snapshot\n','''        let shown=matches!(&self.stage,Stage::Outside(_,under) if under.refused);
        if ad_bindings::ad_stage_action(3,self.stage_tag(),shown,self.refused.is_some()).unwrap()==5 {
            snapshot.error=self.refused.as_ref().unwrap().message();
        }''')
    change(f,'    match stage {\n        Stage::Outside(engine', '\n}', '''    let tag=match stage {Stage::Outside(..)=>0,Stage::Inside(..)=>2,_=>4};
    match (ad_bindings::ad_stage_action(0,tag,false,false).unwrap(),stage) {
        (1,Stage::Outside(e,_))=>Some(e),
        (2,Stage::Inside(started,_))=>Some(&mut started.engine.0),
        (0,_)=>None,_=>unreachable!()
    }''')
    change(f,'        let account = AccountDirectory::new(&self.config.base', '\n    }','''        let (mut account,mut plan,mut links,mut partition)=(None,None,None,None);
        let mut failure=None;
        let mut last=0;
        loop {
            last=ad_bindings::ad_partition_start(last,failure.is_some()).unwrap();
            match last {
                1=>match AccountDirectory::new(&self.config.base,&snapshot.account_key){
                    Ok(a)=>account=Some(a),Err(why)=>failure=Some(why.into()),
                }
                2=>match self.decode(){
                    Ok(p)=>plan=Some(p),
                    Err(e)=>failure=Some(StartRefused{
                        name:self.name.clone(),path:account.as_ref().unwrap().path().into(),
                        why:Why::Envelope(e.to_string()),
                    }),
                }
                3=>partition=Some(account_collection_partition(&plan.as_ref().unwrap().plan().app_id,
                    &snapshot.issuer,&snapshot.subject,&self.name)),
                4=>{
                    let p=plan.as_ref().unwrap();
                    links=Some(ProductLinks{collection:CollectionLinks::for_admitted_plan(p),
                        writer:p.projected_order().and(ProjectedOrigin::LINKS)});
                }
                5=>{
                    let (opener,wake)=(self.opener.clone(),self.wake.clone());
                    let (directories,fence)=(self.directories.clone(),self.fence());
                    return exact_origin_start::start_account(plan.unwrap(),links.unwrap(),account.unwrap(),
                        move|| FencedDirectory::new(directories(partition.unwrap()),fence),
                        descriptor,self.config.silent,move||wake(),
                        move|launched,selection|opener(selection,launched).map(Engine));
                }
                6=>return Err(failure.unwrap()),
                _=>unreachable!()
            }
        }''')

    replace(f,'    pub(crate) contended: bool,','')
    replace(f,'            contended: false,','')
    f.write_text(f.read_text().replace('self.contended = true;', 'assert_eq!(ad_bindings::ad_observe(&mut self.stamp,1,0,false,true).unwrap(),2);').replace('self.contended','self.stamp.busy'))
