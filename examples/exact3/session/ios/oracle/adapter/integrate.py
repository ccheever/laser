"""Create the test overlay. Replace methods in the scratch crate only."""
from pathlib import Path
import os,re,shutil
here=Path(__file__).parent

def patch(s,name,body,after=''):
    start=s.index("fn "+name,s.index(after))
    indent=re.match(" *",s[s.rfind("\n",0,start)+1:])[0]
    begin=s.index("{",start)+1
    end=s.index("\n"+indent+"}",begin)
    return s[:begin]+"\n"+body+s[end:]

def once(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)

def pool(s):
    for m in re.finditer(r"^fn (\w+)[^{]*\{(.*?)^\}",(here/"pool.rs").read_text(),re.S|re.M):
        s=patch(s,m[1]+"(" if m[1]!="wait_for_slot" else m[1]+"<",m[2])
    s=s[:s.index("            let mut free = Vec::new();")]+(here/"reserve.rs").read_text()+s[s.index("            let stamp = SystemTime"):]
    s=once(s,"Err(error) if !created => return Err(error.into()),","")
    s=once(s,"let cleanup = || {","""let decision=crate::k::ios_boot_failure(created,retry,retryable).unwrap();
                    if decision==0 { return Err(error.into()) }
                    let cleanup = || {""")
    s=once(s,"if retry || !retryable {","if decision==1 {")
    a=s.index("            if !live || Self::expired")
    b=s.index("                    if let Err(error)",a)
    s=s[:a]+"""            let claimed=leases.iter().any(|l| l.resource==row.resource() && l.alive);
            if crate::k::ios_reap(live,claimed,row.idle,now).unwrap() {
"""+s[b:].replace("                }\n            }\n        }\n        if errors","            }\n        }\n        if errors",1)
    s=once(s,"if row.disposable && row.id.is_empty() {","if crate::k::ios_authority(row.id.is_empty(),row.disposable,true,true,true).unwrap()==0 {")
    s=once(s,'if found.is_some_and(|(_, d)| d["name"] != row.name) || !row.name.starts_with(PREFIX) {',
           'if crate::k::ios_authority(row.id.is_empty(),row.disposable,row.name.starts_with(PREFIX),found.is_some(),found.is_some_and(|(_,d)|d["name"]==row.name)).unwrap()==2 {')
    a=s.index("        if self.row.app.as_ref()")
    b=s.index("                return Err(",a)
    s=s[:a]+"""        let known=self.row.app.as_ref()==Some(&product.identifier)
            || self.row.alternate.as_ref()==Some(&product.identifier);
        let action=crate::k::ios_install(false,self.row.app.is_some(),self.row.alternate.is_some(),known).unwrap();
        if action!=0 {
            if action==2 {
"""+s[b:]
    s=once(s,"if self.row.app.is_some() && self.row.alternate.is_some() {",
           "let action=crate::k::ios_install(true,self.row.app.is_some(),self.row.alternate.is_some(),false).unwrap();\n        if action==2 {")
    s=once(s,"let slot = if self.row.app.is_none() {","let slot = if action==3 {")
    s+=(here/"row.rs").read_text()
    a=s.index("                let row: Row = serde_json::from_slice")
    b=s.index("                if !row.name.starts_with",a)
    s=s[:a]+"""                let row=decode_ownership(&fs::read(&path).map_err(|e|e.to_string())?)?;
"""+s[b:]
    return s

