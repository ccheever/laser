def install(src,here):
    path=src/'calls.rs'
    s=path.read_text()
    def section(start,end,new):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+new+s[b:]
    section('        let seed_scan =','        Self {','''        let flag=args.any(|arg|arg=="--host-seed");
        let seed_scan=crate::ffi::dev_seed(flag,args.next().unwrap_or_default().as_bytes()).unwrap();
''')
    section('                let held = self','                result.verdict =', '''                let held=self.held.get_mut(&capability.ticket);
                let equal=held.as_ref().is_some_and(|h|CallEngine::info(&h.capability)==*capability);
                let status=match held.as_ref().and_then(|h|h.settled.as_ref()){
                    None=>0,Some(Settlement::Accepted(_))=>1,
                    Some(Settlement::Refused(_))=>2,Some(Settlement::Cancelled)=>4
                };
                let verdict=match crate::ffi::dev_held(held.is_some(),equal,status).unwrap(){
                    1=>Verdict::UnknownCapability,2=>Verdict::Cancelled,3=>Verdict::Consumed,
                    4=>held.unwrap().deliver(engine,reply.clone()),_=>unreachable!()
                };
''')
    section('        if let Some(settled) = &self.settled {','        let status = match &reply', '')
    section('        match verdict {\n            Verdict::Accepted','                let ticket = CallEngine::info','''        match crate::ffi::dev_settle(verdict==Verdict::Accepted,verdict==Verdict::CommitRefused,verdict==Verdict::ReplyRefused,false).unwrap() {
            1=>self.settled=Some(Settlement::Accepted(status)),
            2=>self.settled=Some(Settlement::Refused(None)),
            3=>{
''')
    section('        if let Some((last, output)) = &calls.last {','        let batch = calls.exchange', '''        let previous=calls.last.as_ref().map_or(0,|(last,_)|last.seq);
        let equal=calls.last.as_ref().is_some_and(|(last,_)|*last==request);
        match crate::ffi::dev_sequence(previous,request.seq,calls.last.is_some(),equal,abort_delivery,matches!(request.app_calls,AppCallRequest::Deliver{..})).unwrap(){
            1=>{
                let output=&calls.last.as_ref().unwrap().1;
                *count=output.len();
                return Ok(output.as_ptr())
            }
            2=>return Err(format!("app-call exchange {} arrived where {} was due",request.seq,previous.wrapping_add(1))),
            3=>return Err("app-call delivery aborted before commit".into()),
            4=>{},
            _=>unreachable!()
        }
''')
    section('        let output = json!({"seq":', '        *count = output.len();',(here/'writer.rs').read_text())
    s=s.replace('use std::collections::BTreeMap;', (here/'ledger.rs').read_text()).replace('BTreeMap<Ticket, Held>', 'Ledger')
    s=s.replace('self.held[&call.capability.ticket]', 'self.held.get_mut(&call.capability.ticket).unwrap()')
    s=s.replace('if !verdict.delivered() {','if crate::ffi::dev_disposition(verdict==Verdict::Accepted,verdict==Verdict::CommitRefused,verdict==Verdict::ReplyRefused).unwrap()==0 {')
    assert s.count('map(|(&ticket, held)|')==1
    path.write_text(s.replace('map(|(&ticket, held)|','map(|(ticket, held)|'))
