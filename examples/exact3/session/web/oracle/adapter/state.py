def session(src,here):
    def change(a,b):
        nonlocal src
        assert src.count(a)==1,a
        src=src.replace(a,b)
    def span(a,b,repl):
        start=src.index(a)
        change(src[start:src.index(b,start)],repl)
    span('        self.ready()?;\n        self.sources.check_files_except(None)?;', '\n    }\n}\nimpl Web {','        self.sw_replay_driver(replay)')
    change('    next_offer: u64,','    session: k::SwSession,')
    change('            next_offer: 0,','            session: k::SwSession::default(),')
    change('        let ready = host.read()?;', '        assert_eq!(host.tick(0,0,host.at),1);\n        let ready = host.read()?;')
    change('let n=k::sw_next(self.next_offer).unwrap();','let n=self.tick(1,0,Revisions::default());')
    change('            self.next_offer=n;\n            Some(self.next_offer)','            Some(n)')
    change('                self.offer = Some(Offer {','''                assert_eq!(self.tick(2,id,answer.at),id);
                self.offer = Some(Offer {''')
    change('    at: Revisions,\n    closed: bool,','    closed: bool,')
    change('    replaying: bool,','')
    change('struct Offer {\n    id: u64,','struct Offer {')
    change('    at: Revisions,\n    url: String,','    url: String,')
    change('                self.offer = Some(Offer {\n                    id,','                self.offer = Some(Offer {')
    change('                    at: answer.at,\n                    url,','                    url,')
    change('        let Offer {\n            id,','        let id = self.session.offer;\n        let Offer {')
    change('            input,\n            at,\n            url,','            input,\n            url,')
    change('    opened: bool,','')
    change('            opened: false,','')
    change('if self.opened {','if self.tick(6,0,Revisions::default())==2 {')
    change('            self.opened = true;','')
    change('            self.opened = false;','            assert_eq!(self.tick(7,0,Revisions::default()),1);')
    span('        if !accept {\n            return self.refuse_offer(id);','\n    }\n\n    fn refused(', (here/'adopt.rs').read_text())
    span('            if matches!(\n                (record, &answer.result),', '                let action=k::sw_offer', '''            let answer_kind=match &answer.result{Ok(Answered::StyleSet(_))=>5,Ok(Answered::TokenSet(_))=>6,_=>0};
            if k::sw_attach(sw_kind(record),answer_kind).unwrap(){
''')
    change('        let mut answer = match (offer_id, received) {\n            (Some(id), Err(error)) => {','''        let mut answer=match k::sw_cleanup(offer_id.is_some(),received.is_ok(),self.offer.is_some()).unwrap(){
            1 => {
                let id=offer_id.unwrap();
                let error=received.unwrap_err();''')
    change('            (Some(id), Ok(answer)) if self.offer.is_none() => {','''            2 => {
                let id=offer_id.unwrap();
                let answer=received.unwrap();''')
    change('            (_, result) => result?,','            _=>received?,')
    span('        if self.offer.is_some() {\n            if !offering {','            if self.tick(6,0,Revisions::default())==2 {','''        let next=k::sw_after(self.offer.is_some(),offering,sw_kind(record)==1,answer.result.is_ok()).unwrap();
        if next==1 {
            if let Some(at)=self.decide(true)?{answer.edit_reloaded(at);}
        }else if next==2 {
''')
    change('        self.at = at;\n        Ok(Some(at))','        self.record_position(at);\n        Ok(Some(at))')
    change('            self.at = frame.at;','            self.record_position(frame.at);')
    change('            if frame.at != offer.at {','            if k::sw_position(true,frame.at.applied==self.session.offer_applied && frame.at.presented==self.session.offer_presented,true).unwrap()==1 {')
    change('if exact_session::authored::design_path(self.design.app()).as_deref() != selected {','if k::sw_position(true,true,exact_session::authored::design_path(self.design.app()).as_deref()==selected).unwrap()==2 {')
    change('if self.offer.is_none() && !matches!(record, Record::SelectNode(_)) {\n                    self.at = answer.at;', '''if k::sw_publish_position(self.offer.is_some(),matches!(record,Record::SelectNode(_))).unwrap() {
                    self.record_position(answer.at);
                    if self.closed {assert_eq!(self.tick(11,0,Revisions::default()),1);}''')
    span('        let restarted = self.pipe_failed;', '        if let Some(error) = reply["error"].as_str() {','''        let mut req=k::sw_reload(true,self.pipe_failed,0,true).unwrap();
        let mut first=None;
        let reply=loop {
            if req==1{
                self.restart_helper().map_err(|e| match first.take(){
                    Some(prev)=>format!("{prev}; restart the web helper: {e}"),None=>e})?;
            }
            let completion=exchange(self);
            req=k::sw_reload(true,self.pipe_failed,req,completion.is_ok()).unwrap();
            match req{3=>break completion.unwrap(),4=>return Err(completion.unwrap_err()),
                1=>first=Some(completion.unwrap_err()),_=>unreachable!()}
        };
''')
    span('            Err(error)\n                if matches!(\n                    record,\n                    Record::PublishedSite','\n        }\n    }\n}\nimpl Drop for Web', '''            Err(error)=>match k::sw_error(sw_kind(&record)).unwrap(){
                1=>self.refused_for(exact_diag::ids::SESSION_REFUSED,error,record.verb().unwrap()),
                2=>self.refused(exact_diag::ids::SESSION_REFUSED,error),
                _=>self.refused(exact_diag::ids::CLI_INTERNAL,error)
            }''')
    change('if Some(source.before) != self.design.source_at(&source.compiled.path) {','if k::sw_style(true,Some(source.before)==self.design.source_at(&source.compiled.path)).unwrap()==2 {')
    change('if let Candidate::Design(write) = &mut candidate {','if k::sw_token(true,matches!(candidate,Candidate::Design(_)),false).unwrap()==2 { let Candidate::Design(write)=&mut candidate else {unreachable!()};')
    change('if checked.requires_reopen() {','if k::sw_token(true,false,checked.requires_reopen()).unwrap()==3 {')
    span('        let registry = exact_session_host::lease::Registry::machine()?;', '\n    }\n\n    fn spawn(', """        Self::sw_start_driver(app,scratch,session_id,helper,dir,sources,design,current_design,source_revision)""")
    change('        let launched_design = current_design.clone();','')
    change('        let mut design = exact_static_web::Design::read_session(', '        let design = exact_static_web::Design::read_session(')
    change('        &self.holder\n', '        match k::sw_holder().unwrap(){1=>&self.holder,_=>unreachable!()}\n')
    return src+'\n'+(here/'session.rs').read_text()+(here/'start.rs').read_text()

def exchange(src,here):
    def span(a,b,repl):
        nonlocal src
        start=src.index(a)
        src=src[:start]+repl+src[src.index(b,start):]
    span('        let offering = checked_write','        let mut publication = None;', '''        let candidate_tag=match &candidate {
            Candidate::Replay=>0,Candidate::Source(_)=>1,Candidate::Design(_)=>2,Candidate::InverseDesign(_)=>3
        };
        let offering=k::sw_offering(candidate_tag,checked_write).unwrap();
''')
    # Preserve cleanup after I/O failure, while returning a superseded claim
    # before the received-result closure as in the original exchange.
    span('        let claim = match &candidate {','            let reply = self.read()?;', (here/'transport.rs').read_text()+'''        let received: Result<Answer, String> = (|| {
            if let Some(e)=failure {return Err(e);}
''')
    span('        let edit = match place {','\n    }\n\n    fn answer_edit(', (here/'locate.rs').read_text())
    return src