def install(tree,crate):
    src=crate/"src"
    assert src.resolve()!=(tree/"session/ios/src").resolve()
    for file in ("pool","lib","carrier","edit","replay","design","main"):
        s=(tree/f"session/ios/src/{file}.rs").read_text()
        if file=="pool":
            # The canvas integration target includes pool.rs directly,
            # outside the library's module tree. Keep the ABI local.
            s=processes(pool(s)).replace("crate::k::","ios_pool_abi::")
            s+='\n#[allow(unsafe_code,dead_code)]\nmod ios_pool_abi { include!(env!("IOS_ABI")); }\n'
        if file=="carrier": s=carrier(s)
        if file=="replay": s=replay(s)
        if file=="edit": s=edit(s)
        if file=="main":
            s=patch(s,"main(", '    match exact_session_ios::leases_main(){Ok(text)=>println!("{text}"),Err(e)=>{eprintln!("{e}");std::process::exit(1)}}')
        if file=="design": s=design(s)
        if file=="lib":
            s=library(s)+(here/"command.rs").read_text()
            s=once(s,'#![forbid(unsafe_code)]','''#![deny(unsafe_code)]
#[allow(unsafe_code,dead_code)]
mod k { include!(env!("IOS_ABI")); }
''')
        (src/(file+".rs")).write_text(s)
    (crate/"build.rs").write_text('''fn main(){
        let dir=std::env::var("IOS_LIB").unwrap();
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=connected");
        println!("cargo:rerun-if-changed={dir}/libconnected.a");
    }
''')

def design(s):
    s=s[:s.index("    let changed =")]+(here/"design.rs").read_text()+s[s.index("\n}",s.index("    let changed =")):]
    s=once(s,"let design = contract::design_path(source).ok_or_else(missing)?;",
           """let selected=contract::design_path(source);
    let mode=crate::k::ios_prepare(selected.is_some(),current.is_some(),false,false,false,false,0).unwrap();
    if mode==1 { return Err(missing()); }
    let design=selected.unwrap();""")
    s=once(s,"match current {\n        Some(text) => text.to_owned(),\n        None =>",
           "match mode {\n        2 => current.unwrap().to_owned(),\n        _ =>")
    s=once(s,"if params.failed {","if crate::k::ios_prepare(true,false,params.failed,false,false,false,1).unwrap()!=4 {")
    return s

def bodies(s,module):
    for m in re.finditer(r"^fn (\w+)[^{]*\{(.*?)^\}",(here/(module+".rs")).read_text(),re.S|re.M):
        if m[1]=="record_tag": s+="\n"+m[0]+"\n"
        else: s=patch(s,m[1]+"(",m[2])
    return s

def library(s):
    s=bodies(s,"lib")
    s=s.replace("exact_session_host::read_reply(listener,", "read_ios_reply(listener,")
    s=s.replace("exact_session_host::read_reply(stream,", "read_ios_reply(stream,")
    s+=(here/"reader.rs").read_text()
    s=bodies(s,"reinstall")
    a=s.index('        exact_session_host::stage::advance(root, "bundle assembly")')
    b=s.index("        let mut host = Self {",a)
    s=s[:a]+(here/"launch.rs").read_text()+s[b:]
    s=once(s,"if matches!(answer, Ok(Answered::Revisions)) && background && !foregrounded {",
            "if k::ios_verify_previous(false,matches!(answer,Ok(Answered::Revisions)),background,foregrounded,self.at==at).unwrap()==3 {")
    s=once(s,"Ok(Answered::Revisions) if self.at == at => Ok(()),",
            "Ok(Answered::Revisions) if k::ios_verify_previous(false,true,background,true,self.at==at).unwrap()==0 => Ok(()),")
    s=once(s,"let until = Instant::now() + Duration::from_secs(30);","let started=Instant::now();")
    s=once(s,"Err(e) if Instant::now() >= until => {","Err(e) if k::ios_connect(false,started.elapsed().as_millis() as u64).unwrap()==1 => {")
    a=s.index('        if let Some(error) = value["frameRefusal"]')
    b=s.index('        self.at = serde_json',a)
    return s[:a]+'''        let frame=value["frameRefusal"].as_str();
        let input=value["inputRefusal"].as_str();
        let error=value["error"].as_str();
        match k::ios_answer(frame.is_some(),input.is_some(),value["missingInput"]==true,
                            error.is_some(),wire.get("texts").is_some()).unwrap(){
            0=>{},
            n @ 2..=5=>{
                let id=if n%2==1 {ids::SESSION_NO_TARGET} else {ids::SESSION_REFUSED};
                let msg=if n<4 {frame} else {input};
                return Err(Box::new(Diagnostic::new(id,msg.unwrap())))
            },
            6=>return Err(Box::new(Diagnostic::new(ids::SESSION_REFUSED,error.unwrap()).fix(
                Fix::command("Show visible content", Applicability::None, ["exact","show","ios"])))),
            7=>return Err(refused(error.unwrap())),
            _=>unreachable!()
        }
'''+s[b:]

def carrier(s):
    s+= (here/"tickets.rs").read_text()
    s=patch(s,"decode_call_response(",(here/"decode.rs").read_text())
    s=once(s,"exact_session_host::read_reply(stream,","read_ios_reply(stream,")
    s=once(s,"waiting: BTreeMap<Ticket, Call<CapabilityInfo>>","waiting: Tickets")
    s=once(s,"waiting: BTreeMap::new()","waiting: Tickets::default()")
    s=patch(s,"pending(","        k::ios_pending(self.waiting.len().try_into().unwrap(),self.failure.is_some()).unwrap()")
    s=patch(s,"accept(","""
        let mut cancelled=batch.cancelled.into_iter();
        let mut released=batch.released.into_iter();
        loop {
            match k::ios_next_call(false,released.len().try_into().unwrap(),cancelled.len().try_into().unwrap()).unwrap(){
                0=>break,
                1=>self.release(released.next().unwrap()),
                2=>{
                    let ticket=cancelled.next().unwrap();
                    self.channel.cancel(ticket);
                    self.waiting.remove(&ticket);
                },
                _=>unreachable!()
            }
        }""")
    a=s.index("        if self.stream.is_none()",s.index("fn call_exchange("))
    b=s.index("        let seq =",a)
    s=s[:a]+"""        match k::ios_exchange(self.stream.is_some(),self.call_cursor.pending.is_some(),
            self.call_cursor.pending.as_ref()==Some(&request),self.call_cursor.seq).unwrap(){
            0=>{},
            1=>return Err(refused("iOS host is closed; launch a new host")),
            2=>return Err(refused("retry the outstanding app-call exchange first")),
            _=>return Err(refused("app-call sequence overflow"))
        }
"""+s[b:]
    a=s.index("if received == seq")
    b=s.index("=>",a)
    s=s[:a]+"""if k::ios_batch(seq,received,deliver,inspect,batch.verdict.is_some(),
                        batch.inspection.is_some()).unwrap()==0 """+s[b:]
    s=once(s,'if self.stream.is_some() {','if k::ios_attempt(false,self.stream.is_some(),false,false).unwrap()==1 {')
    s=once(s,'if rejected {','if k::ios_attempt(answer.is_ok(),self.stream.is_some(),true,rejected).unwrap()==2 {')
    s=once(s,'if *received < seq','if k::ios_batch(seq,*received,false,false,false,false).unwrap()==1')
    s=once(s,"if verdict.delivered() {","if k::ios_deliver(verdict as u32).unwrap() {")
    a=s.index('        let within = match pump')
    b=s.index('            carrier.accept(self.call_exchange',a)
    s=s[:a]+"""        let mode=pump as u32;
        let within=Duration::from_millis(k::ios_window(mode,carrier.channel.is_pending(),
            carrier.channel.session_owned()).unwrap().into());
        let until=Instant::now()+within;
        if k::ios_take(mode,matches!(self.call_cursor.pending,Some(AppCallRequest::Deliver{..}))).unwrap() {
"""+s[b:]
    s=once(s,"""if carrier.replies.is_empty()
                && (matches!(pump, Pump::Notice) || carrier.channel.is_pending())""",
        "if k::ios_pump(matches!(pump,Pump::Notice),carrier.channel.is_pending(),carrier.replies.is_empty(),false,false,false).unwrap()==1")
    s=once(s,"if carrier.replies.is_empty() && Instant::now() >= until {",
        "if k::ios_pump(false,true,carrier.replies.is_empty(),false,true,Instant::now()>=until).unwrap()==0 {")
    a=s.index("        let mutating = calls")
    b=s.index("            self.settle_calls(Pump::Read)",a)
    s=s[:a]+"""        let route=k::ios_record(calls,record_tag(&record)).unwrap();
        let mutating=route==2;
        if route==1 {
"""+s[b:]
    return s

def replay(s):
    s=once(s,"same_request, Applied,","Applied,")
    s=once(s,"BTreeMap<Ticket, Call<CapabilityInfo>>","carrier::Tickets")
    for m in re.finditer(r"^fn (\w+)[^{]*\{(.*?)^\}",(here/"replay.rs").read_text(),re.S|re.M):
        s=patch(s,m[1]+("<" if m[1]=="play_events" else "("),m[2])
    s+=(here/"request.rs").read_text()
    s=once(s,"row.capability.ticket == ticket && same_request(request, row)","matches_request(request,row,true)")
    a=s.index("                let already_presented")
    b=s.index("\n            }",a)
    s=s[:a]+"""                self.open_reused=Some(k::ios_reuse(self.open_reused.is_some(),self.active.is_some(),self.reinstalled).unwrap());"""+s[b:]
    a=s.index("        let disposition = match (record")
    b=s.index("        Ok((answer, disposition))",a)
    s=s[:a]+"""        let policy=captured.map_or(0,|secure|if secure{2}else{1});
        let accepted=matches!(&answer,Answered::Input{verdict:Verdict::Accepted,..});
        let disposition=match k::ios_event(matches!(record,Record::Type{..}),policy,accepted).unwrap(){
            0=>{self.remember_event(record,&answer,request); JournalDisposition::Keep}
            1=>JournalDisposition::Omit,
            2=>{self.journal.push(Entry::SecureType);JournalDisposition::SecureType}
            _=>return Err(refused("resident type omitted its capture policy; rebuild the development app"))
        };
"""+s[b:]
    s=once(s,"if point.events > self.journal.len() || point.edits > self.edits.len() {",
           """let status=k::ios_reopen(point.events as u64,point.edits as u64,self.journal.len() as u64,
            self.edits.len() as u64,point.pending_calls).unwrap();
        if status==1 {""")
    s=once(s,"if point.pending_calls {","if status==2 {")
    a=s.index("        if let Some(index) = edits")
    b=s.index("            let CheckpointEdit::Rebuilt",a)
    s=s[:a]+"""        let tags=edits.iter().map(|e|u8::from(matches!(e,CheckpointEdit::Rebuilt{..}))).collect::<Vec<_>>();
        let prefix=k::ios_prefix(&tags).unwrap() as usize;
        if prefix!=0 {
            let index=prefix-1;
"""+s[b:]
    return s

def edit(s):
    a=s.index("use std::collections::BTreeSet;")
    b=s.index("pub(super) fn prepare_style")
    s=s[:a]+(here/"inputs.rs").read_text()+"\n"+s[b:]
    s=patch(s,"with_candidate<",(here/"candidate.rs").read_text())
    s=once(s,"""let held = exact_session_host::revision_of(&[], before.as_bytes());
        if held != wanted {""","""let mut actual=[0;16];
        if k::ios_preimage(before.as_bytes(),wanted.as_bytes(),&mut actual).unwrap()!=0 {
            let held=std::str::from_utf8(&actual).unwrap();""")
    a=s.index('        let session = if active.identifier')
    b=s.index('        let out = self.lease',a)
    s=s[:a]+'''        let session=match k::ios_replacement(launched.as_bytes(),active.identifier.as_bytes()).unwrap(){
            -3=>return Err("the launch bundle needs a session id".into()),
            -2=>"edit-b",
            -1=>"edit-a",
            offset=>&launched[offset as usize..]
        };
'''+s[b:]
    s=once(s,"if range.is_some() {","if k::ios_token(range.is_some(),false,false,false,false,0,0).unwrap()==1 {")
    s=once(s,"if let (Some(publication), Some(input)) = (publication, &change) {",
           """if k::ios_token(false,publication.is_some(),change.is_some(),false,false,0,0).unwrap()==3 {
            let (publication,input)=(publication.unwrap(),change.as_ref().unwrap());""")
    s=once(s,'''if self.at.applied > revision || self.seed == "reload-kept" {
                if self.seed != "reload-kept" {''','''let decision=k::ios_token(false,true,true,true,self.seed=="reload-kept",revision,self.at.applied).unwrap();
            if matches!(decision,4|5) {
                if decision==4 {''')
    a=s.index("            if !matches!(\n                (record, &answer)")
    b=s.index("                return Err(refused(format!",a)
    s=s[:a]+'''            if !k::ios_edit_accept(record_tag(record),matches!(&answer,Answered::TokenSet(_)),
                matches!(&answer,Answered::StyleSet(_)),
                matches!(&answer,Answered::TokenSet(Applied::Replayed)|Answered::StyleSet(Applied::Replayed))).unwrap() {
'''+s[b:]
    a=s.index("            if let Some(id) = drafts")
    b=s.index("            accept(candidate",a)
    s=s[:a]+'''            let mut bytes=vec![];
            let mut fields=|rows:&BTreeMap<u32,String>|{
                let mut slots=vec![];
                for (&id,value) in rows {
                    slots.extend([id,bytes.len().try_into().unwrap(),value.len().try_into().unwrap()]);
                    bytes.extend_from_slice(value.as_bytes());
                }
                slots
            };
            let left=fields(&drafts.fields);
            let right=fields(&replayed);
            match k::ios_drafts(&bytes,&left,&right).unwrap(){
                -1=>{},
                id=>return Err(Self::unrecorded_field(id.try_into().unwrap()))
            }
'''+s[b:]
    s=once(s,'if self.product.manifest().declared && !app.join("app.json").is_file() {',
           'if k::ios_relaunch(self.product.manifest().declared,app.join("app.json").is_file(),false,false).unwrap()==1 {')
    return s

def processes(s):
    s=once(s,'Err(Failure::Environment(first)) =>','Err(Failure::Environment(first)) if crate::k::ios_watch(false,true).unwrap() =>')
    s=once(s,'Err(TryLockError::WouldBlock) if started.elapsed() < wait => {',
           'Err(TryLockError::WouldBlock) if crate::k::ios_lock(true,false,started.elapsed()<wait).unwrap()==20 => {')
    s=once(s,'    fn leased(pool:', '''    fn change_pid(&mut self,mode:u32,pid:i32){
        let n=self.pids.len();
        if mode==1 {self.pids.push(0)}
        let next=crate::k::ios_pid(&mut self.pids,n.try_into().unwrap(),mode,pid).unwrap();
        self.pids.truncate(next.try_into().unwrap());
    }
    fn leased(pool:''')
    s=s.replace('self.pids.retain(|&p| p != pid);','self.change_pid(3,pid);')
    s=once(s,'self.pids.push(pid);','self.change_pid(1,pid);')
    s=once(s,'self.pids.push(resumed);','self.change_pid(1,resumed);')
    s=once(s,'self.pids.clear();','self.change_pid(4,0);')
    s=patch(s,'stop(','''        let count=self.pids.len().try_into().unwrap();
        if crate::k::ios_pid(&mut self.pids,count,0,pid).unwrap()<0 {
            return Err("refusing to stop an unrecorded PID".into())
        }
        exact_apple_tool::terminate(pid).map_err(|e|e.to_string())?;
        self.change_pid(2,pid);
        Ok(())''')
    return s
